//! N03. Resolve names and order outgoing edges once. Only an instance's
//! current state, parameters and the interval crossed by its clock can fire.
use super::Rig;
use serde::{Deserialize, Deserializer, de};
use std::{cmp::Reverse, collections::BTreeMap, fmt};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationMachine {
    pub initial: String,
    #[serde(deserialize_with = "unique_states")]
    pub states: BTreeMap<String, String>,
    #[serde(deserialize_with = "transitions")]
    pub transitions: Vec<AnimationTransition>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AnimationTransition {
    pub from: String,
    pub to: String,
    #[serde(deserialize_with = "object")]
    pub when: AnimationCondition,
    #[serde(default = "default_fade")]
    pub fade: f32,
    #[serde(default)]
    pub priority: u16,
    #[serde(default, deserialize_with = "present")]
    pub exit_time: Option<f32>,
}

fn default_fade() -> f32 {
    0.35
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationCondition {
    #[serde(default, deserialize_with = "present")]
    pub speed: Option<SpeedCondition>,
    #[serde(default, deserialize_with = "present")]
    pub interacting: Option<bool>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpeedCondition {
    Gt(f32),
    Gte(f32),
    Lt(f32),
    Lte(f32),
}

/// A partial parameter update. A missing value retains its previous value.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationInputs {
    #[serde(default, deserialize_with = "present")]
    pub speed: Option<f32>,
    #[serde(default, deserialize_with = "present")]
    pub interacting: Option<bool>,
}

// Missing fields are optional. Explicit null is never a numeric or boolean delta.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

// A derived Serde struct also accepts positional arrays. Nested wire objects
// must have named fields, including an explicitly supplied empty `when`.
fn object<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
    struct Object<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> de::Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an animation object")
        }
        fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(de::value::MapAccessDeserializer::new(map))
        }
    }
    d.deserialize_map(Object(std::marker::PhantomData))
}

fn transitions<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<AnimationTransition>, D::Error> {
    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Named(#[serde(deserialize_with = "object")] AnimationTransition);
    Ok(Vec::<Named>::deserialize(d)?
        .into_iter()
        .map(|t| t.0)
        .collect())
}

fn unique_states<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, String>, D::Error> {
    struct States;
    impl<'de> de::Visitor<'de> for States {
        type Value = BTreeMap<String, String>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a map of state names to clips")
        }

        fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut states = BTreeMap::new();
            while let Some((name, clip)) = map.next_entry()? {
                if states.insert(name, clip).is_some() {
                    return Err(de::Error::custom("Duplicate animation state"));
                }
            }
            Ok(states)
        }
    }
    d.deserialize_map(States)
}

fn nonnegative(x: f32) -> bool {
    x.is_finite() && x >= 0.
}

impl AnimationCondition {
    fn matches(self, speed: f32, interacting: bool) -> bool {
        use SpeedCondition::*;
        self.interacting.is_none_or(|value| value == interacting)
            && self.speed.is_none_or(|test| match test {
                Gt(v) => speed > v,
                Gte(v) => speed >= v,
                Lt(v) => speed < v,
                Lte(v) => speed <= v,
            })
    }
}

struct State {
    clip: String,
    outgoing: Vec<Edge>,
}

struct Edge {
    to: usize,
    when: AnimationCondition,
    fade: f32,
    exit_time: Option<f32>,
}

// An edge is eligible on the crossing, not for every frame after it.
// Keep the end unwrapped so a dropped frame can cross one or more loop ends.
#[derive(Default)]
struct Window {
    start: f64,
    end: f64,
    entered: bool,
}

impl Window {
    fn crossed(&self, exit: f32) -> bool {
        if self.entered && exit == 0. {
            return true;
        }
        // Compare at the precision of the public threshold and pose sample.
        let next = if exit <= self.start as f32 {
            1. + f64::from(exit)
        } else {
            f64::from(exit)
        };
        next as f32 <= self.end as f32
    }
}

pub(super) struct Request {
    pub name: String,
    pub fade: f64,
    pub resume_time: Option<f64>,
}

enum Binding {
    Pending,
    Ready,
    // Keep accepting input from an existing animator handle when interactive
    // playback recovers from an invalid GLB with a manual clip.
    Disabled,
}

pub(super) struct Machine {
    states: Vec<State>,
    active: usize,
    speed: f32,
    interacting: bool,
    window: Option<Window>,
    manual: Option<f64>,
    resuming: bool,
    binding: Binding,
    entered: bool,
}

impl Machine {
    pub fn new(def: AnimationMachine) -> Result<Self, String> {
        if !(1..=64).contains(&def.states.len()) || def.transitions.len() > 256 {
            return Err("Expected 1..64 animation states and at most 256 transitions".into());
        }
        let mut indices = BTreeMap::new();
        let mut states = Vec::with_capacity(def.states.len());
        for (name, clip) in def.states {
            if [&name, &clip]
                .iter()
                .any(|s| s.trim().is_empty() || s.len() > 128)
            {
                return Err("Expected nonempty state and clip names up to 128 UTF-8 bytes".into());
            }
            indices.insert(name, states.len());
            states.push(State {
                clip,
                outgoing: vec![],
            });
        }
        let index = |name: &str| {
            indices
                .get(name)
                .copied()
                .ok_or_else(|| format!("Unknown animation state '{name}'"))
        };
        let active = index(&def.initial)?;
        let mut transitions = def.transitions;
        // Stable sort preserves declaration order at equal priority.
        transitions.sort_by_key(|t| Reverse(t.priority));
        for t in transitions {
            let from = index(&t.from)?;
            let to = index(&t.to)?;
            if from == to {
                return Err("Animation transition must change state".into());
            }
            if !nonnegative(t.fade)
                || t.exit_time.is_some_and(|x| !(0.0..=1.0).contains(&x))
                || (t.exit_time.is_none() && t.when.speed.is_none() && t.when.interacting.is_none())
            {
                return Err("Invalid animation fade, exitTime or empty condition".into());
            }
            use SpeedCondition::*;
            if let Some(Gt(x) | Gte(x) | Lt(x) | Lte(x)) = t.when.speed
                && !nonnegative(x)
            {
                return Err("Invalid animation speed threshold".into());
            }
            states[from].outgoing.push(Edge {
                to,
                when: t.when,
                fade: t.fade,
                exit_time: t.exit_time,
            });
        }
        Ok(Self {
            states,
            active,
            speed: 0.,
            interacting: false,
            window: Some(Window {
                entered: true,
                ..Window::default()
            }),
            manual: None,
            resuming: false,
            binding: Binding::Pending,
            entered: false,
        })
    }

    pub fn clip(&self) -> &str {
        &self.states[self.active].clip
    }

    pub fn check_clips<'a>(&mut self, rigs: impl Iterator<Item = &'a Rig>) -> Result<(), String> {
        if matches!(self.binding, Binding::Pending) {
            for rig in rigs {
                for state in &self.states {
                    if rig.duration(&state.clip).is_none() {
                        return Err(format!("Unknown glTF clip '{}'", state.clip));
                    }
                }
            }
            self.binding = Binding::Ready;
        }
        Ok(())
    }

    pub fn disable(&mut self) {
        self.binding = Binding::Disabled;
    }

    pub fn set(&mut self, input: AnimationInputs) -> Result<(), String> {
        if input.speed.is_none() && input.interacting.is_none() {
            return Err("Empty animation input".into());
        }
        if let Some(speed) = input.speed {
            if !nonnegative(speed) {
                return Err("Invalid animation speed".into());
            }
            self.speed = speed;
        }
        if let Some(interacting) = input.interacting {
            self.interacting = interacting;
        }
        Ok(())
    }

    pub fn takeover(&mut self, seconds: f64) {
        self.manual.get_or_insert(seconds);
        self.resuming = false;
    }

    pub fn resume(&mut self) {
        self.resuming = self.manual.is_some();
    }

    pub fn advance(&mut self, seconds: f64, duration: f64, dt: f64) {
        if self.manual.is_some() {
            return;
        }
        let window = self.window.get_or_insert_with(|| {
            let start = if duration > 0. {
                seconds / duration
            } else {
                0.
            };
            Window {
                start,
                end: start,
                entered: std::mem::take(&mut self.entered),
            }
        });
        if duration > 0. {
            window.end += dt / duration;
        }
    }

    pub fn decide(&mut self) -> Option<Request> {
        if !matches!(self.binding, Binding::Ready) || (self.manual.is_some() && !self.resuming) {
            return None;
        }
        let resume_time = self.manual.take();
        self.resuming = false;
        let window = self.window.take();
        if window.is_none() && resume_time.is_none() {
            return None;
        }
        let edge = self.states[self.active].outgoing.iter().find(|e| {
            e.when.matches(self.speed, self.interacting)
                && e.exit_time
                    .is_none_or(|t| window.as_ref().is_some_and(|w| w.crossed(t)))
        });
        let (fade, resume_time) = if let Some(edge) = edge {
            self.active = edge.to;
            self.entered = true;
            (edge.fade, None)
        } else {
            (default_fade(), Some(resume_time?))
        };
        Some(Request {
            name: self.clip().to_owned(),
            fade: fade.into(),
            resume_time,
        })
    }
}
