//! Proje kodu editörün içinde yüklenmez. Tek bir işlem grubunu denetle.
//! Kuyruk ve satır sınırları çok konuşan bir derleyicinin arayüzü kilitlemesini engeller.
use super::{
    Lang,
    catalog::{self, Project},
};
use serde_json::json;
use std::{
    env,
    ffi::CString,
    fs::{self, File},
    io::{self, Read},
    os::unix::{ffi::OsStrExt, fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Task {
    Create,
    Run,
    Diagnose,
    Package,
    Doctor,
    Install,
}
impl Task {
    pub fn name(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Run => "run",
            Self::Diagnose => "diagnose",
            Self::Package => "package",
            Self::Doctor => "doctor",
            Self::Install => "install",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Platform {
    Metal,
    Web,
    Both,
}
impl Platform {
    pub fn name(self) -> &'static str {
        match self {
            Self::Metal => "metal",
            Self::Web => "web",
            Self::Both => "both",
        }
    }
}

unsafe extern "C" {
    fn renamex_np(from: *const std::ffi::c_char, to: *const std::ffi::c_char, flags: u32) -> i32;
    fn killpg(pgid: i32, sig: i32) -> i32;
}

struct Stage {
    from: PathBuf,
    to: PathBuf,
    identity: (u64, u64),
}

impl Stage {
    fn new(dest: &Path, l: Lang) -> Result<Self, String> {
        let parent = dest
            .parent()
            .filter(|p| p.is_absolute())
            .ok_or("Missing parent")?
            .canonicalize()
            .map_err(|_| l.t("Üst klasörü seçin.", "Select the parent directory."))?;
        let name = dest
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| catalog::valid_name(s))
            .ok_or("Invalid folder name")?;
        let to = parent.join(name);
        if to.symlink_metadata().is_ok() {
            return Err(l
                .t(
                    "Bu klasör zaten var. Farklı bir ad seçin.",
                    "This folder already exists. Choose a different name.",
                )
                .into());
        }
        let from = parent.join(format!(
            ".luma-create-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir(&from).map_err(|e| e.to_string())?;
        let info = from.symlink_metadata().map_err(|e| e.to_string())?;
        Ok(Self {
            from,
            to,
            identity: (info.dev(), info.ino()),
        })
    }
    fn owned(&self) -> bool {
        self.from
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && (m.dev(), m.ino()) == self.identity)
    }
    fn publish(&self, l: Lang) -> Result<Project, String> {
        if !self.owned() {
            return Err("Staging directory changed".into());
        }
        Project::open(&self.from, l)?;
        let from = CString::new(self.from.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
        let to = CString::new(self.to.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
        // SAFETY: NUL sonlu yollar çağrı boyunca geçerli. Darwin RENAME_EXCL
        // kaydı başka bir işlem bizden önce açtıysa boş hedefi bile değiştirmez.
        if unsafe { renamex_np(from.as_ptr(), to.as_ptr(), 0x4) } != 0 {
            return Err(format!(
                "{} · {}",
                l.t("Proje taşınamadı", "Could not publish project"),
                io::Error::last_os_error()
            ));
        }
        Project::open(&self.to, l)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if self.owned() {
            let _ = fs::remove_dir_all(&self.from);
        }
    }
}

pub(super) fn binaries() -> Result<std::ffi::OsString, String> {
    let mut paths = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect::<Vec<_>>();
    paths.extend([
        catalog::home().join(".cargo/bin"),
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
        "/usr/bin".into(),
        "/bin".into(),
    ]);
    env::join_paths(paths).map_err(|e| e.to_string())
}

fn reader(mut input: impl Read + Send + 'static, tx: SyncSender<String>) {
    thread::spawn(move || {
        let mut buf = [0; 4096];
        let mut line = Vec::new();
        while let Ok(n) = input.read(&mut buf) {
            if n == 0 {
                break;
            }
            for &b in &buf[..n] {
                if b == b'\n' || b == b'\r' {
                    if !line.is_empty() {
                        let _ = tx.try_send(String::from_utf8_lossy(&line).into_owned());
                        line.clear();
                    }
                } else if line.len() < 64 * 1024 {
                    line.push(b)
                }
            }
        }
        if !line.is_empty() {
            let _ = tx.try_send(String::from_utf8_lossy(&line).into_owned());
        }
    });
}

pub(super) struct Job {
    pub task: Task,
    pub platform: Platform,
    pub started: Instant,
    pub cancelled: Option<Instant>,
    child: Child,
    lines: Receiver<String>,
    stage: Option<Stage>,
    _lock: Option<File>,
    status: Option<(bool, Instant)>,
}

pub(super) struct Request<'a> {
    pub engine: &'a Path,
    pub task: Task,
    pub project: Option<&'a Project>,
    pub platform: Platform,
    pub frame_gen: bool,
    pub template: &'a str,
}

impl Job {
    pub fn start(req: Request<'_>, l: Lang) -> Result<Self, String> {
        let Request {
            engine,
            task,
            project,
            platform,
            frame_gen,
            template,
        } = req;
        catalog::validate_engine(engine, l)?;
        let mut stage = None;
        let mut lock = None;
        let mut info = project.cloned();
        match task {
            Task::Create => {
                let p = info.as_mut().ok_or("Missing project")?;
                let work = Stage::new(&p.path, l)?;
                p.path = work.from.clone();
                stage = Some(work);
            }
            Task::Doctor => (),
            Task::Install => {
                if engine.join("node_modules").symlink_metadata().is_ok() {
                    return Err(l
                        .t(
                            "node_modules zaten var. Terminalde kurulumu denetleyin.",
                            "node_modules already exists. Check the installation in Terminal.",
                        )
                        .into());
                }
            }
            _ => {
                let p = project.ok_or("Missing project")?;
                p.current(l)?;
                let file = File::open(p.path.join("Game.json")).map_err(|e| e.to_string())?;
                file.try_lock().map_err(|_| {
                    l.t(
                        "Bu oyun başka bir editörde kullanımda.",
                        "Another editor is using this game.",
                    )
                })?;
                lock = Some(file);
            }
        }
        let mut cmd = if task == Task::Install {
            let mut cmd = Command::new("npm");
            cmd.args(["ci", "--ignore-scripts", "--no-audit", "--no-fund"]);
            cmd
        } else {
            let mut cmd = Command::new("node");
            cmd.arg("scripts/projects/hub.mjs").arg(
                json!({
                    "task":task.name(),"version":env!("CARGO_PKG_VERSION"),"project":info,
                    "template":template,"platform":platform.name(),"frameGen":frame_gen,
                })
                .to_string(),
            );
            cmd
        };
        cmd.process_group(0)
            .current_dir(engine)
            .env("PATH", binaries()?)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| {
            format!(
                "{} · {e}",
                l.t(
                    "Node.js ve npm kurulumunu kontrol edin",
                    "Check your Node.js and npm installation"
                )
            )
        })?;
        let (tx, lines) = mpsc::sync_channel(256);
        reader(child.stdout.take().unwrap(), tx.clone());
        reader(child.stderr.take().unwrap(), tx);
        Ok(Self {
            task,
            platform,
            started: Instant::now(),
            cancelled: None,
            child,
            lines,
            stage,
            _lock: lock,
            status: None,
        })
    }

    fn signal(&self, signal: i32) {
        if self.status.is_none()
            && let Ok(pid) = i32::try_from(self.child.id())
            && pid > 1
        {
            // SAFETY: process_group(0) ile yalnız çocuğumuzun oluşturduğu gruba
            // sinyal gönderilir. wait sonrasında pid'yi asla yeniden kullanma.
            unsafe {
                killpg(pid, signal);
            }
        }
    }

    pub fn cancel(&mut self) {
        if self.cancelled.is_none() {
            self.cancelled = Some(Instant::now());
            self.signal(15);
        }
    }

    pub fn poll(
        &mut self,
        mut line: impl FnMut(String),
        l: Lang,
    ) -> Option<Result<Option<Project>, String>> {
        if self
            .cancelled
            .is_some_and(|at| at.elapsed() > Duration::from_secs(3))
        {
            self.signal(9);
        }
        if self.status.is_none() {
            match self.child.try_wait() {
                Ok(Some(status)) => self.status = Some((status.success(), Instant::now())),
                Err(e) => return Some(Err(e.to_string())),
                Ok(None) => (),
            }
        }
        // Son mesajlar exit'ten sonra kuyrukta olabilir.
        for _ in 0..128 {
            match self.lines.try_recv() {
                Ok(s) => line(s),
                Err(mpsc::TryRecvError::Empty)
                    if self
                        .status
                        .is_none_or(|(_, end)| end.elapsed() <= Duration::from_millis(500)) =>
                {
                    return None;
                }
                Err(_) => {
                    let (success, _) = self.status?;
                    if self.cancelled.is_some() {
                        return Some(Err(l.t("İptal edildi", "Cancelled").into()));
                    }
                    if !success {
                        return Some(Err(l.t("İşlem başarısız", "Action failed").into()));
                    }
                    return Some(self.stage.as_ref().map(|s| s.publish(l)).transpose());
                }
            }
        }
        None
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if self.status.is_none() {
            self.signal(9);
            let _ = self.child.wait();
        }
    }
}
