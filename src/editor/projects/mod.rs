//! J06. Proje merkezi aynı egui bağlamını ve Metal yüzeyini kullanır.
mod catalog;
mod jobs;
mod mapping;
mod preview;
mod source;
#[cfg(test)]
mod tests;
mod view;

use super::{Action, theme::Lang};
use catalog::{Catalog, Project};
use jobs::{Job, Platform, Request, Task};
use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
use objc2_foundation::{MainThreadMarker, NSString};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

// Resolve only the engine the project center is using in this session. An
// unconfirmed candidate, a game folder and the launch directory are not fallbacks.
pub(super) fn mcp_path(root: &Path, lang: Lang) -> Result<PathBuf, String> {
    catalog::validate_engine(root, lang)?;
    let server = root.join("scripts/mcp/server.mjs");
    if !server.is_file() {
        return Err(lang
            .t(
                "Seçilen motorda MCP aracı yok. Ayarlardan motor klasörünü denetle.",
                "The selected engine has no MCP server. Check the engine folder in Settings.",
            )
            .to_owned());
    }
    Ok(server)
}

pub(super) fn mcp_installed(root: &Path) -> bool {
    ["@modelcontextprotocol/server", "zod"]
        .iter()
        .all(|package| {
            root.join("node_modules")
                .join(package)
                .join("package.json")
                .is_file()
        })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Projects,
    Create,
    Scenes,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Template {
    Island,
    Lamp,
    Shore,
    Rooms,
    Studio,
    Circuit,
    Regent,
    Playground,
    Pier,
}
impl Template {
    const ALL: [Self; 9] = [
        Self::Island,
        Self::Lamp,
        Self::Shore,
        Self::Rooms,
        Self::Circuit,
        Self::Regent,
        Self::Playground,
        Self::Studio,
        Self::Pier,
    ];
    const EDITABLE: [Self; 5] = [
        Self::Regent,
        Self::Playground,
        Self::Circuit,
        Self::Pier,
        Self::Studio,
    ];
    fn key(self) -> &'static str {
        match self {
            Self::Island => "island",
            Self::Lamp => "lamp",
            Self::Shore => "shore",
            Self::Rooms => "rooms",
            Self::Pier => "pier",
            Self::Studio => "studio",
            Self::Regent => "regent",
            Self::Playground => "playground",
            Self::Circuit => "circuit",
        }
    }
    fn name(self, l: Lang) -> &'static str {
        match self {
            Self::Island => l.t("İlk Işık", "First Light"),
            Self::Lamp => l.t("Fener Rotası", "Lantern Trail"),
            Self::Shore => l.t("Kıyı Nöbeti", "Shore Watch"),
            Self::Rooms => l.t("İki Oda", "Two Rooms"),
            Self::Studio => l.t("Sahne Atölyesi", "Scene Studio"),
            Self::Pier => l.t("Rıhtım 07", "Pier 07"),
            Self::Regent => "Regent LX",
            Self::Playground => l.t("Hasar Alanı", "Damage Lab"),
            Self::Circuit => l.t("Sürüş Pisti", "Luma Circuit"),
        }
    }
    fn about(self, l: Lang) -> &'static str {
        match self {
            Self::Island => l.t("Hareket ve temel şekiller", "Movement and primitives"),
            Self::Lamp => l.t("Görevler ve oyun içi menü", "Objectives and in-game menus"),
            Self::Shore => l.t("Karakter, ses ve kayıt", "Character, audio and saves"),
            Self::Rooms => l.t("Mobilya, ışık ve gölge", "Furniture, lights and shadows"),
            Self::Studio => l.t("Düzenlenebilir iç mekân", "Editable interior"),
            Self::Pier => l.t(
                "Çizgi, baskı ve sahil yolu",
                "Line art, print and a harbour drive",
            ),
            Self::Regent => l.t(
                "Açılır paneller, kesit ve sürüş",
                "Hinges, cutaway and driving",
            ),
            Self::Playground => l.t(
                "3 araçla çarpışma ve sürtme",
                "Crash and scrape tests on 3 cars",
            ),
            Self::Circuit => l.t(
                "İki araç ve düzenlenebilir pist",
                "Two vehicles and a circuit",
            ),
        }
    }
    fn image(self) -> &'static [u8] {
        match self {
            Self::Island => include_bytes!("../../../docs/images/first.jpg"),
            Self::Lamp => include_bytes!("../previews/lamp-project.jpg"),
            Self::Shore => include_bytes!("../previews/shore-project.jpg"),
            Self::Rooms => include_bytes!("../previews/loft-detail.jpg"),
            Self::Studio => include_bytes!("../previews/scene-studio.jpg"),
            Self::Pier => include_bytes!("../previews/pier.jpg"),
            Self::Regent => include_bytes!("../previews/regent.jpg"),
            Self::Playground => include_bytes!("../previews/playground.jpg"),
            Self::Circuit => include_bytes!("../previews/circuit.jpg"),
        }
    }
}

fn folder(title: &str, create: bool) -> Option<PathBuf> {
    let mtm = MainThreadMarker::new()?;
    // SAFETY: Bu pencere yalnız AppKit'in ana iş parçacığında ve modal olarak
    // açılır. NSURL'den sahipli bir yol alınmadan panel serbest bırakılmaz.
    unsafe {
        let panel = NSOpenPanel::openPanel(mtm);
        panel.setCanChooseDirectories(true);
        panel.setCanChooseFiles(false);
        panel.setCanCreateDirectories(create);
        panel.setAllowsMultipleSelection(false);
        panel.setPrompt(Some(&NSString::from_str(title)));
        if panel.runModal() != NSModalResponseOK {
            return None;
        }
        Some(PathBuf::from(panel.URL()?.path()?.to_string()))
    }
}

#[derive(Default)]
struct Output {
    lines: VecDeque<String>,
    url: Option<String>,
    reports: Vec<(String, PathBuf)>,
    previews: Vec<preview::Preview>,
    result: Option<(bool, String)>,
}

fn open(item: &str, reveal: bool) {
    let mut cmd = Command::new("/usr/bin/open");
    if reveal {
        cmd.arg("-R");
    }
    // LaunchServices returns promptly. Reap without blocking the main thread.
    if let Ok(mut child) = cmd.arg(item).spawn() {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

impl Output {
    fn push(&mut self, s: String) {
        if self.lines.len() >= 120 {
            self.lines.pop_front();
        }
        let home = catalog::home();
        let text = match home.to_str().filter(|s| s.len() > 1) {
            Some(path) => s.replace(&format!("{path}/"), "~/"),
            None => s,
        };
        self.lines.push_back(text.chars().take(1000).collect());
    }
    fn receive(&mut self, line: String, task: Task, platform: Platform, project: Option<&Project>) {
        if task == Task::Run
            && platform == Platform::Web
            && self.url.is_none()
            && let Some(port) = line
                .strip_prefix("http://127.0.0.1:")
                .and_then(|s| s.strip_suffix('/'))
                .and_then(|s| s.parse::<u16>().ok())
                .filter(|p| *p > 0)
        {
            let url = format!("http://127.0.0.1:{port}/");
            #[cfg(not(test))]
            open(&url, false);
            self.url = Some(url);
        }
        if task == Task::Diagnose
            && let Some(p) = project
            && let Ok(event) = serde_json::from_str::<serde_json::Value>(&line)
            && event["projectId"].as_str() == Some(&p.id)
            && let (Some(side), Some(status), Some(relative)) = (
                event["platform"].as_str(),
                event["status"].as_str(),
                event["file"].as_str(),
            )
            && matches!(side, "metal" | "web")
            && let Ok(path) = p.path.join(relative).canonicalize()
            && path.starts_with(p.path.join(".luma/diagnostics"))
            && path.ends_with("latest.json")
        {
            let title = format!(
                "{} · {}",
                if side == "metal" { "Metal" } else { "WebGPU" },
                status
            );
            self.push(title.clone());
            if self.reports.len() >= 2 || self.reports.iter().any(|(_, seen)| seen == &path) {
                return;
            }
            if let Some(frame) = preview::Preview::load(p, &path, &event, title.clone()) {
                self.previews.push(frame);
            }
            self.reports.push((title, path));
            if let Some(issues) = event["issues"].as_array() {
                for issue in issues.iter().take(12) {
                    self.push(format!(
                        "{}   {}",
                        issue["code"].as_str().unwrap_or(""),
                        issue["message"].as_str().unwrap_or("")
                    ));
                }
            }
            return;
        }
        self.push(line)
    }
}

pub(super) struct Hub {
    pub active: bool,
    source: Option<source::Workspace>,
    bindings: Option<mapping::Editor>,
    pub(in crate::editor) binding_edits: Vec<mapping::Edit>,
    pub open_scene: Option<(PathBuf, String)>,
    scene_name: String,
    samples: PathBuf,
    create_scene: bool,
    pub returning: bool,
    page: Page,
    catalog: Catalog,
    selected: Option<Project>,
    trusted: Option<Project>,
    engine: PathBuf,
    candidate: Option<PathBuf>,
    search: String,
    template: Template,
    rust: bool,
    title: String,
    parent: PathBuf,
    platform: Platform,
    frame_gen: bool,
    output: Output,
    job: Option<Job>,
    textures: std::collections::HashMap<&'static str, egui::TextureHandle>,
    pub next_paint: Option<std::time::Instant>,
    pub closing: bool,
}

impl Hub {
    pub fn new() -> Self {
        let engine = catalog::engine().unwrap_or_default();
        let mut catalog = Catalog::new();
        // Seed the preview's examples only on first launch. An explicitly
        // emptied project list stays empty.
        if engine.ends_with("Engine")
            && let Some(kit) = engine.parent()
            && kit.join("VERSION.json").is_file()
            && catalog.first_launch()
        {
            for name in [
                "First Light Rust",
                "First Light TS",
                "Kıyı Nöbeti",
                "İki Oda Rust",
                "İki Oda TS",
            ] {
                if let Ok(p) = Project::open(&kit.join("Games").join(name), Lang::Tr) {
                    catalog.add(p)
                }
            }
        }
        Self {
            active: false,
            source: None,
            bindings: None,
            binding_edits: vec![],
            open_scene: None,
            scene_name: "main".into(),
            samples: Self::samples_dir(),
            create_scene: false,
            returning: false,
            page: Page::Projects,
            selected: catalog.items.first().map(|row| row.project.clone()),
            trusted: None,
            engine,
            catalog,
            search: String::new(),
            template: Template::Island,
            rust: false,
            title: String::new(),
            parent: catalog::home(),
            candidate: None,
            platform: Platform::Metal,
            frame_gen: false,
            output: Output::default(),
            job: None,
            textures: Default::default(),
            next_paint: None,
            closing: false,
        }
    }

    pub fn engine_dir(&self) -> &Path {
        &self.engine
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn show_projects(&mut self, returning: bool) {
        self.open_scene = None;
        self.active = true;
        self.returning = returning;
        self.page = Page::Projects;
        self.search.clear();
    }
    pub fn select_dir(&mut self, path: &Path, l: Lang) {
        if self.source.is_some() || self.mapping() || self.busy() {
            return;
        }
        match Project::open(path, l) {
            Ok(p) => {
                self.select(p, false);
                self.remember();
            }
            Err(e) => self.fail(e),
        }
    }
    pub fn choose(&mut self, l: Lang) {
        if !self.busy()
            && let Some(path) = folder(l.t("Proje aç", "Open project"), false)
        {
            self.select_dir(&path, l)
        }
    }
    pub fn new_project(&mut self) {
        if !self.busy() {
            self.create_form(self.template);
        }
    }
    fn create_form(&mut self, template: Template) {
        self.page = Page::Create;
        self.template = template;
        if template == Template::Shore {
            self.rust = false
        }
        self.output = Output::default();
    }
    fn select(&mut self, project: Project, new: bool) {
        self.create_scene = false;
        self.scene_name = "main".into();
        self.page = Page::Projects;
        self.search.clear();
        self.output = Output::default();
        self.frame_gen = false;
        self.trusted = new.then(|| project.clone());
        self.selected = Some(project);
    }
    fn remember(&mut self) {
        if let Some(p) = self.selected.clone() {
            self.catalog.add(p);
            self.catalog.save();
        }
    }
    fn locate(&mut self, old: &Project, path: &Path, lang: Lang) {
        match Project::open(path, lang) {
            Ok(moved) if moved.id == old.id && moved.language == old.language => {
                // Carry the pin across a move, without carrying trust across paths.
                for row in &mut self.catalog.items {
                    if &row.project == old {
                        row.project = moved.clone();
                    }
                }
                self.select(moved, false);
                self.remember();
            }
            _ => self.fail(lang.t(
                "Oyun kimliği uyuşmuyor. Ayrı bir proje olarak açabilirsiniz.",
                "Project IDs differ. Open the other project separately.",
            )),
        }
    }

    fn forget(&mut self, p: &Project) {
        self.catalog.items.retain(|r| &r.project != p);
        self.catalog.save();
        self.selected = self.catalog.items.first().map(|r| r.project.clone());
        self.frame_gen = false;
        self.trusted = None;
        self.output = Output::default();
    }

    fn trusted(&self) -> bool {
        self.selected.is_some() && self.selected == self.trusted
    }
    pub(super) fn fail(&mut self, error: impl Into<String>) {
        self.output.result = Some((false, error.into()));
    }

    pub(super) fn follow_document(&mut self, path: &Path, l: Lang) {
        match Project::open(path, l) {
            Ok(p) if self.selected.as_ref() != Some(&p) => {
                self.select(p, false);
                self.remember();
            }
            Err(e) => {
                self.trusted = None;
                self.selected = None;
                self.fail(e);
            }
            _ => {}
        }
    }

    fn samples_dir() -> PathBuf {
        std::env::var_os("LUMA_EDITOR_SAMPLES")
            .map(PathBuf::from)
            .unwrap_or_else(|| catalog::home().join("Luma Projects/Samples"))
    }

    // The first click creates a real independent project. Reopening a sample
    // always reads its saved document and never implicitly trusts its code.
    fn sample_project(&mut self, template: Template, l: Lang) -> Result<(), String> {
        if self.busy() || !Template::EDITABLE.contains(&template) {
            return Ok(());
        }
        let title = template.name(Lang::En);
        let parent = &self.samples;
        if !parent.is_absolute() {
            return Err("Invalid sample folder".into());
        }
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let root = parent.join(title);
        if root.symlink_metadata().is_ok() {
            let p = Project::open(&root, l)?;
            if p.title != title
                || !super::level::files::list(&p.path)?
                    .iter()
                    .any(|key| key == "main")
            {
                return Err(format!(
                    "{} · {}",
                    l.t(
                        "Mevcut klasör korundu. Yeni proje ile ayrı bir kopya oluştur.",
                        "Existing folder preserved. Create a separate copy via New project."
                    ),
                    root.display()
                ));
            }
            self.open_scene = Some((p.path.clone(), "main".into()));
            self.select(p, false);
            self.remember();
        } else {
            self.output = Output::default();
            self.job = Some(Job::start(
                Request {
                    engine: &self.engine,
                    task: Task::Create,
                    project: Some(&Project {
                        path: root,
                        title: title.into(),
                        language: "ts".into(),
                        id: String::new(),
                    }),
                    platform: Platform::Metal,
                    frame_gen: false,
                    template: template.key(),
                },
                l,
            )?);
        }
        Ok(())
    }

    fn start(&mut self, task: Task, l: Lang) {
        if self.busy() {
            return;
        }
        self.output = Output::default();
        let mut project = None;
        if task == Task::Create {
            if !catalog::valid_name(&self.title) {
                self.fail(l.t(
                    "Ad 1–80 karakter olmalı. Harf, sayı, boşluk, - ve _ kullanın.",
                    "Use 1–80 letters, numbers, spaces, - or _.",
                ));
                return;
            }
            project = Some(Project {
                path: self.parent.join(&self.title),
                title: self.title.clone(),
                language: if self.rust { "rust" } else { "ts" }.to_owned(),
                id: String::new(),
            });
        } else if matches!(task, Task::Run | Task::Diagnose | Task::Package) {
            if !self.trusted() {
                self.fail(l.t("Önce projeye güvenin.", "Trust the project first."));
                return;
            }
            project = self.selected.clone();
        }
        let platform = if task == Task::Run && self.platform == Platform::Both {
            Platform::Metal
        } else {
            self.platform
        };
        let req = Request {
            engine: &self.engine,
            task,
            project: project.as_ref(),
            platform,
            frame_gen: task == Task::Run && platform == Platform::Metal && self.frame_gen,
            template: self.template.key(),
        };
        match Job::start(req, l) {
            Ok(job) => {
                if matches!(task, Task::Run | Task::Diagnose | Task::Package) {
                    self.remember();
                }
                self.job = Some(job)
            }
            Err(msg) => {
                self.trusted = None;
                self.fail(msg)
            }
        }
    }

    pub fn poll(&mut self, l: Lang) {
        let Some(job) = &mut self.job else { return };
        let (task, platform) = (job.task, job.platform);
        let project = self.selected.as_ref();
        let out = &mut self.output;
        let result = job.poll(|s| out.receive(s, task, platform, project), l);
        if let Some(result) = result {
            self.job = None;
            self.output.url = None;
            match result {
                Ok(created) => {
                    if let Some(p) = created {
                        let sample = self.page == Page::Scenes;
                        if let Ok(keys) = super::level::files::list(&p.path)
                            && let Some(key) =
                                keys.iter().find(|key| *key == "main").or(keys.first())
                        {
                            self.open_scene = Some((p.path.clone(), key.clone()));
                        }
                        self.select(p, true);
                        self.remember();
                        if self.open_scene.is_none() {
                            self.open_source(l, false);
                        }
                        if !sample {
                            self.title.clear();
                        }
                    }
                    self.output.result = Some((
                        true,
                        match task {
                            Task::Create => l.t("Proje oluşturuldu", "Project created"),
                            Task::Run => l.t("Oyun kapandı", "Game closed"),
                            Task::Diagnose => l.t("Tanı tamamlandı", "Diagnostics complete"),
                            Task::Package => l.t("Paket hazır", "Build ready"),
                            Task::Doctor => l.t("Araçlar hazır", "Tools ready"),
                            Task::Install => l.t("Kurulum tamamlandı", "Setup complete"),
                        }
                        .into(),
                    ));
                }
                Err(e) => self.fail(e),
            }
        }
    }
    pub fn cancel(&mut self) {
        if let Some(job) = &mut self.job {
            job.cancel()
        }
    }

    pub fn update(&mut self, ctx: &egui::Context, l: &mut Lang, supported: bool) -> Option<Action> {
        self.poll(*l);
        let out = if self.mapping() {
            self.mapping_ui(ctx, *l)
        } else if self.source.is_some() {
            self.source_ui(ctx, l)
        } else {
            self.ui(ctx, l, supported)
        };
        if self.open_scene.is_some() {
            return Some(Action::OpenDocument);
        }
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        out
    }
}
