//! UI08. A slow indexer can never block the UI thread. The process group is
//! scoped to this single trusted project and its editor tab lifetime.
use super::{Lang, Position, Project};
use crate::editor::projects::{catalog, jobs};
use serde::Deserialize;
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
};

#[derive(Clone, Deserialize)]
pub(super) struct Issue {
    #[serde(flatten)]
    pub position: Position,
    pub message: String,
    pub severity: u8,
}
#[derive(Clone, Deserialize)]
pub(super) struct Item {
    pub text: String,
    pub detail: String,
}
#[derive(Clone, Deserialize)]
pub(super) struct Destination {
    pub file: String,
    #[serde(flatten)]
    pub position: Position,
}
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Reply {
    pub op: String,
    pub seq: u64,
    pub file: String,
    pub error: Option<String>,
    pub target: Option<Destination>,
    pub items: Vec<Item>,
    pub issues: Vec<Issue>,
}

pub(super) struct Service {
    process: Child,
    send: SyncSender<Vec<u8>>,
    pub replies: Receiver<Reply>,
    pub ready: bool,
}

impl Service {
    pub fn start(p: &Project, engine: &Path, l: Lang) -> Result<Self, String> {
        p.current(l)?;
        catalog::validate_engine(engine, l)?;
        let mut child = Command::new("node")
            .arg("scripts/projects/language.mjs")
            .arg(serde_json::to_string(p).map_err(|e| e.to_string())?)
            .env("PATH", jobs::binaries()?)
            .current_dir(engine)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Node.js · {e}"))?;
        let mut input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (send, queue) = mpsc::sync_channel::<Vec<u8>>(6);
        let (feedback, replies) = mpsc::sync_channel(32);
        thread::spawn(move || {
            for packet in queue {
                if input.write_all(&packet).is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if let Ok(data) = serde_json::from_str::<Reply>(&line)
                    && feedback.send(data).is_err()
                {
                    break;
                }
            }
        });
        Ok(Self {
            process: child,
            send,
            replies,
            ready: false,
        })
    }
    pub fn request(&self, id: u64, op: &str, file: &str, text: &str, position: Position) -> bool {
        #[derive(serde::Serialize)]
        struct Request<'a> {
            seq: u64,
            op: &'a str,
            file: &'a str,
            text: &'a str,
            position: Position,
        }
        let Ok(mut packet) = serde_json::to_vec(&Request {
            seq: id,
            op,
            file,
            text,
            position,
        }) else {
            return false;
        };
        packet.push(b'\n');
        self.send.try_send(packet).is_ok()
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        // SAFETY: child is not reaped until after the signal. process_group(0)
        // created a separate group for the bridge and the analyzer.
        unsafe extern "C" {
            fn killpg(pgid: i32, sig: i32) -> i32;
        }
        if let Ok(pid) = i32::try_from(self.process.id())
            && pid > 1
        {
            unsafe {
                killpg(pid, 15);
            }
        }
        let _ = self.process.wait();
    }
}
