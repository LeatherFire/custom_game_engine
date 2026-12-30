//! Inspector for versioned project scenes. Physics is an explicit, undoable property.
use super::*;
use egui::{Align2, Button};

fn section(ui: &mut Ui, text: &str, hint: &str) {
    ui.add_space(2.);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 23.), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 4, FIELD);
    p.text(
        r.left_center() + vec2(7., 0.),
        Align2::LEFT_CENTER,
        text,
        bold(12.),
        TEXT,
    );
    if r.width() > 215. {
        p.text(
            r.right_center() - vec2(7., 0.),
            Align2::RIGHT_CENTER,
            hint,
            bold(11.),
            MUTED,
        );
    }
}

fn transform_row(
    ui: &mut Ui,
    l: Lang,
    label: &str,
    data: &mut [f64; 3],
    step: f64,
    reset: [f64; 3],
    scale: bool,
    linked: bool,
) {
    let old = *data;
    let wide = ui.available_width() >= 241.;
    if !wide {
        ui.label(Text::new(label).size(11.5).color(MUTED));
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        if wide {
            ui.add_sized(
                [56., 22.],
                egui::Label::new(Text::new(label).size(11.5).color(MUTED)).halign(egui::Align::Min),
            );
        }
        let width = ((ui.available_width() - 30.) / 3.).max(32.);
        let colors = [Color32::from_rgb(235, 115, 116), GREEN, BLUE];
        for (j, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
            let range = if scale { 0.00001..=1e6 } else { -1e9..=1e9 };
            let r = ui.add_sized(
                [width, 22.],
                DragValue::new(&mut data[j])
                    .speed(step)
                    .range(range)
                    .clamp_existing_to_range(false)
                    .max_decimals(5),
            );
            ui.painter()
                .rect_filled(r.rect.with_max_x(r.rect.min.x + 2.), 1, colors[j]);
            r.on_hover_text(format!("{label}   ·   {axis}   {:.5}", data[j]));
            if linked && data[j] != old[j] {
                *data = old.map(|v| v * (data[j] / old[j]));
            }
        }
        let can_reset = *data != reset;
        let (r, res) = ui.allocate_exact_size(vec2(20., 22.), egui::Sense::click());
        let p = ui.painter();
        if can_reset && res.hovered() {
            p.rect_filled(r, 4, HOVER);
        }
        let c = r.center();
        let tint = if can_reset { MUTED } else { LINE };
        let points = (0..=15)
            .map(|j| {
                let a = 0.65 + j as f32 * 0.32;
                c + vec2(a.sin(), -a.cos()) * 5.
            })
            .collect();
        p.add(egui::Shape::line(points, (1.25, tint)));
        p.add(egui::Shape::line(
            vec![c + vec2(-4., -7.), c + vec2(-4., -3.), c + vec2(0., -3.)],
            (1.25, tint),
        ));
        if res
            .on_hover_text(format!("{}   ·   {label}", l.t("Sıfırla", "Reset")))
            .clicked()
        {
            *data = reset;
        }
    });
}

fn transform(ui: &mut Ui, l: Lang, n: &mut Node, world: Option<glam::Vec3>) {
    let title = l.t("Dönüşüm", "Transform");
    let width = ui.available_width();
    section(ui, title, "");
    if width >= 241. {
        let r = ui.min_rect();
        let step = (width - 59. - 21.) / 3.;
        for (i, (axis, tint)) in [
            ("X", Color32::from_rgb(235, 115, 116)),
            ("Y", GREEN),
            ("Z", BLUE),
        ]
        .into_iter()
        .enumerate()
        {
            let center = r.left_bottom() + vec2(59. + step * (i as f32 + 0.5) - 1.5, -11.5);
            ui.painter()
                .text(center, Align2::CENTER_CENTER, axis, bold(11.), tint);
        }
    }
    let t = &mut n.transform;
    transform_row(
        ui,
        l,
        l.t("Konum · m", "Pos · m"),
        &mut t.position,
        0.01,
        [0.; 3],
        false,
        false,
    );
    let mut angles = t.rotation.map(f64::to_degrees);
    let old = angles;
    transform_row(
        ui,
        l,
        l.t("Dönüş · °", "Rotate · °"),
        &mut angles,
        0.25,
        [0.; 3],
        false,
        false,
    );
    for (i, d) in angles.into_iter().enumerate() {
        if d != old[i] {
            t.rotation[i] = d.to_radians();
        }
    }
    if n.vehicle.is_none() {
        let linked = n.mesh == Some(Mesh::Sphere) && n.body.is_some();
        let reset = if linked && n.parent.is_some() {
            t.scale.map(|v| v / world.map_or(1., |s| s.x) as f64)
        } else {
            [1.; 3]
        };
        transform_row(
            ui,
            l,
            l.t("Ölçek", "Scale"),
            &mut t.scale,
            0.01,
            reset,
            true,
            linked,
        );
    }
}

fn collision_mode(ui: &mut Ui, l: Lang, n: &mut Node, children: bool, world: Option<glam::Vec3>) {
    let Some(mesh) = n.mesh.as_ref() else { return };
    let model = matches!(mesh, Mesh::Model(_));
    let primitive = matches!(mesh, Mesh::Box | Mesh::Sphere);
    let nonuniform =
        *mesh == Mesh::Sphere && world.is_some_and(|s| s.min_element() != s.max_element());
    let dynamic =
        primitive && !children && n.camera.is_none() && n.light.is_none() && n.sun.is_none();
    let shape = match mesh {
        Mesh::Box => l.t("Kutu", "Box"),
        Mesh::Sphere => l.t("Küre", "Sphere"),
        Mesh::Ground => l.t("Zemin", "Ground"),
        Mesh::Model(_) => l.t("Sınır kutusu", "Box proxy"),
    };
    section(ui, l.t("Çarpışma", "Collision"), shape);
    let mode = n.body.map(|b| b.dynamic);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        let count = if primitive { 3. } else { 2. };
        let w = (ui.available_width() + 3.) / count - 3.;
        for (value, name, tint, tip) in [
            (
                None,
                l.t("Kapalı", "Off"),
                WARM,
                l.t(
                    "Yalnız görsel. Araç içinden geçer.",
                    "Visual only. Vehicles pass through.",
                ),
            ),
            (
                Some(false),
                l.t("Sabit", "Fixed"),
                GREEN,
                l.t(
                    "Araçları durdurur ve yerinde kalır.",
                    "Blocks vehicles and stays in place.",
                ),
            ),
            (
                Some(true),
                l.t("Dinamik", "Dynamic"),
                BLUE,
                l.t(
                    "Yer çekimi ve darbelerle hareket eder.",
                    "Moves under gravity and impacts.",
                ),
            ),
        ] {
            if !primitive && value == Some(true) {
                continue;
            }
            let active = mode == value;
            let enabled = value.is_none() || !nonuniform && (value != Some(true) || dynamic);
            let button = Button::new(
                Text::new(name)
                    .font(bold(if w < 60. { 10.5 } else { 11.5 }))
                    .color(if active { tint } else { TEXT }),
            )
            .fill(if active {
                tint.linear_multiply(0.17)
            } else {
                FIELD
            })
            .stroke((
                1.,
                if active {
                    tint.gamma_multiply(0.72)
                } else {
                    LINE
                },
            ))
            .min_size(vec2(w, 25.));
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(tip)
                .on_disabled_hover_text(if nonuniform {
                    l.t(
                        "Küre için eşit dünya ölçeği gerekir.",
                        "A sphere needs uniform world scale.",
                    )
                } else {
                    l.t(
                        "Önce alt nesne, ışık, kamera veya güneşi ayır.",
                        "Detach children, lights, the camera or sun first.",
                    )
                })
                .clicked()
                && !active
            {
                n.body = value.map(|dynamic| Body {
                    dynamic,
                    box_size: if model { Some([1.; 3]) } else { None },
                    ..n.body.unwrap_or_default()
                });
            }
        }
    });
    if n.body.is_none() {
        let tip = if nonuniform {
            l.t(
                "Kürenin üç dünya eksenini eşitle.",
                "Match all three world axes first.",
            )
        } else if model {
            l.t(
                "Sabit seçip kutuyu modele göre boyutlandır.",
                "Choose Fixed, then size the box to the model.",
            )
        } else {
            l.t(
                "Araçlar içinden geçer. Engel için Sabit seç.",
                "Vehicles pass through. Choose Fixed to block.",
            )
        };
        ui.label(Text::new(tip).color(WARM).size(11.5));
    }
}

fn geometry_changed(n: &mut Node) {
    let model = matches!(n.mesh, Some(Mesh::Model(_)));
    if !model {
        n.animation = None;
    }
    if let Some(body) = n.body.as_mut() {
        if model {
            body.box_size.get_or_insert([1.; 3]);
        } else {
            body.box_size = None;
        }
    }
}

impl Level {
    pub(super) fn details(&mut self, ui: &mut Ui, l: Lang, editing: bool) {
        if self.simulation && self.ride.active() {
            ScrollArea::vertical()
                .id_salt("drive-preview")
                .show(ui, |ui| self.ride.dashboard(ui, l, &self.current.doc));
            return;
        }
        if self.current.multiple() {
            self.multiple(ui, l, editing);
            return;
        }
        let mut fog = self.current.doc.fog;
        let Some(i) = self.selection() else {
            title(ui, l.t("Proje sahnesi", "Project scene"));
            ui.label(&self.source.title);
            ui.monospace(format!("{}.luma.scene.json", self.source.key));
            ui.add_enabled_ui(editing, |ui| scene_fog(ui, l, &mut fog));
            if self.current.doc.fog != fog {
                let mut v = self.current.clone();
                v.doc.fog = fog;
                self.next = Some(v);
            }
            ui.label(l.t(
                "Görünümden veya ağaçtan bir nesne seç. Ağaçta sürükleyerek üst nesneyi değiştir.",
                "Select an object in the viewport or tree. Drag in the tree to change parent.",
            ));
            return;
        };
        let mut n = self.current.doc.nodes[i].clone();
        if editing && n.scatter.is_some() {
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("Kuralı düzenle", "Edit scatter")).clicked() {
                    self.distribute(Some(n.id.clone()));
                }
                if ui
                    .button(l.t("Tek tek düzenle", "Make independent"))
                    .on_hover_text(l.t(
                        "Nesneler ve kimlikleri korunur. Kural kaldırılır.",
                        "Remove the rule, keep the objects and their IDs.",
                    ))
                    .clicked()
                {
                    n.scatter = None;
                }
            });
        }
        let mut parent = n.parent.clone();
        let mut frame = false;
        let rename = std::mem::take(&mut self.rename);
        ScrollArea::vertical()
            .id_salt(("level-details", &n.id))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let (name, tint) = kind(&n, l);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(23., 24.), egui::Sense::hover());
                    tree::icon(ui.painter(), r.center(), &n, tint);
                    let r = ui.add_enabled(
                        editing,
                        egui::TextEdit::singleline(&mut n.name)
                            .font(bold(13.))
                            .hint_text(&n.id)
                            .desired_width(f32::INFINITY),
                    );
                    if rename {
                        r.scroll_to_me(Some(egui::Align::Min));
                        r.request_focus();
                    }
                    r.on_hover_text(l.t("Görünen ad   ·   F2", "Display name   ·   F2"));
                });
                ui.horizontal(|ui| {
                    ui.label(Text::new(name).color(tint).font(bold(11.5)));
                    if editing
                        && n.vehicle.is_some()
                        && ui.small_button(l.t("Stüdyo", "Studio")).clicked()
                    {
                        self.studio_requested = true;
                    }
                    if ui.small_button(l.t("Odakla", "Frame")).clicked() {
                        frame = true
                    }
                    if ui
                        .add(
                            egui::Label::new(Text::new(&n.id).monospace().size(11.).color(MUTED))
                                .truncate()
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text(format!(
                            "{}   ·   {}",
                            l.t("Kimliği kopyala", "Copy ID"),
                            n.id
                        ))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        ui.ctx().copy_text(n.id.clone())
                    }
                });
                ui.add_enabled_ui(editing, |ui| {
                    self.prefab_details(ui, l);
                    let world = (n.mesh == Some(Mesh::Sphere))
                        .then(|| {
                            self.current
                                .doc
                                .resolve()
                                .ok()
                                .map(|poses| poses[i].scale.as_vec3())
                        })
                        .flatten();
                    let children = self
                        .current
                        .doc
                        .nodes
                        .iter()
                        .any(|other| other.parent.as_ref() == Some(&n.id));
                    collision_mode(ui, l, &mut n, children, world);
                    transform(ui, l, &mut n, world);
                    if let Some(v) = &mut n.vehicle {
                        if remove(ui, l.t("Araç", "Vehicle"), l) {
                            n.vehicle = None
                        } else {
                            ui.push_id(&n.id, |ui| self.ride.edit(ui, l, v, &self.source));
                        }
                        return;
                    }
                    if let Some(body) = &mut n.body {
                        if let Some(size) = &mut body.box_size {
                            axis(
                                ui,
                                l.t("Çarpışma kutusu · m", "Collision box · m"),
                                size,
                                0.005,
                                true,
                            );
                        }
                        number(
                            ui,
                            l.t("Lastik tutuşu", "Tire grip"),
                            &mut body.grip,
                            0.,
                            4.,
                            0.01,
                        );
                    }
                    let root = l.t("Sahne kökü", "Scene root");
                    ComboBox::from_id_salt("parent")
                        .truncate()
                        .width(ui.available_width())
                        .selected_text(parent.as_deref().unwrap_or(root))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut parent, None, root);
                            let branch = self.current.branch(&n.id);
                            for (i, other) in self.current.doc.nodes.iter().enumerate() {
                                if self.selectable(i)
                                    && !branch.contains(&other.id)
                                    && other.vehicle.is_none()
                                    && !other.body.is_some_and(|b| b.dynamic)
                                {
                                    ui.selectable_value(
                                        &mut parent,
                                        Some(other.id.clone()),
                                        format!("{}    {}", label(other), other.id),
                                    );
                                }
                            }
                        });
                    if let Some(mesh) = &mut n.mesh {
                        if remove(ui, l.t("Geometri", "Geometry"), l) {
                            n.mesh = None;
                            n.material = None;
                            n.animation = None;
                            n.body = None;
                            n.sound = None;
                        } else {
                            ComboBox::from_id_salt("geometry")
                                .truncate()
                                .width(ui.available_width())
                                .selected_text(match mesh {
                                    Mesh::Box => l.t("Küp", "Cube"),
                                    Mesh::Sphere => l.t("Küre", "Sphere"),
                                    Mesh::Ground => l.t("Zemin", "Ground"),
                                    Mesh::Model(path) => path.as_str(),
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(mesh, Mesh::Box, l.t("Küp", "Cube"));
                                    ui.selectable_value(mesh, Mesh::Sphere, l.t("Küre", "Sphere"));
                                    ui.add_enabled_ui(!n.body.is_some_and(|b| b.dynamic), |ui| {
                                        ui.selectable_value(
                                            mesh,
                                            Mesh::Ground,
                                            l.t("Zemin", "Ground"),
                                        );
                                        for file in &self.source.models {
                                            ui.selectable_value(
                                                mesh,
                                                Mesh::Model(file.clone()),
                                                file,
                                            );
                                        }
                                    });
                                });
                        }
                    }
                    if self.current.doc.nodes[i].mesh != n.mesh {
                        geometry_changed(&mut n);
                    }
                    if let Some(m) = &mut n.material {
                        if remove(ui, l.t("Malzeme", "Material"), l) {
                            n.material = None;
                        } else {
                            color(ui, l.t("Renk", "Color"), &mut m.color);
                            number(
                                ui,
                                l.t("Metalik", "Metallic"),
                                &mut m.metallic,
                                0.,
                                1.,
                                0.01,
                            );
                            number(
                                ui,
                                l.t("Pürüzlülük", "Roughness"),
                                &mut m.roughness,
                                0.,
                                1.,
                                0.01,
                            );
                        }
                    }
                    if let Some(s) = &mut n.sun {
                        if remove(ui, l.t("Güneş", "Sun"), l) {
                            n.sun = None;
                        } else {
                            number(
                                ui,
                                l.t("Şiddet", "Intensity"),
                                &mut s.intensity,
                                0.,
                                1000.,
                                0.01,
                            );
                            scene_fog(ui, l, &mut fog);
                        }
                    }
                    if let Some(a) = &mut n.light {
                        if remove(ui, l.t("Işık", "Light"), l) {
                            n.light = None;
                        } else {
                            ui.horizontal(|ui| {
                                ui.selectable_value(
                                    &mut a.kind,
                                    LightKind::Point,
                                    l.t("Nokta", "Point"),
                                );
                                ui.selectable_value(&mut a.kind, LightKind::Spot, "Spot");
                            });
                            color(ui, l.t("Renk", "Color"), &mut a.color);
                            number(
                                ui,
                                l.t("Şiddet", "Intensity"),
                                &mut a.intensity,
                                0.,
                                1e8,
                                0.1,
                            );
                            number(
                                ui,
                                l.t("Menzil  /  m", "Range  /  m"),
                                &mut a.range,
                                0.01,
                                1e6,
                                0.05,
                            );
                            if a.kind == LightKind::Spot {
                                number(
                                    ui,
                                    l.t("Yarı açı  /  °", "Half angle  /  °"),
                                    &mut a.angle_deg,
                                    1.,
                                    89.,
                                    0.25,
                                );
                                number(
                                    ui,
                                    l.t("Yumuşaklık", "Penumbra"),
                                    &mut a.penumbra,
                                    0.,
                                    1.,
                                    0.01,
                                );
                            }
                            ui.checkbox(&mut a.shadow, l.t("Gölge üret", "Cast shadows"));
                        }
                    }
                    if let Some(c) = &mut n.camera {
                        if remove(ui, l.t("Kamera", "Camera"), l) {
                            n.camera = None;
                        } else {
                            number(
                                ui,
                                l.t("Dikey görüş  /  °", "Vertical FOV  /  °"),
                                &mut c.fov,
                                5.,
                                120.,
                                0.15,
                            );
                            ui.add(
                                DragValue::new(&mut c.distance)
                                    .range(0.01..=1e6)
                                    .speed(0.01)
                                    .suffix(" m"),
                            )
                            .on_hover_text(l.t("Hedef mesafesi", "Target distance"));
                            ui.checkbox(&mut c.manual, l.t("Oyun kontrolü", "Game controls"));
                            ui.checkbox(&mut c.natural, l.t("Doğal görünüm", "Natural look"));
                            illustrated(ui, l, c);
                            number(
                                ui,
                                l.t("Pozlama  /  EV", "Exposure  /  EV"),
                                &mut c.exposure_ev,
                                -8.,
                                8.,
                                0.01,
                            );
                            let mut focus = c.focus_distance.is_some() || c.f_stop.is_some();
                            if ui
                                .checkbox(&mut focus, l.t("Alan derinliği", "Depth of field"))
                                .changed()
                            {
                                c.focus_distance = focus.then_some(c.distance as f32);
                                c.f_stop = focus.then_some(2.8);
                            }
                            if let Some(d) = &mut c.focus_distance {
                                number(ui, l.t("Odak  /  m", "Focus  /  m"), d, 0.01, 1e6, 0.01);
                            }
                            if let Some(f) = &mut c.f_stop {
                                number(ui, "f/", f, 0.7, 64., 0.05);
                            }
                        }
                    }
                    if let Some(a) = &mut n.animation {
                        if remove(ui, l.t("Animasyon", "Animation"), l) {
                            n.animation = None;
                        } else {
                            ui.text_edit_singleline(&mut a.clip);
                            ui.checkbox(&mut a.looping, l.t("Tekrarla", "Loop"));
                            number(ui, l.t("Hız", "Speed"), &mut a.speed, 0., 100., 0.01);
                        }
                    }
                    if let Some(sound) = &mut n.sound {
                        if remove(ui, l.t("Ses", "Sound"), l) {
                            n.sound = None;
                        } else {
                            ComboBox::from_id_salt("sound-file")
                                .selected_text(&sound.path)
                                .show_ui(ui, |ui| {
                                    for path in &self.source.sounds {
                                        ui.selectable_value(&mut sound.path, path.clone(), path);
                                    }
                                });
                            ui.checkbox(&mut sound.looping, l.t("Tekrarla", "Loop"));
                        }
                    }
                    ui.separator();
                    ui.menu_button(l.t("+ Bileşen ekle", "+ Add component"), |ui| {
                        let mut add = |allow: bool, name: &str| {
                            if allow && ui.button(name).clicked() {
                                ui.close();
                                true
                            } else {
                                false
                            }
                        };
                        if add(
                            n.mesh.is_none()
                                && n.light.is_none()
                                && n.camera.is_none()
                                && n.sun.is_none()
                                && !self
                                    .current
                                    .doc
                                    .nodes
                                    .iter()
                                    .any(|x| x.parent.as_ref() == Some(&n.id)),
                            l.t("Araç", "Vehicle"),
                        ) {
                            n.vehicle = Some(Default::default());
                        }
                        if add(n.mesh.is_none(), l.t("Geometri", "Geometry")) {
                            set_new_geometry(&mut n, Mesh::Box);
                        }
                        if add(
                            n.mesh.is_some() && n.material.is_none(),
                            l.t("Malzeme", "Material"),
                        ) {
                            let mut m = Material::default();
                            if matches!(n.mesh, Some(Mesh::Model(_))) {
                                m.metallic = 1.;
                                m.roughness = 1.;
                            }
                            n.material = Some(m)
                        }
                        let can_attach = !n.body.is_some_and(|b| b.dynamic);
                        if add(can_attach && n.light.is_none(), l.t("Işık", "Light")) {
                            n.light = Some(Light::default());
                        }
                        if add(
                            can_attach && !self.current.doc.nodes.iter().any(|k| k.sun.is_some()),
                            l.t("Güneş", "Sun"),
                        ) {
                            n.sun = Some(Sun { intensity: 1. });
                        }
                        if add(
                            can_attach
                                && !self.current.doc.nodes.iter().any(|k| k.camera.is_some()),
                            l.t("Kamera", "Camera"),
                        ) {
                            n.camera = Some(Camera::default());
                        }
                        if add(
                            matches!(n.mesh, Some(Mesh::Model(_))) && n.animation.is_none(),
                            l.t("Animasyon", "Animation"),
                        ) {
                            n.animation = Some(Animation {
                                clip: "Idle".into(),
                                speed: 1.,
                                looping: true,
                            });
                        }
                        if add(
                            n.mesh.is_some() && n.sound.is_none() && !self.source.sounds.is_empty(),
                            l.t("Ses", "Sound"),
                        ) {
                            n.sound = Some(Sound {
                                path: self.source.sounds[0].clone(),
                                looping: true,
                            });
                        }
                    });
                });
            });
        self.focus |= frame;
        if parent != n.parent {
            let mut v = self.current.clone();
            match v.doc.reparent(&n.id, parent.as_deref()) {
                Ok(()) => self.next = Some(v),
                Err(e) => self.message = Some(e),
            }
        } else if self.current.doc.nodes[i] != n || self.current.doc.fog != fog {
            let mut v = self.current.clone();
            v.doc.fog = fog;
            v.doc.nodes[i] = n;
            self.next = Some(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2};
    fn choose(node: &mut Node, lang: Lang, width: f32, fraction: f32, children: bool) {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        let pos = pos2(width * fraction, 40.);
        for state in [None, Some(true), Some(false)] {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 180.))),
                ..Default::default()
            };
            if let Some(pressed) = state {
                input.events = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ];
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        collision_mode(
                            ui,
                            lang,
                            node,
                            children,
                            Some(glam::Vec3::from(node.transform.scale.map(|v| v as f32))),
                        );
                    });
            });
        }
    }

    #[test]
    fn inspector_can_enable_existing_boxes_and_reject_invalid_modes() {
        for (l, w) in [(Lang::Tr, 194.), (Lang::En, 310.)] {
            let mut node = Node {
                mesh: Some(Mesh::Box),
                ..Default::default()
            };
            choose(&mut node, l, w, 0.50, false);
            assert_eq!(node.body, Some(Body::default()));
            node.body.as_mut().unwrap().grip = 0.45;
            choose(&mut node, l, w, 0.83, true);
            assert!(!node.body.unwrap().dynamic);
            choose(&mut node, l, w, 0.83, false);
            assert!(node.body.unwrap().dynamic);
            assert_eq!(node.body.unwrap().grip, 0.45);
            choose(&mut node, l, w, 0.17, false);
            assert_eq!(node.body, None);
            node.mesh = Some(Mesh::Sphere);
            node.transform.scale = [1., 1., 2.];
            choose(&mut node, l, w, 0.50, false);
            assert_eq!(node.body, None);
            node.mesh = Some(Mesh::Model("assets/t.glb".into()));
            choose(&mut node, l, w, 0.75, false);
            assert_eq!(node.body.unwrap().box_size, Some([1.; 3]));
            node.body.as_mut().unwrap().box_size = Some([2.; 3]);
            choose(&mut node, l, w, 0.75, false);
            assert_eq!(node.body.unwrap().box_size, Some([2.; 3]));
            node.mesh = Some(Mesh::Box);
            geometry_changed(&mut node);
            assert_eq!(node.body, Some(Body::default()));
        }
    }
}
