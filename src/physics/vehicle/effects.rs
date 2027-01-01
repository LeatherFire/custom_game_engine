//! Read the completed 120 Hz simulation. No feedback into the solver,
//! file access or sample scheduling on the physics thread.
use super::{Entity, Physics, Rig, STEP};
use crate::vehicle::VoiceKind;

pub(super) struct Signals {
    pub braking: bool,
    pub load: f64,
    scrub: f64,
    pub(super) hit: Option<(f64, f32)>,
    pub(super) cooldown: f64,
}

impl Default for Signals {
    fn default() -> Self {
        // No sound when the initial suspension droop resolves at spawn.
        Self {
            braking: false,
            load: 0.,
            scrub: 0.,
            hit: None,
            cooldown: 0.08,
        }
    }
}

fn unit(v: f64) -> f64 {
    v.clamp(0., 1.)
}

impl Rig {
    pub(super) fn update_signals(&mut self) {
        let Some(audio) = &self.spec.audio else {
            return;
        };
        if audio.volume == 0. || (audio.skid.is_none() && audio.impact.is_none()) {
            return;
        }
        let nominal = self.spec.mass * 9.81 / self.state.wheels.len() as f64;
        let fx = &mut self.fx;
        fx.cooldown -= STEP;
        let (mut slip, mut shock, mut grounded) = (0_f64, 0_f64, false);
        for (i, (w, state)) in self.spec.wheels.iter().zip(&self.state.wheels).enumerate() {
            if !state.contact || state.load <= 0. {
                continue;
            }
            grounded = true;
            if audio.skid.is_some() {
                let speed = self
                    .state
                    .speed
                    .abs()
                    .max((state.angular_speed * state.rolling_radius(w)).abs());
                let severity = (state.slip / w.slip_peak)
                    .hypot(state.slip_angle / w.corner_peak_deg.to_radians());
                let gain = unit((severity - 0.65) / 1.7)
                    * unit((speed - 0.8) / 8.)
                    * unit(state.load / nominal).sqrt()
                    * unit(state.grip).sqrt();
                slip = slip.max(gain);
            }
            let prev = self.previous[i];
            // Reject unloading, steady cornering and ordinary weight transfer.
            if state.compression > prev.compression || !prev.contact {
                shock = shock.max((state.load - prev.load) / nominal);
            }
        }
        fx.scrub += if slip > fx.scrub { 0.28 } else { 0.075 } * (slip - fx.scrub);
        if !grounded || fx.scrub < 0.001 {
            fx.scrub = 0.;
        }
        if shock > 1.45 && fx.cooldown <= 0. && audio.impact.is_some() {
            let intensity = unit((shock - 1.45) / 5.).sqrt();
            let volume = audio.volume * (0.18 + 0.77 * intensity as f32);
            if fx.hit.is_none_or(|(_, v)| volume > v) {
                fx.hit = Some((1.13 - 0.31 * intensity, volume));
            }
            fx.cooldown = 0.13;
        }
    }

    fn layer(&self, kind: VoiceKind) -> Option<(f64, f32)> {
        if self.disabled() && matches!(kind, VoiceKind::Idle | VoiceKind::Throttle) {
            return None;
        }
        let a = self.spec.audio.as_ref()?;
        let e = &self.spec.engine;
        let rpm = self.state.rpm;
        let ratio = rpm / e.idle_rpm;
        // Equal power transition around the lower third of the rev range.
        // A single authored loop remains useful on its own.
        let mix = if a.idle.is_none() {
            1.
        } else if a.throttle.is_none() {
            0.
        } else {
            unit((ratio - 1.12) / 1.35 + 0.23 * self.fx.load)
        };
        let (pitch, gain) = match kind {
            VoiceKind::Idle => (ratio.clamp(0.7, 2.7), 0.64 * (1. - mix).sqrt()),
            VoiceKind::Throttle => (
                (rpm / a.throttle_rpm.unwrap_or(e.max_rpm * 0.52)).clamp(0.28, 2.6),
                (0.27 + 0.61 * self.fx.load) * mix.sqrt(),
            ),
            VoiceKind::Skid => (
                0.80 + 0.24 * self.fx.scrub + 0.11 * unit(self.state.speed.abs() / 35.),
                0.73 * self.fx.scrub,
            ),
            // Keep the file resident, but don't create a voice until contact.
            VoiceKind::Impact => return None,
        };
        let (rate, level) = if matches!(kind, VoiceKind::Idle | VoiceKind::Throttle) {
            self.engine_sound()
        } else {
            (1., 1.)
        };
        Some((pitch * rate, (a.volume * (gain * level) as f32).min(1.)))
    }
}

impl Physics {
    pub(crate) fn vehicle_sound(&self, id: u32, kind: VoiceKind) -> Option<(f64, f32)> {
        self.vehicles.get(&id)?.layer(kind)
    }

    // A rendered frame may contain multiple substeps. Drain each hit once.
    pub(crate) fn take_impacts(&mut self) -> impl Iterator<Item = (Entity, &str, f64, f32)> + '_ {
        self.vehicles.values_mut().filter_map(|rig| {
            let (rate, gain) = rig.fx.hit.take()?;
            Some((
                rig.root,
                rig.spec.audio.as_ref()?.impact.as_deref()?,
                rate,
                gain,
            ))
        })
    }

    // Repaint only transitions, including a shift or reset while parked.
    pub(crate) fn lamps_changed(&mut self) -> bool {
        let mut changed = false;
        for rig in self.vehicles.values_mut() {
            let Some(lamps) = &rig.spec.lamps else {
                continue;
            };
            let current = (
                lamps.brake.is_some() && rig.fx.braking,
                lamps.reverse.is_some() && rig.state.gear < 0,
            );
            changed |= current != rig.displayed_lamps;
            rig.displayed_lamps = current;
        }
        changed
    }

    pub(crate) fn lamp_factor(&self, id: u32, name: &str) -> Option<f32> {
        let rig = self.vehicles.get(&id)?;
        rig.spec
            .lamps
            .as_ref()?
            .factor(name, rig.fx.braking, rig.state.gear < 0)
    }
}
