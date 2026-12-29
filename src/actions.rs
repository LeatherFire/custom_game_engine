//! U06 · The same evaluator runs before gameplay on Metal and WebGPU.
//! Edges belong to the aggregate action, not to individual device events.
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
};

#[cfg(target_os = "macos")]
mod controller;

pub const MAX_ACTIONS: usize = 64;
pub const MAX_BINDINGS: usize = 12;
/// First 17 slots follow the Web Gamepad "standard" button order. Axes follow,
/// with positive Y pointing down. macOS axes are converted at the boundary.
pub const PAD: [&str; 21] = [
    "PadA",
    "PadB",
    "PadX",
    "PadY",
    "PadLeftShoulder",
    "PadRightShoulder",
    "PadLeftTrigger",
    "PadRightTrigger",
    "PadSelect",
    "PadStart",
    "PadLeftStick",
    "PadRightStick",
    "PadUp",
    "PadDown",
    "PadLeft",
    "PadRight",
    "PadHome",
    "PadLeftX",
    "PadLeftY",
    "PadRightX",
    "PadRightY",
];
pub const KEYS: &[&str] = &[
    "KeyA",
    "KeyB",
    "KeyC",
    "KeyD",
    "KeyE",
    "KeyF",
    "KeyG",
    "KeyH",
    "KeyI",
    "KeyJ",
    "KeyK",
    "KeyL",
    "KeyM",
    "KeyN",
    "KeyO",
    "KeyP",
    "KeyQ",
    "KeyR",
    "KeyS",
    "KeyT",
    "KeyU",
    "KeyV",
    "KeyW",
    "KeyX",
    "KeyY",
    "KeyZ",
    "Digit0",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "Digit5",
    "Digit6",
    "Digit7",
    "Digit8",
    "Digit9",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
    "Space",
    "Enter",
    "Tab",
    "Backspace",
    "ShiftLeft",
    "ShiftRight",
    "Minus",
    "Equal",
    "Comma",
    "Period",
    "Slash",
    "Semicolon",
    "Quote",
    "BracketLeft",
    "BracketRight",
    "Backquote",
    "Backslash",
    "MouseLeft",
    "MouseMiddle",
    "MouseRight",
];

fn one() -> f32 {
    1.
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Binding {
    pub source: String,
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub dead_zone: f32,
}
pub type Bindings = BTreeMap<String, Vec<Binding>>;

pub fn validate(bindings: &Bindings) -> Result<(), String> {
    if bindings.len() > MAX_ACTIONS {
        return Err("Game.json · input · en fazla 64 eylem".into());
    }
    let mut ids = std::collections::HashSet::new();
    for (name, list) in bindings {
        if !crate::document::valid_id(name)
            || !ids.insert(id(name))
            || list.is_empty()
            || list.len() > MAX_BINDINGS
        {
            return Err(format!(
                "Game.json · input · {name} · 1–12 bağlantı ve benzersiz eylem adı gerekiyor"
            ));
        }
        let mut seen = std::collections::HashSet::new();
        for b in list {
            if !(PAD.contains(&b.source.as_str()) || KEYS.contains(&b.source.as_str()))
                || !(-1.0..=1.0).contains(&b.scale)
                || b.scale == 0.
                || !(0.0..=0.95).contains(&b.dead_zone)
                || !seen.insert(&b.source)
            {
                return Err(format!(
                    "Game.json · input · {name} · geçersiz veya yinelenen girdi · {}",
                    b.source
                ));
            }
        }
    }
    Ok(())
}
pub fn read(game: &serde_json::Value) -> Result<Bindings, String> {
    let Some(map) = game.get("input") else {
        return Ok(Bindings::new());
    };
    let bindings =
        serde_json::from_value(map.clone()).map_err(|e| format!("Game.json · input · {e}"))?;
    validate(&bindings)?;
    Ok(bindings)
}

fn id(name: &str) -> u64 {
    let mut h = DefaultHasher::new();
    name.hash(&mut h);
    h.finish()
}
#[derive(Default, Copy, Clone, Debug, PartialEq)]
struct Value {
    key: u64,
    amount: f32,
    edges: u8,
}
/// Copyable, stack-only snapshot. No mutable handles escape into a game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    n: usize,
    values: [Value; MAX_ACTIONS],
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            n: 0,
            values: [Value::default(); MAX_ACTIONS],
        }
    }
}
impl Snapshot {
    fn get(&self, name: &str) -> Value {
        let key = id(name);
        self.values[..self.n]
            .iter()
            .find(|a| a.key == key)
            .copied()
            .unwrap_or_default()
    }
    pub fn value(&self, name: &str) -> f32 {
        self.get(name).amount
    }
    pub fn pressed(&self, name: &str) -> bool {
        self.get(name).edges & 1 != 0
    }
    pub fn released(&self, name: &str) -> bool {
        self.get(name).edges & 2 != 0
    }
    pub fn held(&self, name: &str) -> bool {
        self.value(name) != 0.
    }
}

struct Action {
    name: String,
    key: u64,
    bindings: Vec<(usize, f32, f32)>,
    value: f32,
    edges: Cell<u8>,
}
impl Action {
    fn update(&mut self, sources: &[f32]) {
        // A second device cannot double steering or release a held action.
        let (mut pos, mut neg) = (0f32, 0f32);
        for &(index, scale, dead) in &self.bindings {
            let raw = sources[index];
            let v = raw.signum() * (raw.abs() - dead).max(0.) / (1. - dead) * scale;
            pos = pos.max(v);
            neg = neg.min(v);
        }
        let v = pos + neg;
        let edge = match (self.value == 0., v == 0.) {
            (true, false) => 1,
            (false, true) => 2,
            _ => 0,
        };
        self.edges.set(self.edges.get() | edge);
        self.value = v;
    }
}
#[derive(Default)]
pub struct Map {
    pub(crate) bindings: Bindings,
    // The player forwards this to a new JS VM once, even on a change to an empty map.
    changed: Cell<bool>,
    values: Vec<f32>,
    actions: Vec<Action>,
    pad: bool,
}
impl Map {
    pub fn new(bindings: Bindings) -> Result<Self, String> {
        validate(&bindings)?;
        let mut map = Self {
            values: vec![0.; PAD.len() + KEYS.len()],
            ..Default::default()
        };
        for (name, list) in &bindings {
            let mut bindings = Vec::new();
            for b in list {
                let index = PAD
                    .iter()
                    .chain(KEYS.iter())
                    .position(|&s| s == b.source)
                    .unwrap();
                map.pad |= index < PAD.len();
                bindings.push((index, b.scale, b.dead_zone));
            }
            map.actions.push(Action {
                name: name.clone(),
                key: id(name),
                bindings,
                value: 0.,
                edges: Cell::new(0),
            });
        }
        map.bindings = bindings;
        map.changed.set(true);
        Ok(map)
    }

    #[cfg(any(target_os = "macos", target_arch = "wasm32", test))]
    pub(crate) fn binding_update(&self) -> Option<String> {
        self.changed
            .take()
            .then(|| serde_json::to_string(&self.bindings).expect("validated input bindings"))
    }

    fn update(&mut self) {
        for a in &mut self.actions {
            a.update(&self.values);
        }
    }
    pub fn key(&mut self, code: &str, down: bool) -> bool {
        if self.actions.is_empty() {
            return false;
        }
        let Some(index) = KEYS.iter().position(|&s| s == code).map(|n| n + PAD.len()) else {
            return false;
        };
        let used = self
            .actions
            .iter()
            .any(|a| a.bindings.iter().any(|b| b.0 == index));
        if used && self.values[index] != f32::from(down) {
            self.values[index] = f32::from(down);
            self.update();
        }
        used
    }
    pub fn gamepad(&mut self, pad: &[f32]) {
        if !self.pad {
            return;
        }
        let mut changed = false;
        for (i, x) in self.values[..PAD.len()].iter_mut().enumerate() {
            let value = pad
                .get(i)
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.)
                .clamp(if i >= 17 { -1. } else { 0. }, 1.);
            if *x != value {
                *x = value;
                changed = true;
            }
        }
        if changed {
            self.update();
        }
    }
    pub fn clear(&mut self) {
        self.values.fill(0.);
        for a in &mut self.actions {
            a.value = 0.;
            a.edges.set(0);
        }
    }
    pub fn take(&self) -> Snapshot {
        let mut result = Snapshot {
            n: self.actions.len(),
            ..Default::default()
        };
        for (entry, a) in result.values.iter_mut().zip(&self.actions) {
            *entry = Value {
                key: a.key,
                amount: a.value,
                edges: a.edges.take(),
            };
        }
        result
    }
    #[cfg(any(target_os = "macos", target_arch = "wasm32", test))]
    pub(crate) fn packet(&self) -> Option<String> {
        if self.actions.is_empty() {
            return None;
        }
        use std::fmt::Write;
        let mut out = String::with_capacity(64);
        out.push('{');
        let mut separator = "";
        for a in &self.actions {
            let edges = a.edges.take();
            if edges == 0 && a.value == 0. {
                continue;
            }
            // Names are validated ASCII document IDs.
            write!(out, "{separator}\"{}\":[{},{}]", a.name, a.value, edges).unwrap();
            separator = ",";
        }
        out.push('}');
        Some(out)
    }
}

impl crate::Engine {
    pub fn set_bindings(&mut self, map: Bindings) -> Result<(), String> {
        self.actions = Map::new(map)?;
        Ok(())
    }
    pub fn action_key(&mut self, source: &str, down: bool) -> bool {
        self.actions.key(source, down)
    }
    pub fn action_gamepad(&mut self, pad: &[f32]) {
        self.actions.gamepad(pad)
    }
    pub fn clear_actions(&mut self) {
        self.actions.clear();
    }
    pub fn input_actions(&self) -> Snapshot {
        self.actions.take()
    }
    #[cfg(target_os = "macos")]
    pub fn controller_input(&mut self, focused: bool) {
        if !self.actions.pad {
            return;
        }
        if !focused {
            self.actions.clear();
            return;
        }
        self.actions.gamepad(&controller::sample());
    }
    #[cfg(target_os = "macos")]
    pub fn action_code(&mut self, code: winit::keyboard::KeyCode, down: bool) -> bool {
        if self.actions.actions.is_empty() {
            return false;
        }
        let code = if code == winit::keyboard::KeyCode::NumpadEnter {
            "Enter".into()
        } else {
            format!("{code:?}")
        };
        self.actions.key(&code, down)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn map() -> Map {
        Map::new(read(&serde_json::json!({"input":{
            "turn":[{"source":"KeyD"},{"source":"KeyA","scale":-1},{"source":"PadLeftX","deadZone":0.2}],
            "throttle":[{"source":"KeyW"},{"source":"PadRightTrigger"}],
            "reset":[{"source":"KeyR"},{"source":"PadY"}]}})).unwrap()).unwrap()
    }
    #[test]
    fn bindings_only_cross_the_script_boundary_when_replaced() {
        let mut m = map();
        let json = m.binding_update().unwrap();
        assert_eq!(serde_json::from_str::<Bindings>(&json).unwrap(), m.bindings);
        assert!(m.binding_update().is_none());
        m.key("KeyD", true);
        m.clear();
        assert!(m.binding_update().is_none());
        let empty = Map::new(Bindings::new()).unwrap();
        assert_eq!(empty.binding_update().as_deref(), Some("{}"));
    }
    #[test]
    fn digital_combo_short_tap_and_release() {
        let mut m = map();
        assert!(!m.key("KeyK", true));
        m.key("KeyW", true);
        m.key("KeyD", true);
        let a = m.take();
        assert!(a.pressed("throttle") && a.held("turn"));
        assert_eq!([a.value("turn"), a.value("throttle")], [1., 1.]);
        m.key("KeyA", true);
        assert!(m.take().released("turn"));
        m.key("KeyD", false);
        m.key("KeyR", true);
        m.key("KeyR", false);
        let b = m.take();
        assert_eq!(b.value("turn"), -1.);
        assert!(b.released("reset") && b.pressed("reset") && !b.held("reset"));
        assert!(!b.pressed("throttle") && b.held("throttle"));
        m.clear();
        assert_eq!(m.packet().as_deref(), Some("{}"));
    }
    #[test]
    fn pad_disconnect_deadzones_and_coalescing() {
        let mut m = map();
        let mut pad = [0.; 21];
        pad[17] = -0.19;
        m.gamepad(&pad);
        assert!(!m.take().held("turn"));
        pad[17] = -0.6;
        pad[7] = 0.7;
        m.gamepad(&pad);
        let a = m.take();
        assert!((a.value("turn") + 0.5).abs() < 1e-5 && a.pressed("throttle"));
        m.key("KeyW", true);
        m.gamepad(&[]);
        let b = m.take();
        assert!(b.held("throttle") && !b.released("throttle") && b.released("turn"));
        m.key("KeyW", false);
        assert_eq!(m.packet().as_deref(), Some("{\"throttle\":[0,2]}"));
        assert!(read(&serde_json::json!({"input":{"bad":[{"source":"Foo"}]}})).is_err());
    }
}
