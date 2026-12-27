//! Clocks and fades belong to the scene, not a renderer or a GPU buffer.
//! A resize or a change of world origin can rebuild buffers mid-transition.
use super::{
    AnimationInputs, AnimationMachine, Local, Rig,
    machine::{Machine, Request},
};
use glam::Vec3;

#[derive(Clone)]
struct Clock {
    name: Option<String>,
    seconds: f64,
    speed: f64,
    repeat: bool,
    duration: f64,
}

impl Clock {
    fn position(&self, offset: f64) -> f64 {
        let t = self.seconds + offset * self.speed;
        if self.repeat && self.duration > 0. {
            t.rem_euclid(self.duration)
        } else {
            t.min(self.duration)
        }
    }

    fn frame(&self, offset: f64) -> Frame<'_> {
        Frame {
            clip: self.name.as_deref(),
            time: self.position(offset) as f32,
        }
    }
}

const PROBE: f64 = 1. / 120.;

pub(super) struct Motion {
    start: Local,
    translation: Vec3,
    rotation: Vec3,
    scale: Vec3,
}

impl Motion {
    fn new(start: Local, mid: Local, next: Local) -> Self {
        // A discontinuous loop or STEP can cross one half of the probe.
        // Reject that impulse rather than extrapolating a whole key jump.
        fn slope(a: Vec3, b: Vec3) -> Vec3 {
            let sum = a.length_squared() + b.length_squared();
            if sum <= 1e-20 {
                return Vec3::ZERO;
            }
            (a + b) * (2. * a.dot(b) / sum).clamp(0., 1.)
        }
        fn turn(a: glam::Quat, b: glam::Quat) -> Vec3 {
            let delta = b * a.conjugate();
            (if delta.w < 0. { -delta } else { delta }).to_scaled_axis()
        }
        Self {
            start,
            translation: slope(mid.t - start.t, next.t - mid.t),
            rotation: slope(turn(start.r, mid.r), turn(mid.r, next.r)),
            scale: slope(mid.s - start.s, next.s - mid.s),
        }
    }

    pub(super) fn follow(&self, drift: f32) -> Local {
        if drift == 0. {
            return self.start;
        }
        let turn = (self.rotation * drift).clamp_length_max(0.35);
        let scale = (self.scale * drift).clamp(-self.start.s.abs() * 0.4, self.start.s.abs() * 0.4);
        Local {
            t: self.start.t + self.translation * drift,
            r: (glam::Quat::from_scaled_axis(turn) * self.start.r).normalize(),
            s: self.start.s + scale,
        }
    }
}

enum Origin {
    Running(Clock),
    // Only on interruption. One bounded local pose and velocity per skeleton,
    // never a stack of previously interrupted blends.
    Interrupted {
        poses: Vec<Vec<Motion>>,
        audio: Vec<(Clock, f32)>,
    },
}

impl Origin {
    fn channel(&self, name: &str) -> Option<(&Clock, f32)> {
        match self {
            Self::Running(c) => (c.name.as_deref() == Some(name)).then_some((c, 1.)),
            Self::Interrupted { audio, .. } => audio
                .iter()
                .find(|(c, _)| c.name.as_deref() == Some(name))
                .map(|(c, w)| (c, *w)),
        }
    }
}

struct Fade {
    origin: Origin,
    elapsed: f64,
    duration: f64,
}

impl Fade {
    fn weight(&self, offset: f64) -> f32 {
        let u = ((self.elapsed + offset) / self.duration).min(1.);
        // Smoothstep retains both clips' endpoint velocities.
        (u * u * (3. - 2. * u)) as f32
    }

    // Flatten the old mix before switching direction. Store at most one
    // clock per distinct clip in the asset, independent of interruption count.
    fn snapshot_audio(&self, current: &Clock) -> Vec<(Clock, f32)> {
        let mut channels = match &self.origin {
            Origin::Running(c) => vec![(c.clone(), 1.)],
            Origin::Interrupted { audio, .. } => audio.clone(),
        };
        let weight = self.weight(0.);
        for (_, w) in &mut channels {
            *w *= 1. - weight;
        }
        if let Some((_, w)) = channels.iter_mut().find(|(c, _)| c.name == current.name) {
            *w += weight;
        } else {
            channels.push((current.clone(), weight));
        }
        channels.retain(|(c, w)| c.name.is_some() && *w > 0.);
        channels
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Frame<'a> {
    pub clip: Option<&'a str>,
    pub time: f32,
}

pub(super) enum FromPose<'a> {
    Running(Frame<'a>),
    Interrupted(&'a [Motion], f32),
}

#[derive(Default)]
pub(crate) struct Pose<'a> {
    pub(super) target: Frame<'a>,
    pub(super) mix: Option<(FromPose<'a>, f32)>,
}

#[derive(Default, PartialEq)]
pub(crate) struct Key(u64, f32, Option<f64>);

pub(crate) struct Playback {
    current: Clock,
    fade: Option<Fade>,
    // Commands can arrive before the GLB. Validate names against the loaded
    // document before disturbing a working clip. Last request this tick wins.
    pending: Option<(String, f64)>,
    machine: Option<Box<Machine>>,
    revision: u64,
    // Only the built-in walker owns this distance-driven layer. The
    // ordinary clip transport still owns breathing, in seconds.
    gait: Option<(f32, f32)>,
    pub invalid: bool,
    // Keep the first failure in this diagnostic attempt even if a later
    // frame can continue playing the previous clip.
    #[cfg(any(feature = "diagnostics", all(feature = "editor", target_os = "macos")))]
    pub(crate) diagnostic_error: Option<String>,
}

impl Playback {
    pub fn new(clip: Option<String>, start: f32, speed: f32, repeat: bool) -> Self {
        Self {
            current: Clock {
                name: clip,
                seconds: start.into(),
                speed: speed.into(),
                repeat,
                duration: 0.,
            },
            fade: None,
            pending: None,
            machine: None,
            revision: 1,
            gait: None,
            invalid: false,
            #[cfg(any(feature = "diagnostics", all(feature = "editor", target_os = "macos")))]
            diagnostic_error: None,
        }
    }

    pub fn machine(definition: AnimationMachine) -> Result<Self, String> {
        let machine = Box::new(Machine::new(definition)?);
        let mut playback = Self::new(Some(machine.clip().to_owned()), 0., 1., true);
        playback.machine = Some(machine);
        Ok(playback)
    }

    fn animator(&mut self) -> Result<&mut Machine, String> {
        self.machine
            .as_deref_mut()
            .ok_or_else(|| "Model has no animation machine".into())
    }

    pub fn set_inputs(&mut self, inputs: AnimationInputs) -> Result<(), String> {
        self.animator()?.set(inputs)
    }

    pub fn resume(&mut self) -> Result<(), String> {
        self.animator()?.resume();
        self.pending = None;
        Ok(())
    }

    pub fn request(&mut self, name: String, fade: f32) {
        if self.invalid {
            self.reset_to_rest();
        }
        self.pending = Some((name, fade.into()));
    }

    // The two foot contacts span 1.60 m in the authored one-second loop.
    // Sampling displacement instead of requested speed also freezes the
    // stance leg immediately when the capsule encounters a wall.
    pub(crate) fn walk(&mut self, meters: f64, speed: f64, grounded: bool, dt: f32) {
        let phase = (meters / 1.60).rem_euclid(1.) as f32;
        let u = if grounded {
            // An individual step up can briefly slow the capsule to
            // ~0.56 m/s. Slow the stride there without mixing in a squat.
            ((speed - 0.025) / 0.50).clamp(0., 1.) as f32
        } else {
            0.
        };
        let target = u * u * (3. - 2. * u);
        let last = self.gait.map_or(0., |g| g.1);
        let mut weight = last + (target - last) * (1. - (-24. * dt.clamp(0., 0.1)).exp());
        if (weight - target).abs() < 0.0001 {
            weight = target;
        }
        if self.gait != Some((phase, weight)) {
            self.gait = Some((phase, weight));
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn reset_to_rest(&mut self) {
        if let Some(machine) = &mut self.machine {
            machine.disable();
        }
        self.gait = None;
        self.current.name = None;
        self.current.seconds = 0.;
        self.current.duration = 0.;
        self.fade = None;
        self.invalid = false;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn has_request(&self) -> bool {
        self.pending.is_some()
    }

    #[cfg(any(test, feature = "audio-check"))]
    pub fn prepare<'a>(
        &mut self,
        rigs: impl Iterator<Item = &'a Rig> + Clone,
    ) -> Result<(), String> {
        self.prepare_frame(rigs, false)
    }

    pub fn prepare_frame<'a>(
        &mut self,
        rigs: impl Iterator<Item = &'a Rig> + Clone,
        paused: bool,
    ) -> Result<(), String> {
        let first = rigs.clone().next().ok_or("Missing animation rig")?;
        if let Some(machine) = &mut self.machine {
            machine.check_clips(rigs.clone())?;
        }
        let duration = |name: &str| {
            first
                .duration(name)
                .map(f64::from)
                .ok_or_else(|| format!("Unknown glTF clip '{name}'"))
        };
        if let Some(name) = &self.current.name {
            self.current.duration = duration(name)?;
        }
        if self.machine.is_some() && paused {
            return Ok(());
        }
        let (name, seconds, resume_time, target_duration) =
            if let Some((name, fade)) = self.pending.take() {
                // A misspelled manual request must leave automation in control.
                let target_duration = duration(&name)?;
                if let Some(machine) = &mut self.machine {
                    machine.takeover(self.current.seconds);
                }
                (name, fade, None, target_duration)
            } else if let Some(Request {
                name,
                fade,
                resume_time,
            }) = self.machine.as_deref_mut().and_then(Machine::decide)
            {
                let target_duration = duration(&name)?;
                (name, fade, resume_time, target_duration)
            } else {
                return Ok(());
            };
        if self.current.name.as_ref() == Some(&name) {
            return Ok(());
        }
        let mut target = Clock {
            duration: target_duration,
            name: Some(name),
            seconds: resume_time.unwrap_or_default(),
            speed: self.current.speed,
            repeat: self.current.repeat,
        };
        let origin = if seconds == 0. {
            None
        } else if let Some(fade) = &self.fade {
            // Even on resume, a still-audible source must keep its live
            // clock. The suspended time applies only after it has faded out.
            if let Some(name) = target.name.as_deref()
                && let Some((previous, _)) = fade.origin.channel(name)
            {
                target.seconds = previous.seconds;
            }
            let mut snapshots = Vec::new();
            for (i, rig) in rigs.enumerate() {
                let here = rig.locals(self.pose(i, 0.))?;
                let mid = rig.locals(self.pose(i, PROBE * 0.5))?;
                let ahead = rig.locals(self.pose(i, PROBE))?;
                snapshots.push(
                    here.zip(mid)
                        .zip(ahead)
                        .map(|((a, b), c)| Motion::new(a, b, c))
                        .collect(),
                );
            }
            Some(Origin::Interrupted {
                poses: snapshots,
                audio: fade.snapshot_audio(&self.current),
            })
        } else {
            Some(Origin::Running(self.current.clone()))
        };
        self.current = target;
        self.fade = origin.map(|origin| Fade {
            origin,
            elapsed: 0.,
            duration: seconds,
        });
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }

    pub fn key(&self) -> Key {
        Key(
            self.revision,
            self.current.frame(0.).time,
            self.fade.as_ref().map(|f| f.elapsed),
        )
    }

    /// Read the phase for the current pose. A sound bound to a clip follows
    /// the animation clock, including wrap, pause and the non-looping end.
    pub(crate) fn audio(&self, name: &str) -> Option<(f64, f64, f32)> {
        if self.invalid {
            return None;
        }
        let source = self.fade.as_ref().and_then(|f| f.origin.channel(name));
        let target_weight = self.fade.as_ref().map_or(1., |f| f.weight(0.));
        let source_weight = source.map_or(0., |(_, w)| w * (1. - target_weight));
        let (clock, weight) = if self.current.name.as_deref() == Some(name) {
            (&self.current, source_weight + target_weight)
        } else {
            (source?.0, source_weight)
        };
        if clock.duration == 0. {
            return None;
        }
        let time = clock.position(0.);
        let speed = if !clock.repeat && time >= clock.duration {
            0.
        } else {
            clock.speed
        };
        Some((time, speed, weight))
    }

    pub fn pose(&self, index: usize, offset: f64) -> Pose<'_> {
        let target = self.current.frame(offset);
        if let Some((time, weight)) = self.gait {
            let step = Frame {
                clip: Some("Walk"),
                time,
            };
            return if weight == 1. {
                Pose {
                    target: step,
                    mix: None,
                }
            } else {
                Pose {
                    target,
                    mix: (weight > 0.).then_some((FromPose::Running(step), 1. - weight)),
                }
            };
        }
        let mix = self.fade.as_ref().map(|f| {
            let t = f.elapsed + offset;
            let weight = f.weight(offset);
            let source = match &f.origin {
                Origin::Running(c) => FromPose::Running(c.frame(offset)),
                Origin::Interrupted { poses, .. } => {
                    let limit = (0.5 * f.duration).min(0.1);
                    let x = t.min(limit);
                    let drift = (x * (1. - 0.5 * x / limit) / PROBE) as f32;
                    FromPose::Interrupted(&poses[index], drift)
                }
            };
            (source, weight)
        });
        Pose { target, mix }
    }

    pub fn advance(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let dt = f64::from(dt);
        if let Some(machine) = &mut self.machine {
            machine.advance(
                self.current.seconds,
                self.current.duration,
                dt * self.current.speed,
            );
        }
        self.current.seconds = self.current.position(dt);
        if let Some(f) = &mut self.fade {
            f.elapsed += dt;
            if f.elapsed >= f.duration {
                self.fade = None;
            } else {
                match &mut f.origin {
                    Origin::Running(c) => c.seconds = c.position(dt),
                    Origin::Interrupted { audio, .. } => {
                        for (c, _) in audio {
                            c.seconds = c.position(dt);
                        }
                    }
                }
            }
        }
    }

    #[cfg(test)]
    pub fn requested(&self) -> Option<(&str, f64)> {
        self.pending
            .as_ref()
            .map(|(name, fade)| (name.as_str(), *fade))
    }

    #[cfg(test)]
    pub fn target(&self) -> Option<&str> {
        self.current.name.as_deref()
    }

    #[cfg(test)]
    pub fn sample_time(&mut self, duration: f32, dt: f32) -> f32 {
        self.current.duration = duration.into();
        let time = self.current.frame(0.).time;
        self.advance(dt);
        time
    }
}

#[test]
fn stance_uses_resolved_distance_and_returns_to_breathing_at_contact() {
    let mut player = Playback::new(Some("Idle".into()), 0., 1., true);
    for _ in 0..30 {
        player.walk(2., 1.65, true, 1. / 60.);
    }
    let stride = player.pose(0, 0.);
    assert_eq!(stride.target.clip, Some("Walk"));
    assert_eq!(stride.target.time, 0.25);
    player.walk(2.016, 0.56, true, 1. / 60.);
    assert!(player.pose(0, 0.).mix.is_none());
    player.walk(2.016, 0., true, 1. / 60.);
    let (FromPose::Running(step), weight) = player.pose(0, 0.).mix.unwrap() else {
        unreachable!()
    };
    assert!((step.time - 0.26).abs() < 1e-6);
    assert!(weight > 0. && weight < 1.);
    for _ in 0..30 {
        player.walk(2.016, 0., true, 1. / 60.);
    }
    let idle = player.pose(0, 0.);
    assert!(idle.mix.is_none());
    assert_eq!(idle.target.clip, Some("Idle"));
}
