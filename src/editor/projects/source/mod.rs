//! UI08 · native source workspace. Opening untrusted source never runs it.
//! Commands and the language bridge use the same explicit session trust.
mod service;
mod syntax;
#[cfg(test)]
mod tests;
mod view;
use super::{
    Action, Hub, Lang, Platform, Task,
    catalog::{self, Project},
};
use crate::editor::level::files;
use luma_engine::editor_scene::project_file;
use serde::{Deserialize, Serialize};
use service::{Destination, Issue, Item, Service};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc::TryRecvError,
    time::{Duration, Instant},
};

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
struct Position {
    line: usize,
    character: usize,
}

fn byte(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(i, _)| i)
}
impl Position {
    fn at(text: &str, index: usize) -> Self {
        let before = &text[..byte(text, index)];
        Self {
            line: before.matches('\n').count(),
            character: before.rsplit('\n').next().unwrap().encode_utf16().count(),
        }
    }
    fn index(self, text: &str) -> usize {
        let mut point = 0;
        for (i, line) in text.split_inclusive('\n').enumerate() {
            if i == self.line {
                let mut units = 0;
                for c in line.chars() {
                    units += c.len_utf16();
                    if c == '\n' || units > self.character {
                        break;
                    }
                    point += 1;
                }
                return point;
            }
            point += line.chars().count();
        }
        point
    }
}

fn sources(project: &Project) -> Vec<String> {
    fn walk(base: &Path, folder: &str, found: &mut Vec<String>, budget: &mut usize) {
        let path = base.join(folder);
        if !path.symlink_metadata().is_ok_and(|m| m.is_dir()) || folder.matches('/').count() > 16 {
            return;
        }
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                if *budget == 0 {
                    return;
                }
                *budget -= 1;
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target") {
                    continue;
                }
                let file = format!("{folder}/{name}");
                if let Ok(t) = entry.file_type() {
                    if t.is_dir() {
                        walk(base, &file, found, budget);
                    } else if t.is_file() && (file.ends_with(".rs") || file.ends_with(".ts")) {
                        found.push(file)
                    }
                }
            }
        }
    }
    let mut paths = Vec::new();
    walk(&project.path, "src", &mut paths, &mut 4096);
    paths.sort();
    paths
}

struct Buffer {
    file: String,
    original: String,
    text: String,
    cursor: usize,
    issues: Vec<Issue>,
    version: u64,
    epoch: u64,
}
impl Buffer {
    fn load(project: &Project, engine: &Path, file: &str, epoch: u64) -> Result<Self, String> {
        let (base, part) = if let Some(part) = file.strip_prefix("@luma/") {
            if !(part.starts_with("ts/") || part.starts_with("src/") || part.starts_with("game/")) {
                return Err(file.into());
            }
            (engine, part)
        } else {
            if !file.starts_with("src/") {
                return Err(file.into());
            }
            (project.path.as_path(), file)
        };
        if !part.ends_with(".rs") && !part.ends_with(".ts") {
            return Err(file.into());
        }
        let path = project_file(base, part)?;
        let data = catalog::read_small(&path).map_err(|e| format!("{file} · {e}"))?;
        let text = String::from_utf8(data).map_err(|e| e.to_string())?;
        if text.len() > 512 * 1024 || text.contains('\0') {
            return Err(format!("{file} · UTF-8 · 512 KiB"));
        }
        Ok(Self {
            original: text.clone(),
            text,
            file: file.to_owned(),
            cursor: 0,
            issues: vec![],
            version: 0,
            epoch,
        })
    }
    fn sdk(&self) -> bool {
        self.file.starts_with("@luma/")
    }
    fn dirty(&self) -> bool {
        self.text != self.original
    }
    fn save(&mut self, p: &Project, lang: Lang) -> Result<(), String> {
        if !self.dirty() {
            return Ok(());
        }
        if self.sdk() {
            return Err(self.file.clone());
        }
        if self.text.len() > 512 * 1024 || self.text.contains('\0') {
            return Err(format!("{} · UTF-8 · 512 KiB", self.file));
        }
        files::replace(
            &p.path,
            &self.file,
            self.original.as_bytes(),
            self.text.as_bytes(),
            || p.current(lang),
        )?;
        self.original.clone_from(&self.text);
        Ok(())
    }
}

#[derive(Copy, Clone)]
enum Exit {
    Projects,
    Scene,
    Quit,
    Close(usize),
    Reload,
}
pub(super) struct Workspace {
    p: Project,
    engine: PathBuf,
    paths: Vec<String>,
    tabs: Vec<Buffer>,
    current: usize,
    service: Option<Service>,
    seq: u64,
    epoch: u64,
    request: Option<(u64, usize)>,
    due: Option<Instant>,
    auto: Option<Instant>,
    items: Vec<Item>,
    selected: usize,
    reveal: Option<(usize, usize)>,
    back: Vec<Destination>,
    filter: String,
    find: String,
    search: bool,
    show_files: bool,
    show_problems: bool,
    console: bool,
    size: f32,
    message: Option<String>,
    error: Option<String>,
    exit: Option<Exit>,
    confirm: Option<Exit>,
    run: Option<Task>,
    save: bool,
    trusted: bool,
    focus_find: bool,
    return_to_scene: bool,
    file_name: String,
    creating: bool,
    sample: bool,
}
impl Workspace {
    fn new(
        p: Project,
        engine: PathBuf,
        l: Lang,
        trusted: bool,
        return_to_scene: bool,
        example: Option<String>,
    ) -> Result<Self, String> {
        let sample = example.is_some();
        let paths = if sample {
            let mut files = fs::read_dir(engine.join("game"))
                .map_err(|e| e.to_string())?
                .flatten()
                .filter_map(|d| d.file_name().into_string().ok())
                .filter(|n| n.ends_with(".ts"))
                .map(|n| format!("@luma/game/{n}"))
                .collect::<Vec<_>>();
            files.sort();
            files.push("@luma/ts/entry.ts".into());
            files.push("@luma/ts/engine.ts".into());
            files
        } else {
            p.current(l)?;
            sources(&p)
        };
        let entry = Buffer::load(&p, &engine, example.as_deref().unwrap_or(p.entry()), 0)?;
        let mut w = Self {
            p,
            engine,
            paths,
            tabs: vec![entry],
            current: 0,
            service: None,
            seq: 0,
            epoch: 0,
            request: None,
            due: None,
            auto: None,
            items: vec![],
            selected: 0,
            reveal: Some((0, 0)),
            back: vec![],
            filter: String::new(),
            find: String::new(),
            search: false,
            show_files: true,
            show_problems: true,
            console: false,
            size: 14.,
            message: None,
            error: None,
            exit: None,
            confirm: None,
            run: None,
            save: false,
            trusted: false,
            focus_find: false,
            return_to_scene,
            file_name: String::new(),
            creating: false,
            sample,
        };
        if trusted {
            w.connect(l);
        }
        Ok(w)
    }
    fn connect(&mut self, l: Lang) {
        if self.sample {
            return;
        }
        self.trusted = true;
        self.error = None;
        match Service::start(&self.p, &self.engine, l) {
            Ok(s) => {
                self.service = Some(s);
                self.due = Some(Instant::now());
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn active(&self) -> &Buffer {
        &self.tabs[self.current]
    }
    fn dirty(&self) -> bool {
        self.tabs.iter().any(Buffer::dirty)
    }
    fn save_all(&mut self, l: Lang) -> bool {
        if !self.trusted {
            return !self.dirty();
        }
        for b in &mut self.tabs {
            if let Err(e) = b.save(&self.p, l) {
                self.error = Some(e);
                return false;
            }
        }
        self.error = None;
        self.message = Some(l.t("Kaydedildi", "Saved").into());
        true
    }
    fn file(&mut self, file: &str) -> Result<(), String> {
        let i = if let Some(i) = self.tabs.iter().position(|b| b.file == file) {
            i
        } else {
            if self.tabs.len() >= 24 {
                return Err("24 · Sekme sınırı / Open tab limit".into());
            }
            self.epoch += 1;
            self.tabs
                .push(Buffer::load(&self.p, &self.engine, file, self.epoch)?);
            self.tabs.len() - 1
        };
        self.select(i);
        Ok(())
    }
    fn select(&mut self, i: usize) {
        self.current = i;
        let at = self.active().cursor;
        self.reveal = Some((at, at));
        self.items.clear();
        self.request = None;
        self.auto = None;
        self.due = Some(Instant::now());
        self.error = None;
        self.message = None;
    }
    fn go(&mut self, target: Destination, record: bool) {
        let b = self.active();
        let old = Destination {
            file: b.file.clone(),
            position: Position::at(&b.text, b.cursor),
        };
        if let Err(e) = self.file(&target.file) {
            self.error = Some(e);
            return;
        }
        if record {
            if self.back.len() >= 64 {
                self.back.remove(0);
            }
            self.back.push(old)
        }
        let at = target.position.index(&self.active().text);
        self.reveal = Some((at, at));
    }
    fn create(&mut self, l: Lang) -> Result<(), String> {
        if !self.trusted {
            return Err("Trust required".into());
        }
        self.p.current(l)?;
        let ext = if self.p.language == "ts" {
            ".ts"
        } else {
            ".rs"
        };
        let name = self.file_name.trim().trim_end_matches(ext);
        if name.is_empty()
            || name.len() > 96
            || !name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            return Err(l
                .t(
                    "Yalnız harf, sayı, alt çizgi veya tire kullan.",
                    "Use letters, digits, underscore or hyphen.",
                )
                .into());
        }
        project_file(&self.p.path, self.p.entry())?;
        let file = format!("src/{name}{ext}");
        fs::File::create_new(self.p.path.join(&file)).map_err(|e| e.to_string())?;
        self.paths = sources(&self.p);
        self.creating = false;
        self.file_name.clear();
        self.file(&file)
    }
    fn leave(&mut self, exit: Exit, force: bool) {
        let needs = match exit {
            Exit::Close(i) => self.tabs[i].dirty(),
            Exit::Reload => self.active().dirty(),
            _ => self.dirty(),
        };
        if needs && !force {
            self.confirm = Some(exit);
            return;
        }
        self.confirm = None;
        match exit {
            Exit::Close(i) if self.tabs.len() > 1 => {
                self.tabs.remove(i);
                self.select(
                    (self.current - usize::from(i < self.current)).min(self.tabs.len() - 1),
                );
            }
            Exit::Close(_) => {
                self.exit = Some(if self.return_to_scene {
                    Exit::Scene
                } else {
                    Exit::Projects
                })
            }
            Exit::Reload => {
                self.epoch += 1;
                match Buffer::load(&self.p, &self.engine, &self.active().file, self.epoch) {
                    Ok(b) => {
                        self.tabs[self.current] = b;
                        self.select(self.current);
                    }
                    Err(e) => self.error = Some(e),
                }
            }
            _ => self.exit = Some(exit),
        }
    }
    fn changed(&mut self) {
        self.due = Some(Instant::now() + Duration::from_millis(400));
        self.request = None;
        self.auto = None;
        self.items.clear();
        let b = &mut self.tabs[self.current];
        b.version = 0;
        b.issues.clear();
        self.message = None;
    }
    fn query(&mut self, op: &str, l: Lang) {
        let Some(service) = &self.service else { return };
        let b = &self.tabs[self.current];
        if b.sdk() || (self.p.language == "ts") != b.file.ends_with(".ts") {
            return;
        }
        self.seq += 1;
        let n = self.seq;
        if service.request(n, op, &b.file, &b.text, Position::at(&b.text, b.cursor)) {
            if op != "check" {
                self.request = Some((n, b.cursor));
            }
            self.tabs[self.current].version = n;
        } else {
            self.error = Some(l.t("Dil servisi meşgul.", "Language service busy.").into());
        }
    }
    fn accept(&mut self, text: &str) {
        let b = &mut self.tabs[self.current];
        if !self.trusted || b.sdk() {
            return;
        }
        let at = byte(&b.text, b.cursor);
        let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let start = b.text[..at].trim_end_matches(ident).len();
        let end = b.text.len() - b.text[at..].trim_start_matches(ident).len();
        b.text.replace_range(start..end, text);
        b.cursor = b.text[..start + text.len()].chars().count();
        self.reveal = Some((b.cursor, b.cursor));
        self.changed();
    }
    fn poll(&mut self, ctx: &egui::Context, l: Lang) {
        while let Some(s) = &self.service {
            let r = match s.replies.try_recv() {
                Ok(r) => r,
                Err(TryRecvError::Empty) => break,
                Err(_) => {
                    self.service = None;
                    self.request = None;
                    self.error.get_or_insert_with(|| {
                        l.t("Dil servisi kapandı", "Language service stopped")
                            .into()
                    });
                    break;
                }
            };
            if r.op == "ready" {
                self.service.as_mut().unwrap().ready = true;
                continue;
            }
            if let Some(e) = r.error {
                self.error = Some(e);
                self.request = None;
                continue;
            }
            if r.op == "check" {
                if let Some(b) = self
                    .tabs
                    .iter_mut()
                    .find(|b| b.file == r.file && b.version == r.seq)
                {
                    b.issues = r.issues;
                }
                continue;
            }
            if !self.request.is_some_and(|(seq, _)| seq == r.seq) {
                continue;
            }
            let (_, at) = self.request.take().unwrap();
            if self.active().cursor != at || self.active().file != r.file {
                continue;
            }
            if r.op == "definition" {
                if let Some(target) = r.target {
                    self.go(target, true);
                } else {
                    self.message = Some(
                        l.t("Projede tanım bulunamadı", "No definition in this project")
                            .into(),
                    );
                }
            } else {
                self.items = r.items;
                self.selected = 0;
            }
        }
        let now = Instant::now();
        if self.auto.is_some_and(|t| t <= now) {
            self.auto = None;
            self.query("completion", l);
        }
        if self.due.is_some_and(|t| t <= now) {
            self.due = None;
            self.query("check", l);
        }
        if self.due.is_some()
            || self.auto.is_some()
            || self.request.is_some()
            || self.service.as_ref().is_some_and(|s| !s.ready)
        {
            ctx.request_repaint_after(Duration::from_millis(50));
        } else if self.service.is_some() {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
    }
}

impl Hub {
    pub(in crate::editor) fn coding(&self) -> bool {
        self.source.is_some()
    }
    pub(in crate::editor) fn source_dirty(&self) -> bool {
        self.source.as_ref().is_some_and(Workspace::dirty)
    }
    pub(in crate::editor) fn save_source(&mut self) {
        if let Some(w) = &mut self.source {
            w.save = true;
        }
    }
    pub(in crate::editor) fn source_home(&mut self) {
        if let Some(w) = &mut self.source {
            w.leave(Exit::Projects, false);
        }
    }
    pub(in crate::editor) fn confirm_source_quit(&mut self) -> bool {
        if self.source_dirty()
            && let Some(w) = &mut self.source
        {
            self.closing = false;
            w.leave(Exit::Quit, false);
            return true;
        }
        false
    }
    pub(in crate::editor) fn open_source(&mut self, l: Lang, from_scene: bool) {
        if self.busy() || self.coding() {
            return;
        }
        if let Some(p) = self.selected.clone() {
            match Workspace::new(p, self.engine.clone(), l, self.trusted(), from_scene, None) {
                Ok(w) => self.source = Some(w),
                Err(e) => self.fail(e),
            }
        }
    }
    pub(in crate::editor) fn open_example(&mut self, slot: usize, l: Lang) {
        let name = match crate::native::SCENES.get(slot).copied().unwrap_or_default() {
            "studio-blue" => "studio",
            "sunset" => "sky",
            "atelier-detail" => "atelier",
            "loft" | "loft-detail" | "listening" | "listening-detail" => "interiors",
            "night-desk" | "night-window" | "night-tour" | "night-plan" => "night",
            x => x,
        };
        let file = if name.is_empty() {
            "@luma/ts/entry.ts".into()
        } else {
            format!("@luma/game/{name}.ts")
        };
        let sdk = Project {
            path: self.engine.clone(),
            id: String::new(),
            title: "Luma".into(),
            language: "ts".into(),
        };
        match Workspace::new(sdk, self.engine.clone(), l, false, true, Some(file)) {
            Ok(w) => self.source = Some(w),
            Err(e) => self.fail(e),
        }
    }
    pub(super) fn source_ui(&mut self, ctx: &egui::Context, l: &mut Lang) -> Option<Action> {
        let mut w = self.source.take()?;
        let lang = *l;
        if w.trusted
            && (self.selected.as_ref() != Some(&w.p) || !self.trusted() || self.engine != w.engine)
        {
            w.trusted = false;
            w.service = None;
        }
        w.poll(ctx, lang);
        w.ui(ctx, self, l);
        if w.save {
            w.save = false;
            w.save_all(lang);
        }
        if let Some(task) = w.run.take()
            && w.save_all(lang)
        {
            self.start(task, lang);
            w.console = true;
        }
        ctx.request_repaint_after(Duration::from_millis(400));
        match w.exit.take() {
            Some(Exit::Scene) => return Some(Action::Workspace),
            Some(Exit::Quit) => return Some(Action::Quit),
            Some(Exit::Projects) => self.show_projects(self.returning),
            _ => self.source = Some(w),
        }
        None
    }
}
