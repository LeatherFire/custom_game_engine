//! Oyun ekranı ve kimlikli değişiklikler. Editörün durumu veya olayları burada yok.
mod input;
#[cfg(all(test, target_os = "macos"))]
mod measure;
mod paint;
#[cfg(test)]
mod tests;

use crate::game::{Command, Commands};
pub(crate) use input::Runtime;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Anchor {
    #[default]
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Panel,
    Row,
    Column,
    Grid,
    List,
    Text,
    Heading,
    Button,
    Checkbox,
    Slider,
    Progress,
}

impl Kind {
    fn interactive(self) -> bool {
        matches!(self, Self::Button | Self::Checkbox | Self::Slider)
    }
}

/// Boyutlar mantıksal pikseldir. Kimlik tüm ekranda benzersizdir.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub kind: Kind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub value: f32,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub disabled: bool,
    pub width: Option<f32>,
    pub height: Option<f32>,
    #[serde(default)]
    pub grow: f32,
    #[serde(default = "gap")]
    pub gap: f32,
    #[serde(default)]
    pub padding: f32,
    #[serde(default = "columns")]
    pub columns: u16,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub modal: bool,
    #[serde(default)]
    pub children: Vec<Node>,
}

fn gap() -> f32 {
    8.
}
fn columns() -> u16 {
    2
}

impl Node {
    pub fn new(id: impl Into<String>, kind: Kind) -> Self {
        Self {
            id: id.into(),
            kind,
            text: String::new(),
            value: 0.,
            hidden: false,
            disabled: false,
            width: None,
            height: None,
            grow: 0.,
            gap: gap(),
            padding: 0.,
            columns: columns(),
            anchor: Anchor::Center,
            modal: false,
            children: Vec::new(),
        }
    }
    pub fn text(mut self, label: impl Into<String>) -> Self {
        self.text = label.into();
        self
    }
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = grow;
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }
    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = columns;
        self
    }
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }
    pub fn children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    fn validate(&self, depth: usize, ids: &mut HashSet<String>) -> Result<(), String> {
        if depth > 32 || ids.len() >= 4096 {
            return Err("Arayüz en çok 32 katman ve 4096 öğe içerebilir".into());
        }
        if self.id.is_empty()
            || self.id.trim() != self.id
            || self.id.starts_with('$')
            || self.id.len() > 128
            || self.id.chars().any(char::is_control)
            || !ids.insert(self.id.clone())
        {
            return Err(format!(
                "Geçersiz veya yinelenen arayüz kimliği · {}",
                self.id
            ));
        }
        if self.text.len() > 8192
            || !(0. ..=1.).contains(&self.value)
            || ![self.width, self.height]
                .into_iter()
                .flatten()
                .all(|n| (1. ..=16384.).contains(&n))
            || !(0. ..=100.).contains(&self.grow)
            || ![self.gap, self.padding]
                .iter()
                .all(|n| (0. ..=1024.).contains(n))
            || !(1..=32).contains(&self.columns)
            || self.modal && depth != 1
            || !self.children.is_empty()
                && !matches!(
                    self.kind,
                    Kind::Panel | Kind::Column | Kind::Row | Kind::Grid | Kind::List
                )
        {
            return Err(format!("Geçersiz arayüz öğesi · {}", self.id));
        }
        for node in &self.children {
            node.validate(depth + 1, ids)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub text: Option<String>,
    pub value: Option<f32>,
    pub disabled: Option<bool>,
    pub hidden: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Action {
    /// Escape tuşu için ayrılmış kimlik "$escape".
    pub id: String,
    /// Düğmede 1, seçim kutusunda 0/1, kaydırıcıda 0..=1. Değeri oyun kabul eder.
    pub value: f32,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum Edit {
    Mount { node: Node },
    Set { id: String, patch: Patch },
    Remove { id: String },
    Theme { theme: Theme },
    Pause { paused: bool },
}

pub struct Ui<'a>(&'a mut Commands);

impl Commands {
    /// Arayüz işlemleri diğer sahne komutlarıyla aynı tamponu kullanır.
    pub fn ui(&mut self) -> Ui<'_> {
        Ui(self)
    }
    pub(crate) fn ui_pause(&self, initial: bool) -> bool {
        self.pending
            .iter()
            .rev()
            .find_map(|c| match c {
                Command::Ui(edit) => match **edit {
                    Edit::Pause { paused } => Some(paused),
                    _ => None,
                },
                Command::Reset => Some(false),
                _ => None,
            })
            .unwrap_or(initial)
    }
}

impl Ui<'_> {
    fn send(&mut self, edit: Edit) {
        self.0.pending.push(Command::Ui(Box::new(edit)));
    }
    pub fn mount(&mut self, node: Node) {
        self.send(Edit::Mount { node });
    }
    pub fn remove(&mut self, id: impl Into<String>) {
        self.send(Edit::Remove { id: id.into() });
    }
    pub fn set(&mut self, id: impl Into<String>, patch: Patch) {
        self.send(Edit::Set {
            id: id.into(),
            patch,
        });
    }
    pub fn text(&mut self, id: impl Into<String>, text: impl Into<String>) {
        self.set(
            id,
            Patch {
                text: Some(text.into()),
                ..Default::default()
            },
        );
    }
    pub fn value(&mut self, id: impl Into<String>, value: f32) {
        self.set(
            id,
            Patch {
                value: Some(value),
                ..Default::default()
            },
        );
    }
    pub fn hidden(&mut self, id: impl Into<String>, hidden: bool) {
        self.set(
            id,
            Patch {
                hidden: Some(hidden),
                ..Default::default()
            },
        );
    }
    pub fn theme(&mut self, theme: Theme) {
        self.send(Edit::Theme { theme });
    }
    pub fn pause(&mut self, paused: bool) {
        self.send(Edit::Pause { paused });
    }
}

#[derive(Default)]
pub(crate) struct State {
    roots: Vec<Node>,
    theme: Theme,
    pub(crate) paused: bool,
    revision: u64,
    // Yalnız ağaç ekleme/silme sırasında yeniden hesaplanır.
    paths: std::collections::HashMap<String, Vec<usize>>,
}

impl State {
    fn index(&mut self) {
        fn add(
            nodes: &[Node],
            path: &mut Vec<usize>,
            map: &mut std::collections::HashMap<String, Vec<usize>>,
        ) {
            for (i, n) in nodes.iter().enumerate() {
                path.push(i);
                map.insert(n.id.clone(), path.clone());
                add(&n.children, path, map);
                path.pop();
            }
        }
        self.paths.clear();
        add(&self.roots, &mut vec![], &mut self.paths);
    }

    fn modal(&self) -> Option<usize> {
        self.roots.iter().rposition(|n| n.modal && !n.hidden)
    }

    fn node(&self, id: &str) -> Option<&Node> {
        let path = self.paths.get(id)?;
        let mut at = &self.roots[path[0]];
        for &i in &path[1..] {
            at = &at.children[i];
        }
        Some(at)
    }

    fn enabled(&self, id: &str) -> bool {
        let Some(path) = self.paths.get(id) else {
            return false;
        };
        if self.modal().is_some_and(|modal| path[0] != modal) {
            return false;
        }
        let mut list = &self.roots;
        for &i in path {
            if list[i].hidden || list[i].disabled {
                return false;
            }
            list = &list[i].children;
        }
        true
    }

    /// Eylemler son çizilen ekrana aittir. Rust oyunu önceki eylemde henüz
    /// dünyaya uygulanmamış komutlar yazmış olabilir. Metinleri ve bütün ağacı
    /// kopyalamadan yalnız odağı ve hedefin üst öğelerini etkileyenleri izle.
    pub(crate) fn accepts_action(&self, id: &str, commands: &Commands) -> bool {
        let target = if id == "$escape" {
            &[][..]
        } else {
            if !self.enabled(id) || !self.node(id).is_some_and(|n| n.kind.interactive()) {
                return false;
            }
            self.paths[id].as_slice()
        };
        if commands.is_empty() {
            return true;
        }
        if commands.ui_pause(self.paused) != self.paused {
            return false;
        }
        let original = self.modal().map(|i| self.roots[i].id.as_str());
        let mut modals: Vec<_> = self
            .roots
            .iter()
            .filter(|n| n.modal)
            .map(|n| (n.id.as_str(), n.hidden))
            .collect();
        let ancestor = |key: &str| self.paths.get(key).is_some_and(|p| target.starts_with(p));
        let mut hidden = HashSet::new();
        let mut disabled = HashSet::new();
        for command in &commands.pending {
            let edit = match command {
                Command::Reset => return false,
                Command::Ui(edit) => edit.as_ref(),
                _ => continue,
            };
            match edit {
                Edit::Remove { id } => {
                    // Aynı kimlikle yeniden eklense bile artık başka bir öğe.
                    if original == Some(id.as_str()) || ancestor(id) {
                        return false;
                    }
                    modals.retain(|(key, _)| *key != id.as_str());
                }
                Edit::Mount { node } if node.modal => modals.push((&node.id, node.hidden)),
                Edit::Set { id, patch } => {
                    if let Some(value) = patch.hidden
                        && let Some((_, flag)) =
                            modals.iter_mut().find(|(key, _)| *key == id.as_str())
                    {
                        *flag = value;
                    }
                    if ancestor(id) {
                        for (set, flag) in
                            [(&mut hidden, patch.hidden), (&mut disabled, patch.disabled)]
                        {
                            match flag {
                                Some(true) => {
                                    set.insert(id.as_str());
                                }
                                Some(false) => {
                                    set.remove(id.as_str());
                                }
                                None => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let top = modals
            .iter()
            .rev()
            .find(|(_, hidden)| !hidden)
            .map(|(id, _)| *id);
        top == original && hidden.is_empty() && disabled.is_empty()
    }

    pub(crate) fn apply(&mut self, edit: Edit) -> Result<(), String> {
        match edit {
            Edit::Mount { node } => {
                node.validate(1, &mut self.paths.keys().cloned().collect())?;
                self.roots.push(node);
                self.index();
            }
            Edit::Set { id, patch } => {
                let path = self
                    .paths
                    .get(&id)
                    .ok_or_else(|| format!("Arayüz öğesi bulunamadı · {id}"))?;
                let mut node = &mut self.roots[path[0]];
                for &i in &path[1..] {
                    node = &mut node.children[i];
                }
                if patch.text.as_ref().is_some_and(|s| s.len() > 8192)
                    || patch.value.is_some_and(|v| !(0. ..=1.).contains(&v))
                    || patch == Patch::default()
                {
                    return Err(format!("Geçersiz arayüz değişikliği · {id}"));
                }
                if let Some(v) = patch.text {
                    node.text = v;
                }
                if let Some(v) = patch.value {
                    node.value = v;
                }
                if let Some(v) = patch.hidden {
                    node.hidden = v;
                }
                if let Some(v) = patch.disabled {
                    node.disabled = v;
                }
            }
            Edit::Remove { id } => {
                let path = self
                    .paths
                    .get(&id)
                    .ok_or_else(|| format!("Arayüz öğesi bulunamadı · {id}"))?;
                let mut list = &mut self.roots;
                for &i in &path[..path.len() - 1] {
                    list = &mut list[i].children;
                }
                list.remove(path[path.len() - 1]);
                self.index();
            }
            Edit::Theme { theme } => self.theme = theme,
            Edit::Pause { paused } => self.paused = paused,
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Area {
    id: String,
    rect: egui::Rect,
    clip: egui::Rect,
    viewport: egui::Rect,
    max_scroll: f32,
}
