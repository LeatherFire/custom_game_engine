//! Local, one-session bridge. Only three fixed read operations cross it.
//! No client-provided path, JSON command, or executable reaches the editor.
use super::Frame;
use luma_engine::editor_scene::revision;
use serde_json::{Value, json};
use std::{
    fs::{self, File, Permissions},
    io::{self, Read, Write},
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::{Duration, Instant},
};

pub(super) struct ReadRequest {
    pub image: bool,
    expires: Instant,
    reply: SyncSender<Option<Frame>>,
}

impl ReadRequest {
    pub fn send(self, frame: Option<Frame>) {
        let _ = self.reply.try_send(frame);
    }
}

struct Endpoint {
    root: PathBuf,
    active: Arc<AtomicBool>,
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Release);
        let path = self.root.join("view");
        // Wake an idle accept without joining a worker during a UI action.
        let _ = UnixStream::connect(&path);
        let _ = fs::remove_file(path);
        let _ = fs::remove_dir(&self.root);
    }
}

pub(super) struct Session {
    _endpoint: Endpoint,
    pub token: String,
    pub scene: &'static str,
    pub images: bool,
    sequence: Arc<AtomicU64>,
    pending: Receiver<ReadRequest>,
}

impl Session {
    pub fn start(scene: &'static str, images: bool) -> io::Result<Self> {
        let mut random = [0_u8; 32];
        File::open("/dev/urandom")?.read_exact(&mut random)?;
        let token = revision(&random);
        let root = PathBuf::from("/private/tmp").join(format!("luma-{}", &token[..32]));
        fs::DirBuilder::new().mode(0o700).create(&root)?;
        let active = Arc::new(AtomicBool::new(true));
        let endpoint = Endpoint {
            root,
            active: active.clone(),
        };
        let socket = endpoint.root.join("view");
        let listener = UnixListener::bind(&socket)?;
        fs::set_permissions(socket, Permissions::from_mode(0o600))?;
        let (tx, pending) = mpsc::sync_channel(1);
        let sequence = Arc::new(AtomicU64::new(0));
        let worker = Worker {
            scene,
            images,
            active,
            tx,
            sequence: sequence.clone(),
            public_id: revision(token.as_bytes()),
            secret: token.as_bytes()[32..].try_into().unwrap(),
        };
        std::thread::Builder::new()
            .name("luma-inspect".into())
            .spawn(move || {
                for client in listener.incoming() {
                    if !worker.active.load(Ordering::Acquire) {
                        break;
                    }
                    if let Ok(mut client) = client {
                        let _ = worker.serve(&mut client);
                    }
                }
            })?;
        Ok(Self {
            _endpoint: endpoint,
            token,
            scene,
            images,
            sequence,
            pending,
        })
    }

    pub fn next_frame(&self) -> Option<(u64, ReadRequest)> {
        let n = self.sequence.fetch_add(1, Ordering::Relaxed) + 1;
        let request = self.pending.try_recv().ok()?;
        (request.expires > Instant::now()).then_some((n, request))
    }
}

struct Worker {
    scene: &'static str,
    images: bool,
    active: Arc<AtomicBool>,
    tx: SyncSender<ReadRequest>,
    sequence: Arc<AtomicU64>,
    public_id: String,
    secret: [u8; 32],
}
impl Worker {
    fn serve(&self, stream: &mut UnixStream) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_millis(350)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut command = [0u8; 33];
        stream.read_exact(&mut command)?;
        let difference = command[..32]
            .iter()
            .zip(self.secret)
            .fold(0u8, |d, (a, b)| d | (a ^ b));
        if difference != 0 || !self.active.load(Ordering::Acquire) {
            return Ok(());
        }
        let mut data =
            json!({"schema":1,"session":self.public_id,"scene":self.scene,"images":self.images});
        let mut image = Vec::new();
        match command[32] {
            b'?' => data["sequence"] = self.sequence.load(Ordering::Relaxed).into(),
            b'I' if !self.images => data["error"] = "DENIED".into(),
            op @ (b'S' | b'I') => {
                let (reply, answer) = mpsc::sync_channel(1);
                let timeout = Duration::from_secs(2);
                let request = ReadRequest {
                    image: op == b'I',
                    expires: Instant::now() + timeout,
                    reply,
                };
                if self.tx.try_send(request).is_err() {
                    data["error"] = "BUSY".into();
                } else if let Ok(Some(frame)) = answer.recv_timeout(timeout) {
                    match frame.encode(&mut data, &self.public_id) {
                        Some(bytes) => image = bytes,
                        None => data = json!({"schema":1,"error":"TOO_LARGE"}),
                    }
                } else {
                    data["error"] = "NOT_READY".into();
                }
            }
            _ => return Ok(()),
        }
        if !self.active.load(Ordering::Acquire) {
            return Ok(());
        }
        transmit(stream, &data, &image)
    }
}

fn transmit(stream: &mut UnixStream, data: &Value, image: &[u8]) -> io::Result<()> {
    let bytes = serde_json::to_vec(data)?;
    if bytes.len() > 8 * 1024 * 1024 || image.len() > 4 * 1024 * 1024 {
        return transmit(stream, &json!({"schema":1,"error":"TOO_LARGE"}), &[]);
    }
    stream.write_all(&(bytes.len() as u32).to_be_bytes())?;
    stream.write_all(&bytes)?;
    stream.write_all(image)
}
