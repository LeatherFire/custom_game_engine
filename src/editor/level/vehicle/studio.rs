//! Inspector for the selected assembly. Only the transient set is simulated.
//! Preserve the unsaved editing version, history and original project camera.
use super::panels::PanelControls;
use super::stage::BodyView;
use super::*;
use glam::DVec3;

#[derive(Default)]
pub(in crate::editor::level) struct Studio {
    index: usize,
    restore: Vec<String>,
    pub(in crate::editor::level) mode: BodyView,
    shown: BodyView,
    pub(in crate::editor::level) paper: bool,
    lit: bool,
    pub(in crate::editor::level) panels: PanelControls,
    pub(in crate::editor::level) angle: usize,
    last: Option<(usize, usize)>,
    orbit: f64,
    pitch: f64,
    zoom: f64,
    spin: bool,
    pub(in crate::editor::level) brake: bool,
    pub(in crate::editor::level) reverse: bool,
    bias: f32,
    pub(in crate::editor::level) steer: f64,
}
impl Level {
    pub(in crate::editor) fn in_studio(&self) -> bool {
        self.ride.studio.is_some()
    }
    pub(in crate::editor) fn has_vehicle(&self) -> bool {
        self.current.doc.nodes.iter().any(|n| n.vehicle.is_some())
    }
    pub(super) fn open_studio(&mut self, engine: &mut Engine) -> Result<(), String> {
        let i = self
            .selection()
            .filter(|&i| self.current.doc.nodes[i].vehicle.is_some())
            .or_else(|| {
                self.current
                    .doc
                    .nodes
                    .iter()
                    .position(|n| n.vehicle.is_some())
            })
            .ok_or("Araç bulunamadı")?;
        let bindings = self.source.bindings()?;
        let view = engine.editor_viewpoint();
        let restore = self.current.selection_snapshot();
        self.enter_stage(engine, i, BodyView::Complete, false)?;
        self.view = Some(view);
        self.simulation = true;
        self.ride = Preview {
            mapped: bindings.clone(),
            driver: engine.editor_vehicle(1),
            studio: Some(Studio {
                index: i,
                restore,
                ..Default::default()
            }),
            ..Default::default()
        };
        engine.set_bindings(bindings.unwrap_or_default())?;
        self.studio_view(engine, [0.; 4], Default::default(), 0.)
    }
    fn enter_stage(
        &mut self,
        engine: &mut Engine,
        index: usize,
        mode: BodyView,
        paper: bool,
    ) -> Result<(), String> {
        let n = &self.current.doc.nodes[index];
        let set = mode.setup(n.vehicle.as_ref().ok_or("Araç bulunamadı")?, paper);
        self.source.check(&set, false)?;
        engine.editor_document(&self.source.root, "vehicle-studio", &set, false, false)?;
        let subject = engine.editor_vehicle(1).ok_or("Araç bulunamadı")?;
        engine.editor_settle_vehicle(subject)?;
        self.current.select_only(Some(n.id.clone()));
        self.revision = luma_engine::editor_scene::revision(&serde_json::to_vec(&set).unwrap());
        self.message = None;
        Ok(())
    }
    pub(super) fn restore_studio_selection(&self, next: &mut Version) {
        if let Some(studio) = &self.ride.studio {
            next.set_selection(studio.restore.clone());
        }
    }
    pub(super) fn studio_view(
        &mut self,
        engine: &mut Engine,
        input: [f32; 4],
        drag: super::look::Motion,
        dt: f32,
    ) -> Result<(), String> {
        let actions = engine.input_actions();
        self.ride.next |= actions.pressed("change");
        let current = self.ride.studio.as_ref().unwrap().index;
        let nodes = &self.current.doc.nodes;
        let candidate = if std::mem::take(&mut self.ride.next) {
            (1..nodes.len())
                .map(|k| (current + k) % nodes.len())
                .find(|&i| nodes[i].vehicle.is_some())
        } else {
            self.selection().filter(|&i| nodes[i].vehicle.is_some())
        };
        let i = candidate.unwrap_or(current);
        let studio = self.ride.studio.as_ref().unwrap();
        let mode = if i == current {
            studio.mode
        } else {
            BodyView::Complete
        };
        let paper = studio.paper;
        if i != current || studio.shown != mode || paper != studio.lit {
            self.enter_stage(engine, i, mode, paper)?;
            let r = &mut self.ride;
            r.driver = engine.editor_vehicle(1);
            r.state = None;
            r.wheel = 0;
            let s = r.studio.as_mut().unwrap();
            if i != current {
                s.panels.openings.clear();
                if s.angle > 5 {
                    s.angle = 0;
                }
            }
            s.index = i;
            s.mode = mode;
            s.shown = mode;
            s.lit = paper;
            s.panels.rebuilt();
            s.last = None;
        }
        let r = &mut self.ride;
        let s = r.studio.as_mut().unwrap();
        let spec = self.current.doc.nodes[s.index].vehicle.as_ref().unwrap();
        r.wheel = r.wheel.min(spec.wheels.len() - 1);
        let shot = (s.angle, if matches!(s.angle, 4 | 5) { r.wheel } else { 0 });
        if s.last.replace(shot) != Some(shot) {
            s.orbit = 0.;
            s.pitch = 0.;
            s.zoom = 0.;
            engine.reset_frame_history();
        }
        if drag.yaw != 0. || drag.pitch != 0. {
            s.spin = false;
        }
        // Studio uses a positive-Z offset, opposite to the chase camera's aim.
        s.orbit += -drag.yaw
            + if s.spin {
                0.33 * f64::from(dt.clamp(0., 0.1))
            } else {
                0.
            };
        s.pitch = (s.pitch + drag.pitch).clamp(-1.45, 1.45);
        s.zoom = (s.zoom + drag.zoom).clamp(-1.0, 0.87);
        let (eye, target, fov, ev) = s.camera(spec, r.wheel);
        // Docking another panel may turn a landscape viewport into a square.
        let fit = (1.69 / engine.editor_aspect()).max(1.);
        let fov = (2. * ((fov.to_radians() * 0.5).tan() * fit).atan())
            .to_degrees()
            .min(88.);
        let mut commands = Commands::default();
        commands.claim_movement();
        let keys = input[0] as u8;
        let control = if r.mapped.is_some() {
            f64::from(actions.value("steer"))
        } else {
            f64::from((keys >> 3) & 1) - f64::from((keys >> 1) & 1)
        };
        let steer = if control != 0. { control } else { s.steer };
        let id = r.driver.ok_or("Araç bulunamadı")?;
        s.panels.send(&mut commands, spec, id, s.shown);
        commands.drive_vehicle(
            id,
            Drive {
                handbrake: 1.,
                brake: f64::from(s.brake).max(f64::from(actions.value("brake"))),
                gear: Some(if s.reverse { -1 } else { 1 }),
                steer,
                ..Default::default()
            },
        );
        // Mount the view exactly as in Play. This keeps the reflection probe
        // outside the vehicle's own meshes, even for close-up inspection.
        let height = stage::dimensions(spec).1;
        let local = |[x, y, z]: [f64; 3]| [x, y - height, z];
        commands.vehicle_camera_horizon(
            id,
            local(eye),
            local(target),
            fov,
            CameraSettings {
                manual: true,
                look: CameraLook::Natural,
                exposure_ev: ev + s.bias,
                ..Default::default()
            }
            .with_style(
                self.current
                    .doc
                    .nodes
                    .iter()
                    .find_map(|n| n.camera.as_ref()?.style),
            ),
        );
        engine.apply_commands(&mut commands)
    }
}

impl Studio {
    fn camera(&self, spec: &VehicleSpec, wheel: usize) -> ([f64; 3], [f64; 3], f32, f32) {
        let (scale, clearance) = stage::dimensions(spec);
        let center = clearance + spec.size[1] * 0.54;
        let aim = (center * 0.55).max(scale * 0.51);
        let target = DVec3::new(0., aim, -0.12 * scale);
        let w = &spec.wheels[wheel];
        let hub = DVec3::from_array(w.center) + DVec3::Y * clearance;
        let side = if hub.x < 0. { -1. } else { 1. };
        let end = if hub.z < 0. { -1. } else { 1. };
        let (target, offset, fov) = match self.angle {
            1 => (
                target + DVec3::Z * 0.21 * scale,
                DVec3::new(4.94, 0.74, 7.67) * scale,
                21.,
            ),
            2 => (target, DVec3::new(-10.8, 0.26, 0.) * scale, 16.6),
            3 => (
                target - DVec3::Z * 0.15 * scale,
                DVec3::new(-3.3, 5.1, -4.) * scale,
                if self.mode == BodyView::Frame {
                    29.8
                } else {
                    37.4
                },
            ),
            4 => (
                hub + DVec3::Y * w.radius * 0.24,
                DVec3::new(side * 5.3, 0.42, end * 1.8) * w.radius,
                29.5,
            ),
            5 if w.links.len() < 2 => (
                hub + DVec3::new(0., 0.035, -end * 0.115) * w.radius,
                DVec3::new(side * 3.86, 0.31, end * 0.34) * w.radius,
                19.,
            ),
            5 => (
                hub + DVec3::new(-side * 0.95, 0.36, 0.) * w.radius,
                DVec3::new(side * 0.39, -0.17, end * 4.15) * w.radius,
                35.,
            ),
            // Interior and inspection cameras use the same chassis frame
            // as the authored pivot positions. No vehicle-specific lookup.
            6 => (
                DVec3::new(0., clearance + 0.286 * scale, -0.707 * scale),
                DVec3::new(0., 0.229, 0.886) * scale,
                72.2,
            ),
            7 => (
                DVec3::new(0., clearance + 0.21 * scale, -1.594 * scale),
                DVec3::new(0., 1.82, -1.821) * scale,
                27.1,
            ),
            8 => (
                DVec3::new(0., clearance + 0.17 * scale, 1.77 * scale),
                DVec3::new(1.41, 0.91, 2.11) * scale,
                31.,
            ),
            9 => (
                DVec3::new(0., clearance, 0.),
                DVec3::new(-0.51, 8.2, 0.) * scale,
                20.95,
            ),
            _ => (target, DVec3::new(-5.23, 1.48, -6.6) * scale, 21.9),
        };
        let d = offset.length();
        let azimuth = offset.x.atan2(offset.z) + self.orbit;
        let polar = ((offset.y / d).asin() + self.pitch).clamp(-1.52, 1.52);
        let mut eye = target
            + DVec3::new(
                azimuth.sin() * polar.cos(),
                polar.sin(),
                azimuth.cos() * polar.cos(),
            ) * d;
        eye.y = eye.y.max(0.055 * scale);
        let exposure = if self.paper {
            0.62
        } else if clearance > 0.72 {
            0.24
        } else {
            0.11
        };
        // Change focal length instead of running the camera into bodywork.
        (
            eye.to_array(),
            target.to_array(),
            (fov * (self.zoom as f32).exp()
                * if self.angle < 4 {
                    1. + 0.85
                        * (polar.abs() as f32 - if self.angle == 3 { 0.82 } else { 0.24 }).max(0.)
                } else {
                    1.
                })
            .clamp(8., 82.),
            exposure,
        )
    }
}

impl Preview {
    pub(super) fn studio_panel(&mut self, ui: &mut Ui, l: Lang, doc: &Document) {
        let s = self.studio.as_mut().unwrap();
        let n = &doc.nodes[s.index];
        let spec = n.vehicle.as_ref().unwrap();
        ui.horizontal_wrapped(|ui| {
            ui.label(
                Text::new(l.t("STÜDYO", "STUDIO"))
                    .color(BLUE)
                    .font(bold(12.)),
            );
            ui.label(Text::new(if n.name.is_empty() { &n.id } else { &n.name }).font(bold(14.)));
        });
        ui.horizontal_wrapped(|ui| {
            self.next |= ui
                .add_enabled(
                    doc.nodes
                        .iter()
                        .filter(|n| n.vehicle.is_some())
                        .nth(1)
                        .is_some(),
                    egui::Button::new(l.t("Araç", "Switch car")),
                )
                .clicked();
            ui.toggle_value(&mut s.spin, l.t("Otomatik tur", "Orbit"));
            ui.toggle_value(&mut s.paper, l.t("Açık fon", "Light set"));
            if ui.button(l.t("Sıfırla", "Reset")).clicked() {
                s.last = None;
                s.steer = 0.;
                s.bias = 0.;
                s.spin = false;
                s.paper = false;
                s.brake = false;
                s.reverse = false;
                s.panels.openings.clear();
                s.mode = BodyView::Complete;
                if s.angle > 5 {
                    s.angle = 0;
                }
                self.measure = Default::default();
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            for (i, name) in [
                l.t("Ön", "Front"),
                l.t("Arka", "Rear"),
                l.t("Yan", "Side"),
                l.t("Üst", "Top"),
                l.t("Jant", "Rim"),
                if spec.wheels[self.wheel.min(spec.wheels.len() - 1)]
                    .links
                    .len()
                    >= 2
                {
                    l.t("Süspansiyon", "Suspension")
                } else if spec.wheels[self.wheel.min(spec.wheels.len() - 1)]
                    .upright
                    .is_some()
                {
                    l.t("Poyra", "Hub")
                } else {
                    l.t("Yakın", "Detail")
                },
            ]
            .iter()
            .enumerate()
            {
                if ui.selectable_value(&mut s.angle, i, *name).clicked() {
                    s.spin = false;
                }
            }
        });
        // Fixed breakaway panels alone do not imply an authored cutaway or cabin.
        if spec.panels.iter().any(|p| p.cutaway || p.angle_deg != 0.) {
            s.bodywork(ui, l, spec);
        }
        if let Some(lamps) = &spec.lamps
            && s.mode == BodyView::Complete
        {
            ui.horizontal_wrapped(|ui| {
                if lamps.brake.is_some() {
                    ui.toggle_value(&mut s.brake, l.t("Fren", "Brake"));
                }
                if lamps.reverse.is_some() {
                    ui.toggle_value(&mut s.reverse, l.t("Geri vites", "Reverse"));
                }
            });
        }
        let detail = matches!(s.angle, 4 | 5);
        ui.add(egui::Slider::new(&mut s.steer, -1.0..=1.0).text(l.t("Direksiyon", "Steering")));
        ui.add(
            egui::Slider::new(&mut s.bias, -2.0..=2.0).text(l.t("Pozlama · EV", "Exposure · EV")),
        );
        if detail {
            self.picker(ui, spec.wheels.len());
            self.measure.controls(ui, l, &spec.wheels[self.wheel]);
        } else {
            self.measure.enabled = false;
        }
        ui.add_space(6.);
        ui.label(
            Text::new(format!(
                "{}    {} · {}",
                l.t(
                    "Sürükle · döndür    Kaydır · yakınlaş",
                    "Drag to orbit    Scroll to zoom"
                ),
                dashboard::shortcut(self.mapped.as_ref(), "steer", "A/D"),
                l.t("direksiyon", "steer")
            ))
            .color(MUTED)
            .size(12.),
        );
        ui.label(
            Text::new(l.t(
                "Durdur ile sahneye dön. Stüdyo ışıkları kaydedilmez.",
                "Stop to return to the scene. Studio lights are temporary.",
            ))
            .size(12.),
        );
    }
}

impl Studio {
    pub(super) fn recenter(&mut self) {
        self.last = None;
        self.spin = false;
    }

    /// A transverse hinge with a removable upper panel can expose the
    /// selected compartment. The document, opposite panel and doors stay put.
    pub(in crate::editor::level) fn inspect(&mut self, angle: usize, spec: &VehicleSpec) {
        self.angle = angle;
        self.recenter();
        if self.mode == BodyView::Complete && matches!(angle, 7 | 8) {
            for p in &spec.panels {
                if p.cutaway
                    && p.angle_deg != 0.
                    && p.axis[0].abs() > 0.7
                    && p.pivot[2] * (if angle == 7 { -1. } else { 1. }) > 0.
                {
                    self.panels.openings.insert(p.id.clone(), 1.);
                }
            }
        }
    }

    fn bodywork(&mut self, ui: &mut Ui, l: Lang, spec: &VehicleSpec) {
        ui.horizontal_wrapped(|ui| {
            for (mode, label, shot) in [
                (BodyView::Complete, l.t("Tam gövde", "Body"), 0),
                (BodyView::Section, l.t("Kesit", "Section"), 9),
                (BodyView::Frame, l.t("Çıplak şasi", "Rolling chassis"), 3),
            ] {
                if ui.selectable_value(&mut self.mode, mode, label).clicked() {
                    self.angle = shot;
                    self.last = None;
                    self.spin = false;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, name) in [
                (6, l.t("Kabin", "Cabin")),
                (7, l.t("Motor", "Engine")),
                (8, l.t("Bagaj", "Trunk")),
                (9, l.t("Plan", "Plan")),
            ] {
                if i == 6 && self.mode == BodyView::Frame {
                    continue;
                }
                if ui.selectable_value(&mut self.angle, i, name).clicked() {
                    self.inspect(i, spec);
                }
            }
        });
        self.panels.draw(ui, l, spec, self.mode);
    }
}
