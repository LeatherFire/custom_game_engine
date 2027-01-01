//! R03 · Only document data is simulated here. No script or game code is run.
mod cadence;
mod dashboard;
mod inspector;
mod look;
mod measure;
mod panels;
pub(super) mod stage;
mod studio;
use super::*;
use crate::editor::theme::*;
use egui::{ComboBox, DragValue, RichText as Text, Stroke, Ui, pos2, vec2};
use luma_engine::{
    editor_scene::BodyMark,
    game::{CameraLook, CameraSettings, Commands, Drive, Telemetry, VehicleId, VehicleSpec},
    vehicle::{
        Contact, Differential, ImpactZone, LinkMount, MAX_BODY_MARKS, MAX_LINKS, MAX_WHEELS,
        Steering, Wheel, WheelLink,
    },
};

#[derive(Default)]
pub(super) struct Preview {
    pub(in crate::editor::level) studio: Option<studio::Studio>,
    pub(super) panels: std::collections::BTreeMap<u32, panels::PanelControls>,
    driver: Option<VehicleId>,
    clock: cadence::Cadence,
    before_drive: Vec<String>,
    mapped: Option<luma_engine::actions::Bindings>,
    parking: Vec<VehicleId>,
    state: Option<Telemetry>,
    pub(super) body_marks: [Option<BodyMark>; MAX_BODY_MARKS],
    mark_focus: Option<BodyMark>,
    has_loads: bool,
    pub(super) hide_loads: bool,
    loads_hidden: bool,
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
impl Preview {
    fn wheel_azimuth(w: &Wheel) -> f64 {
        if w.drop > w.radius * 0.4 {
            0.118
        } else {
            1.104
        }
    }

    pub(super) fn live_step(&mut self, dt: f32) -> f32 {
        self.clock.step(dt)
    }

    // The suspension shot looks along the axle assembly from ahead of
    // the car. A manual side view keeps the eye level with the wheel's
    // longitudinal position, useful when parked against a barrier.
    pub(super) fn wheel_side_view(&mut self, w: &Wheel) {
        self.center_view();
        self.orbit = std::f64::consts::FRAC_PI_2 - Self::wheel_azimuth(w);
        self.last_view = None;
    }

    // Capture a local pivot only on an explicit click. An extending scratch
    // must not pull the camera away from a user dragging to inspect it.
    pub(super) fn inspect_mark(&mut self, mark: BodyMark) {
        // Keep the inspection filter while comparing multiple marks.
        let hide = self.mark_focus.is_some() && self.hide_loads;
        self.camera = 4;
        self.center_view();
        self.hide_loads = hide;
        self.mark_focus = Some(mark);
        self.last_view = None;
    }

    fn mark_view(&self, mark: BodyMark, spec: &VehicleSpec) -> ([f64; 3], [f64; 3]) {
        use std::f64::consts::FRAC_PI_2;
        let (yaw, pitch) = match mark.zone {
            ImpactZone::Left => (FRAC_PI_2, 0.18),
            ImpactZone::Right => (-FRAC_PI_2, 0.18),
            // Look down the end panel from the shoulder, staying
            // on the car's side of a barrier after a head-on stop.
            ImpactZone::Front => (FRAC_PI_2 + 0.23, 0.84),
            ImpactZone::Rear => (FRAC_PI_2 - 0.23, 0.84),
            ImpactZone::Top => (2.35, 0.93),
            ImpactZone::Bottom => (
                if mark.position[0] < 0. {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                },
                -0.02,
            ),
        };
        let mut aim = glam::DVec3::from_array(mark.position.map(f64::from));
        let margin = spec.size[2] * 0.29;
        aim.z = aim.z.clamp(-margin, margin);
        let angle = yaw + self.orbit;
        let tilt = (pitch + (self.height - 1.86) / 3.).clamp(-0.09, 1.48);
        let range =
            (spec.size[2] * 0.72).max(f64::from(mark.scratch_m) * 1.12) * self.distance / 6.85;
        let offset = glam::DVec3::new(
            -angle.sin() * tilt.cos(),
            tilt.sin(),
            angle.cos() * tilt.cos(),
        );
        ((aim + offset * range).to_array(), aim.to_array())
    }

    // Look offsets are relative to a specific rig. Never carry a wheel-camera
    // zoom, or a downwards glance at the pedals, across a cut or reset.
    fn center_view(&mut self) {
        self.mark_focus = None;
        self.hide_loads = false;
        self.orbit = 0.;
        self.height = 1.86;
        self.distance = 6.85;
    }
}

impl Level {
    pub(in crate::editor) fn live_vehicle(&self) -> bool {
        self.simulation && self.ride.active()
    }
    /// Reset only the selected shot, preserving the vehicle, running speed,
    /// selected wheel and any open body panels.
    pub(super) fn recenter_ride(&mut self) -> bool {
        if let Some(studio) = &mut self.ride.studio {
            studio.recenter();
        } else if self.live_vehicle() {
            self.ride.center_view();
            self.ride.last_view = None;
        } else {
            return false;
        }
        true
    }
    pub(super) fn set_running(&mut self, engine: &mut Engine, start: bool) -> Result<(), String> {
        self.finish();
        self.area.cancel();
        if std::mem::take(&mut self.studio_requested) && start {
            return self.open_studio(engine);
        }
        let view = engine.editor_viewpoint();
        let mut next = self.current.clone();
        if !start && !self.in_studio() {
            next.set_selection(self.ride.before_drive.clone());
        }
        self.restore_studio_selection(&mut next);
        let bindings = self.source.bindings()?;
        self.apply(engine, next, false, false)?;
        self.start_preview(engine, start)?;
        self.ride.mapped = bindings.clone();
        engine.set_bindings(bindings.unwrap_or_default())?;
        if start {
            // The editor mask survives in the tab. The game gets the entire world.
            engine.editor_isolate(None);
            engine.editor_pick_locks(None);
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
            self.ride.before_drive = self.current.selection_snapshot();
            let doc = &self.current.doc;
            self.ride.has_loads = doc
                .nodes
                .iter()
                .any(|n| n.body.as_ref().is_some_and(|b| b.dynamic));
            let index = self
                .selection()
                .filter(|&i| doc.nodes[i].vehicle.is_some())
                .or_else(|| doc.nodes.iter().position(|n| n.vehicle.is_some()));
            if let Some(i) = index {
                self.ride.driver = engine.editor_vehicle(i as u32 + 1);
                self.current.select_only(Some(doc.nodes[i].id.clone()));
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
        r.body_marks = [None; MAX_BODY_MARKS];
        let Some(id) = r.driver else { return };
        if r.measure.enabled {
            r.measure.sample = engine.editor_wheel_measure(id, r.wheel, r.measure.index);
        }
        let world = engine.world();
        let Some(t) = world.vehicle(id) else {
            r.state = None;
            return;
        };
        if t.damage.is_some() {
            r.body_marks = engine.editor_body_marks(id);
        }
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
        let motion = look::Motion::from_pixels(camera);
        if self.in_studio() {
            return self.studio_view(engine, extra, motion, dt);
        }
        let Some(mut id) = self.ride.driver else {
            return Ok(());
        };
        let selected = self.selection();
        let r = &mut self.ride;
        let mut c = Commands::default();
        let actions = engine.input_actions();
        r.reset |= actions.pressed("reset");
        r.next |= actions.pressed("change");
        if actions.pressed("camera") {
            r.camera = (r.camera + 1) % 6;
            r.center_view();
        }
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
            self.current.select_only(Some(nodes[i].id.clone()));
            r.center_view();
            r.wheel = 0;
            r.gear = 1;
            r.clutch = 0.;
            r.state = None;
            r.body_marks = [None; MAX_BODY_MARKS];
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
            r.body_marks = [None; MAX_BODY_MARKS];
            r.center_view();
            engine.apply_commands(&mut c)?;
            engine.reset_frame_history();
        }
        let bit = |n: u8| f64::from((extra[0] as u8 >> n) & 1);
        let spec = self.current.doc.nodes[id.get() as usize - 1]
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
            r.center_view();
        }
        let manual = !spec.transmission.automatic;
        let axis = |name: &str, fallback: f64| {
            if r.mapped.is_some() {
                f64::from(actions.value(name))
            } else {
                fallback
            }
        };
        let throttle = axis("throttle", bit(0) - bit(2));
        let brake =
            axis("brake", f64::from(camera[3] < 0.)).max(if manual { -throttle } else { 0. });
        if manual {
            let shift = i8::from(actions.pressed("up")) - i8::from(actions.pressed("down"));
            r.gear = (r.gear + shift).clamp(-1, spec.transmission.ratios.len() as i8);
        }
        c.drive_vehicle(
            id,
            Drive {
                throttle: if brake > 0. { 0. } else { throttle },
                steer: axis("steer", bit(3) - bit(1)),
                brake,
                handbrake: axis("handbrake", f64::from(camera[3] > 0.)),
                gear: manual.then_some(r.gear),
                clutch: if manual { r.clutch } else { 0. },
            },
        );
        r.orbit += motion.yaw;
        r.height = (r.height + 3. * motion.pitch).clamp(1., 6.);
        r.distance = (r.distance * motion.zoom.exp()).clamp(4.15, 14.);
        // Only hide independent dynamic props on explicit request. Play
        // starts with a full world, the edit tab keeps its own mask.
        let hide = r.mark_focus.is_some() && r.camera == 4 && r.hide_loads;
        if hide != r.loads_hidden {
            if hide {
                let visible = self
                    .current
                    .doc
                    .nodes
                    .iter()
                    .map(|n| !n.body.as_ref().is_some_and(|b| b.dynamic))
                    .collect::<Vec<_>>();
                engine.editor_isolate(Some(&visible));
            } else {
                engine.editor_isolate(None);
            }
            r.loads_hidden = hide;
        }
        let shot = (r.camera, if r.camera == 3 { r.wheel } else { 0 });
        if r.last_view.replace(shot) != Some(shot) {
            engine.reset_frame_history();
        }
        if let Some(t) = engine.world().vehicle(id) {
            let lens = self
                .current
                .doc
                .nodes
                .iter()
                .find_map(|n| n.camera.as_ref());
            let (d, h, l, fov) = match r.camera {
                1 => (
                    -spec.size[2] * 0.24,
                    spec.size[1] * 0.78,
                    22.,
                    (65. * r.distance / 6.85).clamp(41., 83.) as f32,
                ),
                2 => (
                    10.3 * r.distance / 6.85,
                    13.7 + 3. * (r.height - 1.86),
                    2.35,
                    48.,
                ),
                3 => (r.distance, r.height, 0., 38.),
                4 if r.mark_focus.is_some() => (0., 0., 0., 37.),
                4 => (r.distance * spec.size[2] / 3.83, r.height - 0.64, 0., 23.5),
                5 => (0., 0., 0., (65. * r.distance / 6.85).clamp(41., 83.) as f32),
                _ => (
                    r.distance,
                    r.height,
                    2.35,
                    42. + (t.speed.abs() as f32 * 0.237).min(10.),
                ),
            };
            let (eye, aim) = if r.camera == 4
                && let Some(mark) = r.mark_focus
            {
                r.mark_view(mark, spec)
            } else if r.camera == 3 {
                let w = &spec.wheels[r.wheel.min(spec.wheels.len() - 1)];
                let side = if w.center[0] < 0. { -1. } else { 1. };
                let end = if w.center[2] < 0. { -1. } else { 1. };
                // A rigid seat on the sprung body keeps the wheel travel visible.
                let hub = glam::DVec3::from_array(w.center);
                let open = w.drop > w.radius * 0.4;
                let azimuth = r.orbit + Preview::wheel_azimuth(w);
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
                    [
                        l * r.orbit.sin(),
                        h - l * (0.06 + (r.height - 1.86) * 0.25),
                        d - l * r.orbit.cos(),
                    ],
                )
            } else {
                let angle = r.orbit + if r.camera == 4 { 2.46 } else { 0. };
                let (dx, dz) = (angle.sin(), -angle.cos());
                (
                    [-d * dx, h, -d * dz],
                    [l * dx, if r.camera == 4 { 0.05 } else { 0.42 }, l * dz],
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
            }
            .with_style(lens.and_then(|c| c.style));
            if matches!(r.camera, 1 | 3 | 5) {
                c.vehicle_camera(id, eye, aim, fov, settings);
            } else {
                c.vehicle_camera_horizon(id, eye, aim, fov, settings);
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
