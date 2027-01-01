//! Vehicle configuration in the Details panel.
use super::super::view;
use super::*;
use luma_engine::vehicle::{
    MAX_PANELS, VehicleAudio, VehicleDial, VehicleLamp, VehicleLamps, VehiclePanel, VehicleSelector,
};

fn field(ui: &mut Ui, label: &str, v: &mut f64, min: f64, max: f64, step: f64) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [78., 21.],
            DragValue::new(v)
                .speed(step)
                .range(min..=max)
                .max_decimals(5),
        );
        ui.label(Text::new(label).size(12.));
    });
}
fn model(ui: &mut Ui, l: Lang, label: &str, paths: &[String], selected: &mut Option<String>) {
    ui.label(Text::new(label).color(MUTED).small());
    let none = l.t("Varsayılan", "Default");
    select_file(ui, label, paths, selected, none);
}
fn select_file(
    ui: &mut Ui,
    label: &str,
    paths: &[String],
    selected: &mut Option<String>,
    none: &str,
) {
    ComboBox::from_id_salt(label)
        .width(ui.available_width())
        .selected_text(
            selected
                .as_ref()
                .and_then(|p| p.rsplit('/').next())
                .unwrap_or(none),
        )
        .show_ui(ui, |ui| {
            ui.selectable_value(selected, None, none);
            for path in paths {
                ui.selectable_value(selected, Some(path.clone()), path);
            }
        });
}
fn curve(ui: &mut Ui, points: &mut Vec<[f64; 2]>, l: Lang) {
    let max = points.iter().map(|p| p[1]).fold(1., f64::max);
    let end = points.last().unwrap()[0].max(1.);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(r, 4, FIELD);
    let rect = r.shrink(7.);
    for i in 1..4 {
        let y = rect.top() + rect.height() * i as f32 / 4.;
        painter.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(1., LINE),
        );
    }
    let map = |p: [f64; 2]| {
        pos2(
            rect.left() + rect.width() * (p[0] / end) as f32,
            rect.bottom() - rect.height() * (p[1] / max) as f32,
        )
    };
    for segment in points.windows(2) {
        painter.line_segment([map(segment[0]), map(segment[1])], Stroke::new(1.8, BLUE));
    }
    for &p in points.iter() {
        painter.circle_filled(map(p), 2.7, GREEN);
    }
    ui.label(
        Text::new(l.t(
            "Devir / dk            Tork / Nm",
            "Speed / rpm        Torque / Nm",
        ))
        .color(MUTED)
        .small(),
    );
    let mut delete = None;
    for i in 0..points.len() {
        let min = if i == 0 { 0. } else { points[i - 1][0] + 0.001 };
        let max = points.get(i + 1).map_or(100000., |v| v[0] - 0.001);
        ui.horizontal(|ui| {
            ui.add_sized(
                [76., 21.],
                DragValue::new(&mut points[i][0])
                    .range(min..=max.max(min))
                    .speed(10.),
            );
            ui.add_sized(
                [76., 21.],
                DragValue::new(&mut points[i][1])
                    .range(0.0..=100000.)
                    .speed(1.),
            );
            if points.len() > 2 && ui.small_button("−").clicked() {
                delete = Some(i)
            }
        });
    }
    if let Some(i) = delete {
        points.remove(i);
    }
    if points.len() < 64 && end < 100000. && ui.button(l.t("+ Nokta", "+ Sample")).clicked() {
        points.push([(end + 500.).min(100000.), points.last().unwrap()[1]]);
    }
}
fn wheel(ui: &mut Ui, l: Lang, w: &mut Wheel, paths: &[String]) {
    view::axis(
        ui,
        l.t("Poyra merkezi / m", "Hub center / m"),
        &mut w.center,
        0.003,
        false,
    );
    field(
        ui,
        l.t("Yarıçap / m", "Radius / m"),
        &mut w.radius,
        0.05,
        4.,
        0.002,
    );
    field(
        ui,
        l.t("Genişlik / m", "Width / m"),
        &mut w.width,
        0.02,
        5.,
        0.002,
    );
    field(
        ui,
        l.t("Kütle / kg", "Mass / kg"),
        &mut w.mass,
        0.5,
        5000.,
        0.1,
    );
    ui.horizontal(|ui| {
        ui.add(DragValue::new(&mut w.axle));
        ui.label(l.t("Aks · 0 ön", "Axle · 0 front"));
        ui.checkbox(&mut w.driven, l.t("Tahrik", "Driven"));
    });
    field(
        ui,
        l.t("Dönüş oranı", "Steer factor"),
        &mut w.steer,
        -1.,
        1.,
        0.01,
    );
    ui.horizontal(|ui| {
        ui.label(l.t("Temas", "Contact"));
        ui.selectable_value(&mut w.contact, Contact::Ray, l.t("Işın", "Ray"));
        ui.selectable_value(&mut w.contact, Contact::Sphere, l.t("Küre", "Sphere"));
    });
    field(
        ui,
        l.t("Yay / N/m", "Spring / N/m"),
        &mut w.spring,
        100.,
        1e7,
        100.,
    );
    field(
        ui,
        l.t("Sıkışma / Ns/m", "Bump / Ns/m"),
        &mut w.compression_damping,
        0.,
        5e5,
        10.,
    );
    field(
        ui,
        l.t("Geri açılma / Ns/m", "Rebound / Ns/m"),
        &mut w.rebound_damping,
        0.,
        5e5,
        10.,
    );
    field(
        ui,
        l.t("Yukarı / m", "Raise / m"),
        &mut w.raise,
        0.001,
        4.,
        0.001,
    );
    field(
        ui,
        l.t("Aşağı / m", "Drop / m"),
        &mut w.drop,
        0.001,
        4.,
        0.001,
    );
    field(
        ui,
        l.t("Tutuş çarpanı", "Grip multiplier"),
        &mut w.grip,
        0.,
        5.,
        0.01,
    );
    field(
        ui,
        l.t("Tepe kayması", "Peak slip"),
        &mut w.slip_peak,
        0.01,
        2.,
        0.001,
    );
    field(
        ui,
        l.t("Kayma açısı / °", "Peak angle / °"),
        &mut w.corner_peak_deg,
        0.5,
        60.,
        0.1,
    );
    field(
        ui,
        l.t("Fren / Nm", "Brake / Nm"),
        &mut w.brake_torque,
        0.,
        1e6,
        10.,
    );
    field(
        ui,
        l.t("El freni / Nm", "Handbrake / Nm"),
        &mut w.handbrake_torque,
        0.,
        1e6,
        10.,
    );
    model(
        ui,
        l,
        l.t("Jant ve lastik", "Wheel override"),
        paths,
        &mut w.model,
    );
    model(
        ui,
        l,
        l.t("Kaliper ve taşıyıcı", "Caliper and upright"),
        paths,
        &mut w.upright,
    );
    ui.checkbox(&mut w.flip, l.t("Modeli 180° çevir", "Flip mesh by 180°"));
    ui.collapsing(
        format!(
            "{}  ·  {}",
            l.t("Bağlantılar", "Suspension links"),
            w.links.len()
        ),
        |ui| {
            let mut remove = None;
            for (i, link) in w.links.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    let name = link.model.rsplit('/').next().unwrap_or_default();
                    let label = format!("{:02}  {}", i + 1, name);
                    egui::CollapsingHeader::new(label)
                        .id_salt("details")
                        .show(ui, |ui| {
                            ComboBox::from_id_salt("part")
                                .width(ui.available_width())
                                .selected_text(link.model.rsplit('/').next().unwrap_or_default())
                                .show_ui(ui, |ui| {
                                    for path in paths {
                                        ui.selectable_value(&mut link.model, path.clone(), path);
                                    }
                                });
                            ui.horizontal_wrapped(|ui| {
                                ui.selectable_value(
                                    &mut link.mount,
                                    LinkMount::Span,
                                    l.t("İki uç", "Span"),
                                );
                                ui.selectable_value(
                                    &mut link.mount,
                                    LinkMount::Chassis,
                                    l.t("Şasi", "Chassis"),
                                );
                                ui.selectable_value(
                                    &mut link.mount,
                                    LinkMount::Hub,
                                    l.t("Poyra", "Hub"),
                                );
                            });
                            view::axis(
                                ui,
                                l.t("Şasi bağlantısı / m", "Chassis pivot / m"),
                                &mut link.chassis,
                                0.001,
                                false,
                            );
                            view::axis(
                                ui,
                                l.t("Poyra ofseti / m", "Hub offset / m"),
                                &mut link.hub,
                                0.001,
                                false,
                            );
                            if link.mount == LinkMount::Span {
                                field(
                                    ui,
                                    l.t("Model boyu / m", "Model length / m"),
                                    &mut link.length,
                                    0.001,
                                    100.,
                                    0.001,
                                );
                            }
                            field(
                                ui,
                                l.t("Mil açısı / °", "Axial roll / °"),
                                &mut link.roll_deg,
                                -3600.,
                                3600.,
                                0.5,
                            );
                            ui.checkbox(
                                &mut link.steer,
                                l.t("Direksiyonu izle", "Follow steering"),
                            );
                            if ui.button(l.t("Bağlantıyı kaldır", "Remove link")).clicked() {
                                remove = Some(i);
                            }
                        });
                });
            }
            if let Some(i) = remove {
                w.links.remove(i);
            }
            if w.links.len() < MAX_LINKS {
                ui.add_enabled_ui(!paths.is_empty(), |ui| {
                    ui.menu_button(l.t("+ Bağlantı ekle", "+ Add link"), |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(240.)
                            .show(ui, |ui| {
                                for path in paths {
                                    if ui.button(path).clicked() {
                                        let [x, y, z] = w.center;
                                        w.links.push(WheelLink {
                                            model: path.clone(),
                                            mount: LinkMount::Span,
                                            chassis: [x * 0.5, y + 0.25, z],
                                            hub: [0.; 3],
                                            roll_deg: 0.,
                                            length: 1.,
                                            steer: false,
                                        });
                                        ui.close();
                                    }
                                }
                            });
                    });
                });
            }
        },
    );
}

impl Preview {
    pub fn edit(&mut self, ui: &mut Ui, l: Lang, v: &mut VehicleSpec, source: &Source) {
        let models = &source.models;
        let t = &v.transmission;
        let peak = v
            .engine
            .torque_curve
            .iter()
            .map(|p| p[1])
            .fold(0., f64::max);
        ui.label(
            Text::new(format!(
                "{:.0} kg    {:.0} Nm    {}×{}    {}",
                v.mass,
                peak,
                v.wheels.len(),
                v.wheels.iter().filter(|w| w.driven).count(),
                if t.automatic {
                    l.t("Otomatik", "Auto")
                } else {
                    l.t("Manuel", "Manual")
                }
            ))
            .color(MUTED),
        );
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut v.abs, "ABS");
            ui.checkbox(
                &mut v.traction_control,
                l.t("Çekiş kontrolü", "Traction control"),
            );
        });
        let previous = v
            .lamps
            .as_ref()
            .map(|_| v.body_models().map(str::to_owned).collect::<Vec<_>>());
        ui.collapsing(l.t("Şasi ve kütle merkezi", "Chassis and mass"), |ui| {
            model(
                ui,
                l,
                l.t("Gövde modeli", "Chassis model"),
                models,
                &mut v.chassis,
            );
            model(
                ui,
                l,
                l.t("Teker modeli", "Wheel model"),
                models,
                &mut v.wheel_model,
            );
            field(
                ui,
                l.t("Kütle / kg", "Mass / kg"),
                &mut v.mass,
                20.,
                80000.,
                2.,
            );
            view::axis(
                ui,
                l.t("Çarpışma kutusu / m", "Collider size / m"),
                &mut v.size,
                0.005,
                true,
            );
            view::axis(
                ui,
                l.t("Kütle merkezi / m", "Center of mass / m"),
                &mut v.center_of_mass,
                0.002,
                false,
            );
            field(
                ui,
                l.t("Sürtünme CdA / m²", "Drag CdA / m²"),
                &mut v.drag_area,
                0.,
                50.,
                0.01,
            );
            field(
                ui,
                l.t("Basma ClA / m²", "Downforce ClA / m²"),
                &mut v.downforce_area,
                0.,
                50.,
                0.01,
            );
            field(
                ui,
                l.t("Yuvarlanma", "Rolling resistance"),
                &mut v.rolling,
                0.,
                0.5,
                0.001,
            );
            field(
                ui,
                l.t("Viraj demiri / N/m", "Anti-roll / N/m"),
                &mut v.anti_roll,
                0.,
                1e6,
                50.,
            );
        });
        ui.collapsing(l.t("Kabin göstergeleri", "Cabin instruments"), |ui| {
            instruments(ui, l, v, models)
        });
        ui.collapsing(l.t("Gövde panelleri", "Body panels"), |ui| {
            panels(ui, l, v, models)
        });
        if previous.is_some_and(|old| v.body_models().ne(old.iter().map(String::as_str)))
            && let Ok(names) = source.body_emitters(v)
            && let Some(lamps) = &mut v.lamps
        {
            // Retain bindings shared by any remaining piece of the bodywork.
            for slot in [&mut lamps.brake, &mut lamps.reverse] {
                if let Some(binding) = slot {
                    binding.materials.retain(|s| names.contains(s));
                    if binding.materials.is_empty() {
                        *slot = None;
                    }
                }
            }
            if lamps == &VehicleLamps::default() {
                v.lamps = None;
            }
        }
        ui.collapsing(l.t("Darbe ve hasar", "Impact and damage"), |ui| {
            damage(ui, l, v)
        });
        ui.collapsing(l.t("Araç sesleri", "Vehicle audio"), |ui| {
            audio(ui, l, v, &source.sounds)
        });
        ui.collapsing(
            l.t("Fren ve geri vites lambaları", "Brake & reverse lamps"),
            |ui| lights(ui, l, v, source),
        );
        ui.collapsing(l.t("Direksiyon", "Steering"), |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut v.steering, Steering::Ackermann, "Ackermann");
                ui.selectable_value(
                    &mut v.steering,
                    Steering::Parallel,
                    l.t("Paralel", "Parallel"),
                );
            });
            field(
                ui,
                l.t("Azami açı / °", "Steering lock / °"),
                &mut v.max_steer_deg,
                0.,
                80.,
                0.1,
            );
            field(
                ui,
                l.t("Dönüş hızı / s⁻¹", "Steer rate / s⁻¹"),
                &mut v.steer_rate,
                0.1,
                50.,
                0.01,
            );
            field(
                ui,
                l.t("Hız duyarlılığı", "Speed sensitivity"),
                &mut v.speed_sensitivity,
                0.,
                1.,
                0.0001,
            );
        });
        ui.collapsing(
            l.t("Motor ve tork eğrisi", "Engine and torque curve"),
            |ui| {
                let e = &mut v.engine;
                field(
                    ui,
                    l.t("Rölanti / rpm", "Idle / rpm"),
                    &mut e.idle_rpm,
                    100.,
                    10000.,
                    10.,
                );
                field(
                    ui,
                    l.t("Devir sınırı / rpm", "Redline / rpm"),
                    &mut e.max_rpm,
                    e.idle_rpm + 10.,
                    60000.,
                    10.,
                );
                field(
                    ui,
                    l.t("Atalet / kg·m²", "Inertia / kg·m²"),
                    &mut e.inertia,
                    0.01,
                    100.,
                    0.01,
                );
                field(
                    ui,
                    l.t("Motor freni / Nm", "Engine brake / Nm"),
                    &mut e.braking,
                    0.,
                    1e5,
                    1.,
                );
                curve(ui, &mut e.torque_curve, l);
            },
        );
        ui.collapsing(
            l.t("Şanzıman ve diferansiyel", "Gearbox and differential"),
            |ui| {
                let t = &mut v.transmission;
                ui.checkbox(&mut t.automatic, l.t("Otomatik", "Automatic"));
                if t.automatic {
                    field(
                        ui,
                        l.t("Yükselt / rpm", "Shift up / rpm"),
                        &mut t.up_rpm,
                        t.down_rpm + 1.,
                        v.engine.max_rpm,
                        10.,
                    );
                    field(
                        ui,
                        l.t("Düşür / rpm", "Shift down / rpm"),
                        &mut t.down_rpm,
                        v.engine.idle_rpm + 1.,
                        t.up_rpm - 1.,
                        10.,
                    );
                }
                for (i, g) in t.ratios.iter_mut().enumerate() {
                    field(
                        ui,
                        &format!("{} {}", i + 1, l.t("ileri", "forward")),
                        g,
                        0.01,
                        30.,
                        0.01,
                    );
                }
                ui.horizontal(|ui| {
                    if t.ratios.len() < 16 && ui.button(l.t("+ Vites", "+ Gear")).clicked() {
                        t.ratios.push((t.ratios.last().unwrap() * 0.8).max(0.01));
                    }
                    if t.ratios.len() > 1
                        && ui.button(l.t("Son vitesi sil", "Delete last")).clicked()
                    {
                        t.ratios.pop();
                    }
                });
                field(ui, l.t("Geri", "Reverse"), &mut t.reverse, 0.01, 30., 0.01);
                field(
                    ui,
                    l.t("Son dişli", "Final drive"),
                    &mut t.final_drive,
                    0.1,
                    30.,
                    0.01,
                );
                field(
                    ui,
                    l.t("Verim", "Efficiency"),
                    &mut t.efficiency,
                    0.01,
                    1.,
                    0.01,
                );
                field(
                    ui,
                    l.t("Geçiş / sn", "Shift time / s"),
                    &mut t.shift_time,
                    0.,
                    5.,
                    0.005,
                );
                field(
                    ui,
                    l.t("Debriyaj / Nm", "Clutch / Nm"),
                    &mut t.clutch_torque,
                    1.,
                    1e5,
                    2.,
                );
                field(
                    ui,
                    l.t("Ön aks payı", "Front share"),
                    &mut t.front_split,
                    0.,
                    1.,
                    0.005,
                );
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(
                        &mut t.differential,
                        Differential::Open,
                        l.t("Açık", "Open"),
                    );
                    ui.selectable_value(
                        &mut t.differential,
                        Differential::LimitedSlip,
                        l.t("Sınırlı", "Limited slip"),
                    );
                    ui.selectable_value(
                        &mut t.differential,
                        Differential::Locked,
                        l.t("Kilitli", "Locked"),
                    );
                });
                field(ui, l.t("Kilit oranı", "Bias"), &mut t.bias, 0., 1., 0.01);
            },
        );
        ui.collapsing(
            l.t("Tekerler ve süspansiyon", "Wheels and suspension"),
            |ui| {
                self.picker(ui, v.wheels.len());
                let i = self.wheel;
                ui.horizontal_wrapped(|ui| {
                    if v.wheels.len() < MAX_WHEELS && ui.button(l.t("+ Teker", "+ Wheel")).clicked()
                    {
                        let mut new = v.wheels[i].clone();
                        while v.wheels.iter().any(|w| w.center == new.center) {
                            new.center[2] += 0.1;
                        }
                        self.wheel = v.wheels.len();
                        v.wheels.push(new);
                    }
                    if v.wheels.len() > 2 && ui.button(l.t("Sil", "Remove")).clicked() {
                        v.wheels.remove(i);
                    }
                });
                self.wheel = self.wheel.min(v.wheels.len() - 1);
                ui.push_id(self.wheel, |ui| {
                    wheel(ui, l, &mut v.wheels[self.wheel], models)
                });
            },
        );
    }
}

fn audio(ui: &mut Ui, l: Lang, v: &mut VehicleSpec, files: &[String]) {
    if files.is_empty() {
        ui.label(l.t("Game.json içine bir WAV ekle.", "Add a WAV to Game.json."));
        return;
    }
    let mut a = v.audio.clone().unwrap_or_default();
    let before = a.clone();
    for (label, file) in [
        (l.t("Rölanti", "Idle"), &mut a.idle),
        (l.t("Gaz altında", "Engine under load"), &mut a.throttle),
        (l.t("Lastik kayması", "Tyre slip"), &mut a.skid),
        (
            l.t("Süspansiyon darbesi", "Suspension impact"),
            &mut a.impact,
        ),
    ] {
        ui.label(Text::new(label).color(MUTED).small());
        select_file(ui, label, files, file, l.t("Kapalı", "Off"));
    }
    if a.throttle.is_some() {
        let mut rpm = a.throttle_rpm.unwrap_or(v.engine.max_rpm * 0.52);
        ui.horizontal(|ui| {
            if ui
                .add(DragValue::new(&mut rpm).speed(10.).range(100.0..=100000.))
                .changed()
            {
                a.throttle_rpm = Some(rpm);
            }
            ui.label(l.t("Kayıt devri", "Loop RPM"));
            if ui.small_button(l.t("Oto", "Auto")).clicked() {
                a.throttle_rpm = None
            }
        });
    }
    ui.add(egui::Slider::new(&mut a.volume, 0.0..=1.0).text(l.t("Seviye", "Level")));
    if ui
        .button(l.t("Ses bağlarını kaldır", "Remove audio"))
        .clicked()
    {
        v.audio = None;
    } else if a != before {
        v.audio = (a != VehicleAudio::default()).then_some(a);
    }
}

fn lights(ui: &mut Ui, l: Lang, v: &mut VehicleSpec, source: &Source) {
    let names = match source.body_emitters(v) {
        Ok(names) => names,
        Err(e) => {
            ui.label(e);
            return;
        }
    };
    if names.is_empty() {
        ui.label(l.t(
            "Gövde parçalarında adlandırılmış ışıklı malzeme yok.",
            "No named emissive material on the body.",
        ));
        return;
    }
    let mut bind = v.lamps.clone().unwrap_or_default();
    let before = bind.clone();
    ui.label(
        Text::new(l.t(
            "Şasi malzemesi   /   Emisyon çarpanı",
            "Chassis material   /   Emission gain",
        ))
        .color(MUTED)
        .small(),
    );
    for (idx, heading) in [l.t("Fren", "Brake"), l.t("Geri vites", "Reverse")]
        .into_iter()
        .enumerate()
    {
        let (group, other) = if idx == 0 {
            (&mut bind.brake, &bind.reverse)
        } else {
            (&mut bind.reverse, &bind.brake)
        };
        ui.push_id(idx, |ui| {
            ui.label(Text::new(heading).font(bold(13.)));
            let mut entry = group.clone().unwrap_or_default();
            for name in &names {
                let mut active = entry.materials.contains(name);
                let disabled = other.as_ref().is_some_and(|o| o.materials.contains(name))
                    || (!active && entry.materials.len() >= 16);
                if ui
                    .add_enabled(!disabled, egui::Checkbox::new(&mut active, name.as_str()))
                    .changed()
                {
                    if active {
                        entry.materials.push(name.clone())
                    } else {
                        entry.materials.retain(|s| s != name)
                    }
                }
            }
            if !entry.materials.is_empty() {
                intensity(ui, l, &mut entry);
                *group = Some(entry)
            } else {
                *group = None
            }
        });
    }
    if bind != before {
        v.lamps = (bind != VehicleLamps::default()).then_some(bind);
    }
}
fn intensity(ui: &mut Ui, l: Lang, lamp: &mut VehicleLamp) {
    ui.horizontal_wrapped(|ui| {
        for (label, level) in [
            (l.t("Açık", "On"), &mut lamp.on),
            (l.t("Kapalı", "Off"), &mut lamp.off),
        ] {
            ui.label(Text::new(label).small());
            ui.add(
                DragValue::new(level)
                    .range(0.0..=256.)
                    .speed(0.05)
                    .max_decimals(3),
            );
        }
    });
}

fn panels(ui: &mut Ui, l: Lang, v: &mut VehicleSpec, models: &[String]) {
    ui.label(
        Text::new(l.t(
            "Paneli kapalı konumda, kökeni menteşede modelle. Sabit parçalarda açı 0°.",
            "Author the closed model with its origin on the hinge. Use 0° for fixed parts.",
        ))
        .small()
        .color(MUTED),
    );
    let mut remove = None;
    for (i, panel) in v.panels.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            egui::CollapsingHeader::new(format!("{}    {:+.1}°", panel.id, panel.angle_deg))
                .id_salt("body-panel")
                .show(ui, |ui| {
                    let previous = panel.id.clone();
                    ui.label(l.t("Kalıcı kimlik", "Stable ID"));
                    ui.add(
                        egui::TextEdit::singleline(&mut panel.id)
                            .char_limit(80)
                            .desired_width(ui.available_width()),
                    );
                    if previous != panel.id
                        && let Some(d) = v.damage.as_mut()
                        && let Some(p) = d.panels.iter_mut().find(|p| p.id == previous)
                    {
                        p.id.clone_from(&panel.id);
                    }
                    ui.label(l.t("Panel modeli", "Panel model"));
                    ComboBox::from_id_salt("panel-model")
                        .width(ui.available_width())
                        .selected_text(panel.model.rsplit('/').next().unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for m in models {
                                ui.selectable_value(&mut panel.model, m.clone(), m);
                            }
                        });
                    let label = l.t("Üst çerçeve", "Upper frame");
                    ui.label(label);
                    select_file(
                        ui,
                        label,
                        models,
                        &mut panel.upper_model,
                        l.t("Yok", "None"),
                    );
                    view::axis(
                        ui,
                        l.t("Menteşe merkezi / m", "Pivot / m"),
                        &mut panel.pivot,
                        0.001,
                        false,
                    );
                    view::axis(
                        ui,
                        l.t("Dönme ekseni", "Axis"),
                        &mut panel.axis,
                        0.01,
                        false,
                    );
                    field(
                        ui,
                        l.t("Açı / °", "Travel / °"),
                        &mut panel.angle_deg,
                        -180.,
                        180.,
                        0.5,
                    );
                    if panel.angle_deg != 0. {
                        field(
                            ui,
                            l.t("Süre / sn", "Duration / s"),
                            &mut panel.seconds,
                            0.01,
                            60.,
                            0.01,
                        );
                    }
                    ui.checkbox(&mut panel.cutaway, l.t("Kesitte gizle", "Hide in section"));
                    if ui
                        .small_button(l.t("Paneli kaldır", "Remove panel"))
                        .clicked()
                    {
                        remove = Some(i);
                    }
                });
        });
    }
    if let Some(i) = remove {
        let panel = v.panels.remove(i);
        if let Some(d) = &mut v.damage {
            d.panels.retain(|p| p.id != panel.id);
        }
    }
    if v.panels.len() < MAX_PANELS {
        let label = l.t("Panel ekle", "Add panel");
        ui.label(label);
        let mut selected = None;
        select_file(
            ui,
            label,
            models,
            &mut selected,
            l.t("Model seç…", "Choose model…"),
        );
        if let Some(path) = selected {
            let id = (1..)
                .map(|i| format!("panel-{i}"))
                .find(|id| !v.panels.iter().any(|p| p.id == *id))
                .unwrap();
            v.panels.push(VehiclePanel::new(id, path));
        }
    }
}

fn instruments(ui: &mut Ui, l: Lang, v: &mut VehicleSpec, models: &[String]) {
    ui.small(l.t(
        "İbreyi sıfırda, direksiyonu düz konumda modelle. Dönüş ekseni ve merkez şasiye göredir.",
        "Model the needle at zero and the wheel centred. Use chassis-space pivots and axes.",
    ));
    let mut controls = v.instruments.clone().unwrap_or_default();
    for (label, slot, travel, angle) in [
        (
            l.t("Direksiyon simidi", "Steering wheel"),
            &mut controls.steering_wheel,
            l.t("Tam sağ / °", "Right lock / °"),
            -540.,
        ),
        (
            l.t("Hız ibresi", "Speedometer"),
            &mut controls.speedometer,
            l.t("Tam ölçek / °", "Sweep / °"),
            -240.,
        ),
    ] {
        ui.push_id(label, |ui| {
            ui.label(label);
            let mut path = slot.as_ref().map(|d| d.model.clone());
            select_file(ui, label, models, &mut path, l.t("Kapalı", "Off"));
            if let Some(model) = path {
                let dial = slot.get_or_insert_with(|| VehicleDial {
                    model: String::new(),
                    axis: [0., 0., 1.],
                    pivot: [0.; 3],
                    angle_deg: angle,
                });
                dial.model = model;
                view::axis(
                    ui,
                    l.t("Merkez / m", "Pivot / m"),
                    &mut dial.pivot,
                    0.0001,
                    false,
                );
                view::axis(
                    ui,
                    l.t("Dönme ekseni", "Axis"),
                    &mut dial.axis,
                    0.001,
                    false,
                );
                field(ui, travel, &mut dial.angle_deg, -3600., 3600., 0.1);
            } else {
                *slot = None;
            }
        });
    }
    if controls.speedometer.is_some() {
        field(
            ui,
            l.t("Son çizgi / m/s", "Full scale / m/s"),
            &mut controls.full_scale_mps,
            0.1,
            1000.,
            0.01,
        );
        ui.weak(format!(
            "{:.1} km/h    ·    {:.1} mph",
            controls.full_scale_mps * 3.6,
            controls.full_scale_mps / 0.44704
        ));
    }
    let mut file = controls.selector.as_ref().map(|s| s.model.clone());
    let name = l.t("Vites işareti", "Gear marker");
    ui.label(name);
    select_file(ui, name, models, &mut file, l.t("Kapalı", "Off"));
    if let Some(model) = file {
        let marker = controls.selector.get_or_insert_with(|| VehicleSelector {
            model: String::new(),
            reverse: [-0.01, 0., 0.],
            neutral: [0.; 3],
            drive: [0.01, 0., 0.],
        });
        marker.model = model;
        view::axis(
            ui,
            l.t("Geri / m", "Reverse / m"),
            &mut marker.reverse,
            0.0001,
            false,
        );
        view::axis(
            ui,
            l.t("Boş / m", "Neutral / m"),
            &mut marker.neutral,
            0.0001,
            false,
        );
        view::axis(
            ui,
            l.t("İleri / m", "Drive / m"),
            &mut marker.drive,
            0.0001,
            false,
        );
    } else {
        controls.selector = None;
    }
    let enabled = controls.models().next().is_some();
    v.instruments = enabled.then_some(controls);
}

fn mechanics(ui: &mut Ui, l: Lang, damage: &mut luma_engine::vehicle::VehicleDamage) {
    let mut enabled = damage.mechanics.is_some();
    if ui
        .checkbox(&mut enabled, l.t("Parça arızaları", "Component failures"))
        .on_hover_text(l.t(
            "Darbe yerine ve sürüş yüküne bağlı arızaları açar. Kapatınca dayanım ayarları silinir.",
            "Enable failures from local impacts and driving load. Turning this off clears resistance settings.",
        ))
        .changed()
    {
        damage.mechanics = enabled.then(Default::default);
    }
    let Some(m) = &mut damage.mechanics else {
        return;
    };
    egui::CollapsingHeader::new(l.t("Darbe dayanımı", "Impact resistance"))
        .id_salt("mechanical-strength")
        .show(ui, |ui| {
            ui.small(l.t(
                "1× standarttır. Değeri artırdıkça parça daha az hasar alır.",
                "1× is standard. Higher values reduce damage.",
            ));
            let wheel_tip = (!damage.wheels)
                .then_some(l.t("Önce teker hasarını aç.", "Enable wheel damage first."));
            let panel_tip = damage.panels.is_empty().then_some(l.t(
                "Önce kopabilir bir panel seç.",
                "Select a breakaway panel first.",
            ));
            for (label, value, tip) in [
                (l.t("Soğutma", "Cooling"), &mut m.cooling, None),
                (l.t("Motor", "Engine"), &mut m.engine, None),
                (l.t("Yağlama", "Lubrication"), &mut m.oil, None),
                (l.t("Şanzıman", "Gearbox"), &mut m.transmission, None),
                (
                    l.t("Süspansiyon", "Suspension"),
                    &mut m.suspension,
                    wheel_tip,
                ),
                (l.t("Frenler", "Brakes"), &mut m.brakes, wheel_tip),
                (l.t("Egzoz", "Exhaust"), &mut m.exhaust, None),
                (
                    l.t("Kilit ve menteşe", "Latch and hinge"),
                    &mut m.hinges,
                    panel_tip,
                ),
            ] {
                let row = ui.horizontal(|ui| {
                    if tip.is_some() {
                        ui.disable();
                    }
                    ui.add_sized(
                        [60., 21.],
                        DragValue::new(value)
                            .speed(0.01)
                            .range(0.1..=5.)
                            .fixed_decimals(2)
                            .suffix(" ×"),
                    );
                    ui.add(egui::Label::new(Text::new(label).size(12.)).wrap());
                });
                if let Some(reason) = tip {
                    row.response
                        .on_hover_text(reason)
                        .on_disabled_hover_text(reason);
                }
            }
            if ui
                .small_button(l.t("Tümünü 1× yap", "Reset all to 1×"))
                .clicked()
            {
                *m = Default::default();
            }
        });
}

fn damage(ui: &mut Ui, l: Lang, v: &mut VehicleSpec) {
    use luma_engine::vehicle::Breakaway;
    let mut on = v.damage.is_some();
    if ui
        .checkbox(&mut on, l.t("Hasar alabilir", "Enable damage"))
        .changed()
    {
        v.damage = on.then(Default::default);
    }
    let Some(d) = v.damage.as_mut() else { return };
    ui.label(
        Text::new(l.t(
            "Darbe, gövdenin temas anındaki hız değişiminden hesaplanır.",
            "Impact uses the change in chassis velocity at contact.",
        ))
        .small()
        .color(MUTED),
    );
    field(
        ui,
        l.t("Alt sınır / m/s", "Threshold / m/s"),
        &mut d.threshold_mps,
        0.5,
        (d.destroy_mps - 0.5).min(100.),
        0.1,
    );
    field(
        ui,
        l.t("Tam hasar / m/s", "Total loss / m/s"),
        &mut d.destroy_mps,
        d.threshold_mps + 0.5,
        200.,
        0.1,
    );
    for (label, value) in [
        (l.t("Duman", "Smoke"), &mut d.smoke_at),
        (l.t("Parça kopması", "Detach"), &mut d.detach_at),
        (l.t("Motor arızası", "Disable engine"), &mut d.disable_at),
    ] {
        let mut pct = *value * 100.;
        if ui
            .add(
                egui::Slider::new(&mut pct, 1.0..=100.)
                    .text(label)
                    .suffix("%"),
            )
            .changed()
        {
            *value = pct / 100.;
        }
    }
    ui.checkbox(
        &mut d.wheels,
        l.t("Teker hasarı ve kopma", "Wheel damage and detachment"),
    )
    .on_hover_text(l.t(
        "Lastik basıncı, jant, rot ayarı ve teker kopmasını birlikte etkiler.",
        "Enables pressure loss, rim damage, toe changes and wheel detachment.",
    ));
    ui.checkbox(
        &mut d.explode,
        l.t("Tam hasarda patlama", "Explode at total loss"),
    );
    mechanics(ui, l, d);
    view::axis(
        ui,
        l.t("Duman kaynağı / m", "Smoke origin / m"),
        &mut d.origin,
        0.01,
        false,
    );
    if v.panels.is_empty() {
        return;
    }
    ui.separator();
    ui.label(l.t("Kopabilir paneller", "Breakaway panels"));
    ui.small(l.t(
        "Kapalı panelin merkezini ve tam boyutunu şasiye göre gir.",
        "Enter the closed panel centre and full extents relative to the chassis.",
    ));
    for panel in &v.panels {
        ui.push_id(&panel.id, |ui| {
            let mut allowed = d.panels.iter().any(|p| p.id == panel.id);
            if ui.checkbox(&mut allowed, &panel.id).changed() {
                if allowed {
                    d.panels.push(Breakaway {
                        id: panel.id.clone(),
                        center: panel.pivot,
                        size: [0.12, 0.85, 0.95],
                    });
                } else {
                    d.panels.retain(|p| p.id != panel.id);
                }
            }
            if let Some(p) = d.panels.iter_mut().find(|p| p.id == panel.id) {
                view::axis(
                    ui,
                    l.t("Merkez / m", "Centre / m"),
                    &mut p.center,
                    0.01,
                    false,
                );
                view::axis(ui, l.t("Boyut / m", "Size / m"), &mut p.size, 0.01, true);
            }
        });
    }
}

#[test]
fn damage_settings_preserve_authored_resistance_and_legacy_opt_out() {
    use luma_engine::vehicle::MechanicalStrength;
    for (l, width) in [(Lang::Tr, 184.), (Lang::En, 292.)] {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        ctx.memory_mut(|m| m.set_everything_is_visible(true));
        for original in [
            None,
            Some(MechanicalStrength {
                cooling: 0.1,
                exhaust: 5.,
                oil: 0.62137,
                ..Default::default()
            }),
        ] {
            let mut setting = luma_engine::vehicle::VehicleDamage {
                mechanics: original.clone(),
                ..Default::default()
            };
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(width, 620.),
                )),
                ..Default::default()
            };
            let frame = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        mechanics(ui, l, &mut setting);
                        assert!(ui.min_rect().width() <= width + 1.);
                    });
            });
            let has_fields = frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == l.t("Yağlama", "Lubrication")));
            assert_eq!(has_fields, original.is_some());
            assert_eq!(setting.mechanics, original);
        }
    }
}
