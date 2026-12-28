//! R03 · Only document data is simulated here. No script or game code is run.
mod dashboard;
mod inspector;
mod measure;
mod panels;
pub(super) mod stage;
mod studio;
use super::*;
use crate::editor::theme::*;
use egui::{ComboBox, DragValue, RichText as Text, Stroke, Ui, pos2, vec2};
use luma_engine::{
    game::{CameraLook, CameraSettings, Commands, Drive, Telemetry, VehicleId, VehicleSpec},
    vehicle::{
        Contact, Differential, LinkMount, MAX_LINKS, MAX_WHEELS, Steering, Wheel, WheelLink,
    },
};

#[derive(Default)]
pub(super) struct Preview {
    pub(in crate::editor::level) studio: Option<studio::Studio>,
    pub(super) panels: std::collections::BTreeMap<u32, panels::PanelControls>,
    driver: Option<VehicleId>,
    parking: Vec<VehicleId>,
    state: Option<Telemetry>,
    pub wheel: usize,
    pub(super) next: bool,
    pub(super) reset: bool,
    pub(super) contacts: bool,
    pub(super) measure: measure::Measure,
    gear: i8,
    clutch: f64,
    pub(super) camera: u8,
    last_view: Option<(u8, usize)>,
    orbit: f64,
    height: f64,
    distance: f64,
}
impl Level {
    pub(in crate::editor) fn live_vehicle(&self) -> bool {
        self.simulation && self.ride.active()
    }
    pub(super) fn set_running(&mut self, engine: &mut Engine, start: bool) -> Result<(), String> {
        self.finish();
        if std::mem::take(&mut self.studio_requested) && start {
            return self.open_studio(engine);
        }
        let view = engine.editor_viewpoint();
        let mut next = self.current.clone();
        self.restore_studio_selection(&mut next);
        self.apply(engine, next, false, false)?;
        self.start_preview(engine, start)?;
        if start {
            self.view = Some(view);
        } else if let Some(original) = self.view.take()
            && original.valid()
        {
            engine.editor_set_viewpoint(original, true)?;
        }
        self.simulation = start;
        Ok(())
    }
    fn start_preview(&mut self, engine: &mut Engine, start: bool) -> Result<(), String> {
        self.ride = Preview {
            gear: 1,
            height: 1.86,
            distance: 6.85,
            ..Default::default()
        };
        if start {
            let doc = &self.current.doc;
            let index = self
                .selection()
                .filter(|&i| doc.nodes[i].vehicle.is_some())
                .or_else(|| doc.nodes.iter().position(|n| n.vehicle.is_some()));
            if let Some(i) = index {
                self.ride.driver = engine.editor_vehicle(i as u32 + 1);
                self.current.selected = Some(doc.nodes[i].id.clone());
                let mut commands = Commands::default();
                commands.claim_movement();
                engine.apply_commands(&mut commands)?;
            }
        }
        Ok(())
    }
    pub(super) fn record_telemetry(&mut self, engine: &Engine) {
        let r = &mut self.ride;
        r.measure.sample = None;
        let Some(id) = r.driver else { return };
        if r.measure.enabled {
            r.measure.sample = engine.editor_wheel_measure(id, r.wheel, r.measure.index);
        }
        let world = engine.world();
        let Some(t) = world.vehicle(id) else {
            r.state = None;
            return;
        };
        if r.state.as_ref() != Some(t) {
            r.state.get_or_insert_with(Telemetry::default).clone_from(t);
        }
    }
    pub(super) fn drive(
        &mut self,
        engine: &mut Engine,
        extra: [f32; 4],
        camera: [f32; 4],
        dt: f32,
    ) -> Result<(), String> {
        if self.in_studio() {
            return self.studio_view(engine, extra, camera, dt);
        }
        let Some(mut id) = self.ride.driver else {
            return Ok(());
        };
        let selected = self.selection();
        let r = &mut self.ride;
        let mut c = Commands::default();
        let current = id.get() as usize - 1;
        let nodes = &self.current.doc.nodes;
        let pick = if std::mem::take(&mut r.next) {
            (1..=nodes.len())
                .map(|i| (i + current) % nodes.len())
                .find(|&i| nodes[i].vehicle.is_some())
        } else {
            selected.filter(|&i| nodes[i].vehicle.is_some())
        };
        if let Some(i) = pick
            && i != current
        {
            r.parking.push(id);
            c.drive_vehicle(
                id,
                Drive {
                    brake: 1.,
                    handbrake: 1.,
                    ..Default::default()
                },
            );
            id = engine
                .editor_vehicle(i as u32 + 1)
                .ok_or("Araç bulunamadı")?;
            r.driver = Some(id);
            self.current.selected = Some(nodes[i].id.clone());
            r.orbit = 0.;
            r.wheel = 0;
            r.gear = 1;
            r.clutch = 0.;
            r.state = None;
            engine.reset_frame_history();
        }
        r.parking.retain(|&other| {
            if other == id {
                return false;
            }
            if engine
                .world()
                .vehicle(other)
                .is_some_and(|t| t.speed.abs() >= 0.1)
            {
                return true;
            }
            c.drive_vehicle(
                other,
                Drive {
                    handbrake: 1.,
                    gear: Some(0),
                    ..Default::default()
                },
            );
            false
        });
        if std::mem::take(&mut r.reset) {
            c.reset_vehicle(id, None);
            r.panels.remove(&id.get());
            r.gear = 1;
            r.clutch = 0.;
            r.state = None;
            r.orbit = 0.;
            engine.apply_commands(&mut c)?;
            engine.reset_frame_history();
        }
        let bit = |n: u8| f64::from((extra[0] as u8 >> n) & 1);
        let spec = nodes[id.get() as usize - 1]
            .vehicle
            .as_ref()
            .ok_or("Araç bulunamadı")?;
        if let Some(body) = r.panels.get_mut(&id.get()) {
            body.send(&mut c, spec, id, stage::BodyView::Complete);
        }
        let steering = spec
            .instruments
            .as_ref()
            .and_then(|i| i.steering_wheel.as_ref());
        if r.camera == 5 && steering.is_none() {
            r.camera = 0;
        }
        let manual = !spec.transmission.automatic;
        let brake = camera[3] < 0. || (manual && bit(2) > 0.);
        c.drive_vehicle(
            id,
            Drive {
                throttle: if brake { 0. } else { bit(0) - bit(2) },
                steer: bit(3) - bit(1),
                brake: f64::from(brake),
                handbrake: f64::from(camera[3] > 0.),
                gear: manual.then_some(r.gear),
                clutch: if manual { r.clutch } else { 0. },
            },
        );
        r.orbit += f64::from(camera[0]);
        r.height = (r.height + 3. * f64::from(camera[1])).clamp(1., 6.);
        r.distance = (r.distance + f64::from(camera[2])).clamp(4.15, 14.);
        let shot = (r.camera, if r.camera == 3 { r.wheel } else { 0 });
        if r.last_view.replace(shot) != Some(shot) {
            engine.reset_frame_history();
        }
        if let Some(t) = engine.world().vehicle(id) {
            let lens = nodes.iter().find_map(|n| n.camera.as_ref());
            let (d, h, l, fov) = match r.camera {
                1 => (-spec.size[2] * 0.24, spec.size[1] * 0.78, 22., 65.),
                2 => (10.3, 13.7, 2.35, 48.),
                3 => (r.distance, r.height, 0., 38.),
                4 => (r.distance * spec.size[2] / 3.83, r.height - 0.64, 0., 23.5),
                5 => (0., 0., 0., (65. * r.distance / 6.85).clamp(41., 83.) as f32),
                _ => (
                    r.distance,
                    r.height,
                    2.35,
                    42. + (t.speed.abs() as f32 * 0.237).min(10.),
                ),
            };
            let (eye, aim) = if r.camera == 3 {
                let w = &spec.wheels[r.wheel.min(spec.wheels.len() - 1)];
                let side = if w.center[0] < 0. { -1. } else { 1. };
                let end = if w.center[2] < 0. { -1. } else { 1. };
                // A rigid seat on the sprung body keeps the wheel travel visible.
                let hub = glam::DVec3::from_array(w.center);
                let open = w.drop > w.radius * 0.4;
                let azimuth = r.orbit + if open { 0.118 } else { 1.104 };
                let range = d / 6.85 * w.radius * 4.51;
                let eye = hub
                    + glam::DVec3::new(
                        side * range * azimuth.sin(),
                        w.radius * (0.37 + (h - 1.86) * 0.85),
                        end * range * azimuth.cos(),
                    );
                let aim = hub
                    + glam::DVec3::new(
                        if open { -side * 0.76 * w.radius } else { 0. },
                        w.radius * 0.31,
                        0.,
                    );
                (eye.to_array(), aim.to_array())
            } else if let Some(wheel) = steering
                && r.camera == 5
            {
                stage::driver(wheel.pivot, r.orbit, r.height - 1.86)
            } else if r.camera == 1 {
                (
                    [0., h, d],
                    [l * r.orbit.sin(), h - l * 0.06, d - l * r.orbit.cos()],
                )
            } else {
                // World-level exterior shots lead the last telemetry sample.
                // Hood, wheel and driver shots above use only local coordinates.
                let lead = f64::from(dt).clamp(0., 0.1) - 1. / 120.;
                let [x, y, z] = std::array::from_fn(|i| t.position[i] + lead * t.velocity[i]);
                let angle = t.forward[0].atan2(-t.forward[2])
                    + r.orbit
                    + if r.camera == 4 { 2.46 } else { 0. };
                let (dx, dz) = (angle.sin(), -angle.cos());
                (
                    [x - d * dx, y + h, z - d * dz],
                    [
                        x + l * dx,
                        y + if r.camera == 4 { 0.05 } else { 0.42 },
                        z + l * dz,
                    ],
                )
            };
            let settings = CameraSettings {
                manual: true,
                look: if lens.is_some_and(|c| c.natural) {
                    CameraLook::Natural
                } else {
                    CameraLook::Standard
                },
                exposure_ev: lens.map_or(0., |c| c.exposure_ev),
                ..Default::default()
            };
            if matches!(r.camera, 1 | 3 | 5) {
                c.vehicle_camera(id, eye, aim, fov, settings);
            } else {
                c.camera_with(eye, aim, fov, settings);
            }
        }
        engine.apply_commands(&mut c)
    }
}

impl Preview {
    fn picker(&mut self, ui: &mut Ui, n: usize) {
        self.wheel = self.wheel.min(n - 1);
        ui.horizontal_wrapped(|ui| {
            for i in 0..n {
                ui.selectable_value(&mut self.wheel, i, format!("{:02}", i + 1));
            }
        });
    }
    #[cfg(test)]
    pub(super) fn telemetry(&self) -> Option<&Telemetry> {
        self.state.as_ref()
    }
    pub fn active(&self) -> bool {
        self.driver.is_some()
    }
}
