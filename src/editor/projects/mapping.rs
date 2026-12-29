//! U06 · edit only Game.json/input. Keep other fields, spelling and paths intact.
use super::{Hub, Lang, Project, catalog};
use crate::editor::{level::files, theme::*};
mod view;
use luma_engine::actions::{self, Binding, Bindings, KEYS, PAD};
use std::path::PathBuf;

pub(in crate::editor) struct Edit {
    pub path: PathBuf,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
}
pub(super) struct Editor {
    project: Project,
    before: Vec<u8>,
    entries: Vec<(String, Vec<Binding>)>,
    error: Option<String>,
    filter: String,
    listening: Option<(usize, usize)>,
    focus_new: bool,
    pub scene: bool,
}
fn driving() -> &'static Bindings {
    static PRESET: std::sync::LazyLock<Bindings> = std::sync::LazyLock::new(|| {
        let preset = serde_json::from_str(include_str!("../../../scripts/vehicles/driving.json"))
            .expect("bundled driving input");
        actions::validate(&preset).expect("valid driving input");
        preset
    });
    &PRESET
}

fn missing_driving(
    entries: &[(String, Vec<Binding>)],
) -> impl Iterator<Item = (&'static String, &'static Vec<Binding>)> {
    driving()
        .iter()
        .filter(move |(key, _)| !entries.iter().any(|(name, _)| name == *key))
}

fn encode(before: &[u8], map: &Bindings) -> Result<Vec<u8>, String> {
    actions::validate(map)?;
    #[derive(serde::Deserialize)]
    struct Fields<'a> {
        #[serde(borrow)]
        input: Option<&'a serde_json::value::RawValue>,
    }
    let data = std::str::from_utf8(before).map_err(|e| e.to_string())?;
    let fields: Fields = serde_json::from_str(data).map_err(|e| e.to_string())?;
    let formatted = serde_json::to_string_pretty(map)
        .map_err(|e| e.to_string())?
        .replace('\n', "\n  ");
    let mut updated = data.to_owned();
    if let Some(raw) = fields.input {
        let i = raw.get().as_ptr() as usize - data.as_ptr() as usize;
        updated.replace_range(i..i + raw.get().len(), &formatted);
    } else {
        let end = data.rfind('}').ok_or("Game.json")?;
        let at = data[..end].trim_end().len();
        updated.insert_str(at, &format!(",\n  \"input\": {formatted}"));
    }
    let mut previous: serde_json::Value = serde_json::from_str(data).map_err(|e| e.to_string())?;
    // The JSON writer emits a shortest round-tripping f32 (e.g. 0.13).
    // json!(map) widens it to f64 instead, causing false mismatches. Check
    // inputs as the player will load them, and every other field as JSON.
    let mut next: serde_json::Value = serde_json::from_str(&updated).map_err(|e| e.to_string())?;
    if updated.len() > 2 * 1024 * 1024
        || !next["input"].is_object()
        || actions::read(&next)? != *map
    {
        return Err("Game.json · girdi değişti / input mismatch".into());
    }
    for doc in [&mut previous, &mut next] {
        doc.as_object_mut().ok_or("Game.json")?.remove("input");
    }
    if next != previous {
        return Err("Game.json · güncelleme reddedildi / update refused".into());
    }
    Ok(updated.into_bytes())
}
impl Editor {
    fn open(project: Project, l: Lang, scene: bool) -> Result<Self, String> {
        project.current(l)?;
        let before =
            catalog::read_small(&project.path.join("Game.json")).map_err(|e| e.to_string())?;
        let doc = serde_json::from_slice(&before).map_err(|e| e.to_string())?;
        let map = actions::read(&doc)?;
        Ok(Self {
            project,
            before,
            entries: map.into_iter().collect(),
            error: None,
            filter: String::new(),
            listening: None,
            focus_new: false,
            scene,
        })
    }
    fn add_driving(&mut self) {
        let additions: Vec<_> = missing_driving(&self.entries)
            .map(|(name, list)| (name.clone(), list.clone()))
            .collect();
        if additions.is_empty() || self.entries.len() + additions.len() > actions::MAX_ACTIONS {
            return;
        }
        self.entries.extend(additions);
        self.filter.clear();
        self.listening = None;
        self.error = None;
    }

    fn save(&self, l: Lang) -> Result<Edit, String> {
        let map: Bindings = self.entries.iter().cloned().collect();
        if map.len() != self.entries.len() {
            return Err(l
                .t(
                    "Eylem adları benzersiz olmalı.",
                    "Action names must be unique.",
                )
                .into());
        }
        let after = encode(&self.before, &map)?;
        let path = &self.project.path;
        files::replace(path, "Game.json", &self.before, &after, || {
            self.project.current(l)
        })?;
        Ok(Edit {
            path: path.clone(),
            before: self.before.clone(),
            after,
        })
    }
    pub(super) fn record(&mut self, code: winit::keyboard::KeyCode, l: Lang) {
        use winit::keyboard::KeyCode;
        let Some((row, column)) = self.listening.take() else {
            return;
        };
        self.error = None;
        if code == KeyCode::Escape {
            return;
        }
        let source = if code == KeyCode::NumpadEnter {
            "Enter".into()
        } else {
            format!("{code:?}")
        };
        if !KEYS.contains(&source.as_str()) {
            self.error = Some(
                l.t(
                    "Bu tuş oyunlarda kullanılamıyor.",
                    "This key is unavailable for games.",
                )
                .into(),
            );
            return;
        }
        let Some((_, items)) = self.entries.get_mut(row) else {
            return;
        };
        if items
            .iter()
            .enumerate()
            .any(|(i, b)| i != column && b.source == source)
        {
            self.error = Some(
                l.t(
                    "Bu tuş zaten bu eyleme bağlı.",
                    "This action already uses this key.",
                )
                .into(),
            );
            return;
        }
        if let Some(binding) = items.get_mut(column) {
            binding.source = source;
            binding.dead_zone = 0.;
        }
    }
}
impl Hub {
    pub(in crate::editor) fn capture_binding(
        &mut self,
        event: &winit::event::WindowEvent,
        l: Lang,
    ) -> bool {
        use winit::{event::WindowEvent, keyboard::PhysicalKey};
        let Some(editor) = self.bindings.as_mut().filter(|e| e.listening.is_some()) else {
            return false;
        };
        match event {
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if event.state.is_pressed()
                    && !event.repeat
                    && !*is_synthetic
                    && let PhysicalKey::Code(code) = event.physical_key
                {
                    editor.record(code, l);
                }
                true
            }
            WindowEvent::Focused(false)
            | WindowEvent::MouseInput {
                state: winit::event::ElementState::Pressed,
                ..
            } => {
                editor.listening = None;
                false
            }
            _ => false,
        }
    }
    pub(in crate::editor) fn mapping(&self) -> bool {
        self.bindings.is_some()
    }
    pub(in crate::editor) fn open_mapping(&mut self, l: Lang, scene: bool) {
        if self.busy() {
            return;
        }
        if let Some(p) = self.selected.clone() {
            match Editor::open(p, l, scene) {
                Ok(editor) => self.bindings = Some(editor),
                Err(e) => self.fail(e),
            }
        }
    }
    pub(super) fn mapping_ui(&mut self, ctx: &egui::Context, l: Lang) -> Option<super::Action> {
        let mut editor = self.bindings.take()?;
        let request = editor.show(ctx, l);
        let close = match request {
            view::Request::Cancel => true,
            view::Request::Save => match editor.save(l) {
                Ok(edit) => {
                    self.binding_edits.push(edit);
                    true
                }
                Err(e) => {
                    editor.error = Some(e);
                    false
                }
            },
            view::Request::Stay => false,
        };
        if !close {
            self.bindings = Some(editor);
        } else if editor.scene {
            return Some(super::Action::Workspace);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        None
    }
}
#[test]
fn mappings_only_change_the_named_section_and_detect_external_writes() {
    let root = super::tests::root("bindings");
    let p = super::tests::sample(&root, "Kontrol");
    let file = root.join("Game.json");
    let manifest =
        std::fs::read_to_string(&file)
            .unwrap()
            .replacen('{', "{\n  \"custom\": 1.0000,", 1);
    std::fs::write(&file, &manifest).unwrap();
    let mut editor = Editor::open(p.clone(), Lang::Tr, false).unwrap();
    editor.entries.push((
        "drive".into(),
        vec![Binding {
            source: "KeyW".into(),
            scale: 1.,
            dead_zone: 0.,
        }],
    ));
    let edit = editor.save(Lang::Tr).unwrap();
    assert!(std::str::from_utf8(&edit.after).unwrap().contains("1.0000"));
    assert!(editor.save(Lang::Tr).is_err());
    let mut e = Editor::open(p, Lang::Tr, false).unwrap();
    e.entries[0].1[0].source = "PadRightTrigger".into();
    e.save(Lang::En).unwrap();
    assert!(
        std::fs::read_to_string(file)
            .unwrap()
            .contains("PadRightTrigger")
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn decimal_gamepad_bindings_survive_keyboard_rebinding_and_repeated_saves() {
    let source = br#"{"schema":1, "custom": 1.0000, "input":{"steer":[{"source":"KeyA","scale":-1},{"source":"PadLeftX","deadZone":0.13}],"gas":[{"source":"PadRightTrigger","scale":0.81,"deadZone":0.04}]}}"#;
    let mut map = actions::read(&serde_json::from_slice(source).unwrap()).unwrap();
    map.get_mut("steer").unwrap()[0].source = "KeyJ".into();
    let saved = encode(source, &map).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(actions::read(&value).unwrap(), map);
    assert!(std::str::from_utf8(&saved).unwrap().contains("1.0000"));
    assert_eq!(encode(&saved, &map).unwrap(), saved);
}

#[test]
fn recording_a_key_keeps_the_sign_and_never_overwrites_a_duplicate() {
    use winit::keyboard::KeyCode;
    let root = super::tests::root("recording");
    let p = super::tests::sample(&root, "Tuş");
    let mut editor = Editor::open(p, Lang::Tr, false).unwrap();
    let list = vec![
        Binding {
            source: "PadLeftX".into(),
            scale: -1.,
            dead_zone: 0.15,
        },
        Binding {
            source: "KeyD".into(),
            scale: 1.,
            dead_zone: 0.,
        },
    ];
    editor.entries.push(("steer".into(), list.clone()));
    for key in [KeyCode::KeyD, KeyCode::F9, KeyCode::Escape] {
        editor.listening = Some((0, 0));
        editor.record(key, Lang::Tr);
        assert_eq!(editor.error.is_some(), key != KeyCode::Escape);
        assert_eq!(editor.entries[0].1, list);
        assert!(editor.listening.is_none());
    }
    editor.listening = Some((0, 0));
    editor.record(KeyCode::KeyJ, Lang::En);
    assert!(editor.error.is_none());
    let b = &editor.entries[0].1[0];
    assert_eq!((b.source.as_str(), b.scale, b.dead_zone), ("KeyJ", -1., 0.));
    let change = editor.save(Lang::En).unwrap();
    let reloaded: serde_json::Value = serde_json::from_slice(&change.after).unwrap();
    let bindings = actions::read(&reloaded).unwrap();
    assert_eq!(bindings["steer"], editor.entries[0].1);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn driving_preset_keeps_custom_axes_and_only_commits_on_save() {
    let root = super::tests::root("preset");
    let p = super::tests::sample(&root, "Garaj");
    let mut editor = Editor::open(p.clone(), Lang::Tr, false).unwrap();
    let axis = vec![Binding {
        source: "KeyJ".into(),
        scale: -1.,
        dead_zone: 0.17,
    }];
    editor.entries.push(("steer".into(), axis.clone()));
    editor
        .entries
        .push(("signal".into(), driving()["reset"].clone()));
    editor.listening = Some((0, 0));
    editor.add_driving();
    let merged = editor.entries.clone();
    assert!(editor.listening.is_none());
    assert_eq!(merged.len(), 10);
    assert_eq!(merged[0].1, axis);
    assert_eq!(merged[1].0, "signal");
    assert!(
        Editor::open(p.clone(), Lang::En, false)
            .unwrap()
            .entries
            .is_empty()
    );
    editor.add_driving();
    assert_eq!(merged, editor.entries);
    editor.save(Lang::Tr).unwrap();
    let saved = Editor::open(p, Lang::Tr, true).unwrap();
    let map: Bindings = saved.entries.into_iter().collect();
    assert_eq!(map["steer"], axis);
    assert_eq!(map["throttle"], driving()["throttle"]);
    editor.entries = (0..actions::MAX_ACTIONS - 1)
        .map(|i| (format!("action{i}"), axis.clone()))
        .collect();
    let original = editor.entries.clone();
    editor.add_driving();
    assert_eq!(original, editor.entries);
    std::fs::remove_dir_all(root).unwrap();
}
