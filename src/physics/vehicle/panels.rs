//! Bodywork follows the displayed chassis, including its interpolation
//! and floating origin. A partial stroke reaches the specified angle,
//! not an eased fraction of that angle.
use super::*;
use crate::vehicle::VehiclePanel;

pub(crate) struct PanelParts {
    pub panel: Entity,
    pub upper: Option<Entity>,
}
impl PanelParts {
    pub(super) fn entities(&self) -> impl Iterator<Item = Entity> {
        std::iter::once(self.panel).chain(self.upper)
    }
}
#[derive(Default)]
struct Motion {
    from: f64,
    to: f64,
    elapsed: f64,
    previous: f64,
    opening: f64,
    play: f64,
    previous_play: f64,
    velocity: f64,
}

pub(super) struct Panel {
    parts: PanelParts,
    motion: Motion,
    pivot: DVec3,
    axis: DVec3,
}
impl Panel {
    pub(super) fn new(parts: PanelParts, spec: &VehiclePanel) -> Self {
        Self {
            parts,
            motion: Motion::default(),
            pivot: spec.pivot.into(),
            axis: DVec3::from_array(spec.axis).normalize(),
        }
    }
    pub(super) fn entities(&self) -> impl Iterator<Item = Entity> {
        self.parts.entities()
    }
    pub(super) fn close(&mut self) {
        self.motion = Motion::default();
    }
    pub(super) fn step(&mut self, spec: &VehiclePanel) {
        let m = &mut self.motion;
        m.previous = m.opening;
        if m.opening != m.to {
            m.elapsed += STEP;
            let t = m.elapsed / (spec.seconds * (m.to - m.from).abs());
            m.opening = if t >= 1. {
                m.to
            } else {
                m.from + (m.to - m.from) * t * t * (3. - 2. * t)
            };
        }
    }
    pub(super) fn swing(&mut self, load: f64, loss: f64) {
        let m = &mut self.motion;
        m.previous_play = m.play;
        let limit = 0.05 + 0.29 * loss;
        let torque = 0.22 * load + (0.5 + loss) - (37. - 17. * loss) * m.play - 3.7 * m.velocity;
        m.velocity += torque * STEP;
        m.play += m.velocity * STEP;
        if !(0.0..=limit).contains(&m.play) {
            m.play = m.play.clamp(0., limit);
            m.velocity *= -0.32;
        }
    }
    pub(super) fn local_rotation(&self, spec: &VehiclePanel) -> DQuat {
        DQuat::from_axis_angle(
            self.axis,
            (self.motion.opening + self.motion.play).min(1.) * spec.angle_deg.to_radians(),
        )
    }
    pub(super) fn draw(
        &self,
        spec: &VehiclePanel,
        objects: &mut World,
        pos: DVec3,
        q: DQuat,
        origin: DVec3,
        alpha: f64,
    ) -> bool {
        let m = &self.motion;
        let play = m.previous_play + (m.play - m.previous_play) * alpha;
        let travel = (m.previous + (m.opening - m.previous) * alpha + play).min(1.);
        let hinge = q * DQuat::from_axis_angle(self.axis, travel * spec.angle_deg.to_radians());
        let pivot = pos + q * self.pivot;
        let matrix = Mat4::from_rotation_translation(hinge.as_quat(), (pivot - origin).as_vec3());
        let mut changed = false;
        for entity in self.entities() {
            let mut obj = objects.get::<&mut Object>(entity).unwrap();
            changed |= obj.place_rig(pivot, matrix);
        }
        changed
    }
}

impl Physics {
    pub(crate) fn panel(&mut self, id: u32, key: &str, opening: f64) -> Result<(), String> {
        let rig = self
            .vehicles
            .get_mut(&id)
            .ok_or("Araç artık sahnede değil")?;
        if !(0.0..=1.).contains(&opening) {
            return Err("Panel açıklığı 0 ile 1 arasında olmalı".into());
        }
        let i = rig
            .spec
            .panels
            .iter()
            .position(|p| p.id == key && p.angle_deg != 0.)
            .ok_or_else(|| format!("Hareketli panel bulunamadı · {key}"))?;
        if rig.crash.panel(i) {
            return Ok(());
        }
        let m = &mut rig.panels[i].motion;
        // Holding a target every frame must not restart the stroke.
        if m.to != opening {
            m.to = opening;
            m.from = m.opening;
            m.elapsed = 0.;
        }
        Ok(())
    }
}
