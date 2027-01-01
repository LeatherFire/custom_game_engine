//! Local failures on the same 120 Hz clock as wheel forces. There is no
//! second rigid body simulation. Arrays keep the authored wheel/panel order.
use super::*;
use crate::vehicle::{DamageState, MAX_PANELS};

#[derive(Default)]
pub(super) struct Mechanics {
    pub(super) shocks: [f64; MAX_WHEELS],
    broken_mask: u32,
    phase: f64,
    previous_velocity: Option<DVec3>,
    pub(super) pulse: f64,
}

fn wound(loss: &mut f64, amount: f64, resistance: f64) {
    *loss = (*loss + amount / resistance).clamp(0., 1.);
}

impl Mechanics {
    pub(super) fn broken(&self, index: usize) -> bool {
        const { assert!(MAX_PANELS <= 32) };
        self.broken_mask & (1 << index) != 0
    }
    pub(super) fn offset(&self, i: usize, w: &Wheel) -> DVec3 {
        // A bent lower arm tucks the wheel into the arch. The same mount
        // drives the road query, rendered hub, telemetry and loose wheel.
        if self.shocks[i] == 0. {
            return DVec3::ZERO;
        }
        DVec3::new(
            -w.center[0].signum() * 0.10,
            0.09,
            -w.center[2].signum() * 0.13,
        ) * (w.radius.min(0.5) * self.shocks[i])
    }
    pub(super) fn strike(
        &mut self,
        s: &VehicleSpec,
        h: &damage::Hit,
        strength: f64,
        d: &mut DamageState,
    ) {
        let Some(t) = &mut d.systems else { return };
        let cfg = s.damage.as_ref().unwrap();
        let m = cfg.mechanics.as_ref().unwrap();
        let [width, height, length] = s.size;
        let p = h.point;
        let n = h.direction;
        let across = (p.x.abs() - 0.5 * h.span).max(0.) / width;
        let engine = DVec3::from_array(cfg.origin);
        let proximity = |z: f64, range: f64| (1. - (p.z - z).abs() / (length * range)).max(0.);
        let leading = proximity(-length * 0.5, 0.30);
        let trailing = proximity(length * 0.5, 0.29);
        let motor = proximity(engine.z, 0.39) * (1. - 0.65 * across);
        let low = (0.65 - p.y / height).clamp(0., 1.);
        let end = n.z.abs();
        // Radiator at the leading edge. Engine follows the authored smoke
        // origin, including rear-engine vehicles. Underbody hits reach the sump.
        wound(
            &mut t.cooling,
            strength * leading * (0.33 + 1.98 * end) * (1. - across),
            m.cooling,
        );
        wound(
            &mut t.engine,
            strength * motor * (0.74 + 0.74 * end),
            m.engine,
        );
        wound(
            &mut t.oil,
            strength * motor * low * (0.80 + 1.65 * (-n.y).max(0.)),
            m.oil,
        );
        wound(
            &mut t.transmission,
            strength * low * (0.58 * motor + proximity(engine.z * 0.44, 0.29)) * (1. - across),
            m.transmission,
        );
        wound(
            &mut t.exhaust,
            strength * trailing * (0.68 + 1.68 * low),
            m.exhaust,
        );
        if cfg.wheels {
            for (i, w) in s.wheels.iter().enumerate() {
                if d.detached_wheels.contains(&i) || !h.reaches_side(width, w.center[0]) {
                    continue;
                }
                let delta = (p - DVec3::from_array(w.center)).abs();
                let spread = h.span * 0.5;
                let x = (delta.x - spread * end).max(0.) / (width * 0.44);
                let z =
                    (delta.z - spread * n.x.abs()).max(0.) / (w.radius * 2.2 + length * 0.19 * end);
                let y = (delta.y - w.radius).max(0.) / (height * 0.51);
                let local = strength * (1. - x * x - z * z - y * y).max(0.);
                wound(&mut t.suspension[i], local * 1.82, m.suspension);
                wound(&mut t.brakes[i], local * 1.39, m.brakes);
                self.shocks[i] = t.suspension[i];
            }
        }
        for part in &cfg.panels {
            let Some(index) = s.panels.iter().position(|p| p.id == part.id) else {
                continue;
            };
            if d.detached_panels.contains(&part.id) {
                continue;
            }
            let center = DVec3::from_array(part.center);
            let half = DVec3::from_array(part.size) * 0.5;
            let distance = ((p - center).abs() - half).max(DVec3::ZERO).length();
            let local = strength * (1. - distance / (width * 0.24)).max(0.);
            if local == 0. {
                continue;
            }
            let panel = &s.panels[index];
            let arm = center - DVec3::from_array(panel.pivot);
            let lever = if panel.angle_deg != 0. {
                ((p - center).dot(arm) / arm.length_squared().max(0.01)).clamp(-1., 1.)
            } else {
                0.
            };
            wound(&mut t.latches[index], local * (4.4 + lever), m.hinges);
            wound(
                &mut t.hinges[index],
                local * (2.35 - 0.28 * lever),
                m.hinges,
            );
            if t.hinges[index] >= 1. && t.latches[index] >= 1. {
                self.broken_mask |= 1 << index;
            }
        }
    }
}

impl Mechanics {
    /// Integrate leakage and friction wear once per accepted physics step.
    /// Temperatures and time constants are gameplay tuning, not safety data.
    fn tick(&mut self, d: &mut DamageState, throttle: f64, rpm: f64, max_rpm: f64, speed: f64) {
        let Some(t) = d.systems.as_mut() else { return };
        if d.disabled {
            t.power = 0.;
            t.temperature_c = (t.temperature_c - 1.7 * STEP).max(88.);
            return;
        }
        let revs = (rpm / max_rpm).clamp(0., 1.);
        let load = 0.78 * throttle.abs() + 0.22 * revs;
        let heat = t.cooling * (0.32 + 5.75 * load) + t.oil * (0.18 + 1.55 * load);
        let airflow = 0.105 + 0.003 * speed.abs().min(48.);
        t.temperature_c = (t.temperature_c
            + STEP * (heat - airflow * (1. - t.cooling) * (t.temperature_c - 88.)))
            .clamp(88., 132.);
        let hot = ((t.temperature_c - 108.) / 24.).clamp(0., 1.);
        let wear = t.oil * t.oil * (0.0015 + 0.042 * load) + hot * hot * 0.048;
        t.engine = (t.engine + STEP * wear).min(1.);
        // A periodic miss follows the crank. It never depends on render fps.
        self.phase = (self.phase + STEP * rpm * (TAU / 120.)).rem_euclid(TAU);
        self.pulse = if t.engine > 0. || t.exhaust > 0. {
            self.phase.sin()
        } else {
            0.
        };
        let stumble = ((t.engine - 0.15) / 0.85).max(0.) * self.pulse.max(0.).powi(4);
        t.power = (1. - 0.74 * t.engine) * (1. - 0.66 * hot) * (1. - 0.36 * stumble);
        d.smoking = d.amount > 0. && (d.smoking || hot > 0. || t.engine > 0.78);
        if t.engine >= 1. || t.temperature_c >= 132. {
            d.disabled = true;
            t.power = 0.;
        }
    }
}

impl Rig {
    pub(super) fn service(&mut self, velocity: DVec3, q: DQuat) {
        let Some(report) = self.state.damage.as_mut().filter(|d| d.systems.is_some()) else {
            return;
        };
        let m = &mut self.crash.mechanics;
        let previous = m.previous_velocity.replace(velocity);
        if report.hits == 0 {
            return;
        }
        m.tick(
            report,
            self.drive.throttle,
            self.state.rpm,
            self.spec.engine.max_rpm,
            self.state.speed,
        );
        let status = report.systems.as_ref().unwrap();
        self.power.output = status.power;
        self.power.gearbox_loss = status.transmission;
        // Inertial forcing projected onto each hinge's own opening direction.
        let accel = q.inverse() * (velocity - previous.unwrap_or(velocity)) / STEP;
        for (i, panel) in self.panels.iter_mut().enumerate() {
            if status.latches[i] < 1. || self.crash.panel(i) {
                continue;
            }
            let spec = &self.spec.panels[i];
            if spec.angle_deg == 0. {
                continue;
            }
            if let Some(b) = self
                .spec
                .damage
                .as_ref()
                .unwrap()
                .panels
                .iter()
                .find(|b| b.id == spec.id)
            {
                let arm = DVec3::from_array(b.center) - DVec3::from_array(spec.pivot);
                let axis = DVec3::from_array(spec.axis).normalize();
                let tangent = axis.cross(arm).normalize_or_zero() * spec.angle_deg.signum();
                let load = (-accel.dot(tangent)).clamp(-45., 45.);
                panel.swing(load, status.hinges[i]);
            }
        }
    }

    pub(super) fn engine_sound(&self) -> (f64, f64) {
        let Some(t) = self.state.damage.as_ref().and_then(|d| d.systems.as_ref()) else {
            return (1., 1.);
        };
        let pulse = self.crash.mechanics.pulse;
        (
            1. - 0.08 * t.exhaust + 0.03 * t.exhaust * pulse,
            (1. + 0.18 * t.exhaust) * (1. - 0.30 * t.engine * pulse.max(0.)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicle::{Breakaway, VehicleDamage, VehiclePanel};
    fn configured() -> VehicleSpec {
        VehicleSpec {
            damage: Some(VehicleDamage {
                mechanics: Some(Default::default()),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    fn hit(point: DVec3, direction: DVec3) -> damage::Hit {
        damage::Hit {
            point,
            direction,
            span: 0.12,
            tangent: DVec3::ZERO,
            delta: 10.,
        }
    }
    #[test]
    fn mechanical_configuration_is_optional_bounded_and_persistent() {
        let old: VehicleDamage = serde_json::from_str("{}").unwrap();
        assert!(old.mechanics.is_none());
        assert!(
            serde_json::to_value(&old)
                .unwrap()
                .get("mechanics")
                .is_none()
        );
        let mut s = configured();
        s.damage
            .as_mut()
            .unwrap()
            .mechanics
            .as_mut()
            .unwrap()
            .brakes = 1.7;
        let saved = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<VehicleSpec>(&saved).unwrap(), s);
        for bad in [-1., 0., 0.099, 5.01, f64::NAN] {
            s.damage
                .as_mut()
                .unwrap()
                .mechanics
                .as_mut()
                .unwrap()
                .brakes = bad;
            assert!(s.validate().is_err());
        }
        assert!(serde_json::from_str::<VehicleDamage>(r#"{"mechanics":{"coolant":0.2}}"#).is_err());
    }
    #[test]
    fn side_hit_bends_one_corner_and_rear_strike_spares_front_engine() {
        let s = configured();
        let mut m = Mechanics::default();
        let mut d = DamageState::new(&s).unwrap();
        let w = &s.wheels[0];
        let p = DVec3::from_array(w.center);
        m.strike(&s, &hit(p, DVec3::X * p.x.signum()), 0.4, &mut d);
        let t = d.systems.as_ref().unwrap();
        assert!(t.brakes[0] > 0.45 && t.suspension[0] > 0.6);
        assert!(t.brakes[1..].iter().all(|b| *b == 0.));
        assert!(m.offset(0, w).x * p.x < 0.);
        let mut d = DamageState::new(&s).unwrap();
        m.strike(&s, &hit(DVec3::Z * s.size[2] * 0.5, DVec3::Z), 0.45, &mut d);
        let t = d.systems.as_ref().unwrap();
        assert_eq!((t.cooling, t.engine, t.oil), (0., 0., 0.));
        assert!(t.exhaust > 0.5);
    }
    #[test]
    fn latch_goes_before_hinge_and_shock_stays_local() {
        let mut s = configured();
        let p = DVec3::new(-0.9, 0.1, -0.4);
        s.panels
            .push(VehiclePanel::new("door", "assets/door.glb").hinge(
                [-0.9, 0.1, -0.95],
                [0., 1., 0.],
                -66.,
                0.5,
            ));
        s.damage.as_mut().unwrap().panels.push(Breakaway {
            id: "door".into(),
            center: p.into(),
            size: [0.15, 0.85, 1.1],
        });
        let mut d = DamageState::new(&s).unwrap();
        let mut m = Mechanics::default();
        m.strike(&s, &hit(p, DVec3::NEG_X), 0.25, &mut d);
        let t = d.systems.as_ref().unwrap();
        assert_eq!(t.latches[0], 1.);
        assert!(t.hinges[0] < 1. && !m.broken(0));
        m.strike(&s, &hit(p, DVec3::NEG_X), 0.25, &mut d);
        assert!(m.broken(0));
    }
    #[test]
    fn heat_and_oil_wear_follow_load_never_explode_on_a_timer() {
        let mut s = configured();
        s.damage
            .as_mut()
            .unwrap()
            .mechanics
            .as_mut()
            .unwrap()
            .cooling = 0.4;
        let mut m = Mechanics::default();
        let mut d = DamageState::new(&s).unwrap();
        let h = hit(DVec3::NEG_Z * s.size[2] * 0.5, DVec3::NEG_Z);
        m.strike(&s, &h, 0.3, &mut d);
        d.amount = 0.3;
        let mut idle = d.clone();
        let mut m2 = Mechanics::default();
        for _ in 0..1200 {
            m.tick(&mut d, 1., 5100., 6100., 20.);
            m2.tick(&mut idle, 0., 890., 6100., 0.);
        }
        assert!(d.disabled && d.smoking && !d.exploded);
        assert!(!idle.smoking && !idle.disabled);
        let mut oil = DamageState::new(&s).unwrap();
        let p = DVec3::from_array(s.damage.as_ref().unwrap().origin).with_y(-0.4);
        m.strike(&s, &hit(p, DVec3::NEG_Y), 0.4, &mut oil);
        let before = oil.systems.as_ref().unwrap().clone();
        assert!(before.oil > 0.8 && before.transmission > 0.);
        for _ in 0..600 {
            m.tick(&mut oil, 1., 5100., 6100., 20.)
        }
        assert!(oil.systems.unwrap().engine > before.engine + 0.1);
    }
}
