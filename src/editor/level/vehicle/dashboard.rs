//! Live contact measurements, controls and viewport markers.
use super::*;
use luma_engine::actions::Bindings;
use luma_engine::vehicle::{DamageState, WheelState};

/// An explicitly deleted action must stay unbound. Only old manifests
/// without an input field have implicit keys.
pub(super) fn shortcut(map: Option<&Bindings>, action: &str, fallback: &str) -> String {
    let Some(map) = map else {
        return fallback.into();
    };
    let Some(list) = map.get(action) else {
        return "—".into();
    };
    let pad_only = list.iter().all(|b| b.source.starts_with("Pad"));
    let mut text = String::new();
    for binding in list {
        let code = binding.source.as_str();
        if !pad_only && code.starts_with("Pad") {
            continue;
        }
        if !text.is_empty() {
            text.push('/');
        }
        text.push_str(match code {
            "ArrowLeft" => "←",
            "ArrowRight" => "→",
            "ArrowUp" => "↑",
            "ArrowDown" => "↓",
            "PadLeftTrigger" => "LT",
            "PadRightTrigger" => "RT",
            "PadLeftX" => "LS X",
            "PadRightX" => "RS X",
            _ => code
                .strip_prefix("Key")
                .or_else(|| code.strip_prefix("Digit"))
                .unwrap_or(code),
        });
    }
    text
}

fn wheel_condition(ui: &mut Ui, l: Lang, w: &WheelState) {
    let metrics = [
        (
            l.t("Basınç", "Pressure"),
            format!("{:.0}%", w.pressure * 100.),
            w.pressure < 1.,
            l.t(
                "Başlangıç basıncının kalan yüzdesi",
                "Remaining pressure relative to the intact tire",
            ),
        ),
        (
            l.t("Jant hasarı", "Rim damage"),
            format!("{:.0}%", w.rim_damage * 100.),
            w.rim_damage > 0.,
            l.t("Sağlam jantta %0", "An undamaged rim reads 0%"),
        ),
        (
            l.t("Rot sapması", "Toe offset"),
            format!("{:+.1}°", w.toe_offset.to_degrees()),
            w.toe_offset != 0.,
            l.t(
                "Direksiyon komutuna eklenen açı. Eksi sola, artı sağa.",
                "Angle added to steering. Negative is left, positive is right.",
            ),
        ),
    ];
    egui::Frame::new()
        .fill(FIELD)
        .inner_margin(6)
        .corner_radius(4)
        .show(ui, |ui| {
            let label = |i: usize| Text::new(metrics[i].0).color(MUTED).size(11.5);
            let value = |i: usize| {
                Text::new(&metrics[i].1)
                    .font(bold(14.))
                    .color(if metrics[i].2 { WARM } else { TEXT })
            };
            if ui.available_width() >= 222. {
                ui.columns(3, |columns| {
                    for (i, col) in columns.iter_mut().enumerate() {
                        col.label(label(i)).on_hover_text(metrics[i].3);
                        col.label(value(i)).on_hover_text(metrics[i].3);
                    }
                });
            } else {
                egui::Grid::new("wheel-condition")
                    .num_columns(2)
                    .min_col_width(0.)
                    .show(ui, |ui| {
                        for i in 0..metrics.len() {
                            ui.label(label(i)).on_hover_text(metrics[i].3);
                            ui.label(value(i)).on_hover_text(metrics[i].3);
                            ui.end_row();
                        }
                    });
            }
        });
}

fn loss(value: f64) -> Text {
    let label = if value > 0. && value < 0.01 {
        "<1%".to_owned()
    } else {
        format!("{:.0}%", 100. * value)
    };
    Text::new(label)
        .font(bold(12.))
        .color(if value > 0. { WARM } else { MUTED })
}

fn failure_row(ui: &mut Ui, name: &str, a: Text, b: Text) {
    ui.columns(3, |cols| {
        cols[0]
            .add(egui::Label::new(Text::new(name).size(12.)).truncate())
            .on_hover_text(name);
        cols[1].label(a);
        cols[2].label(b);
    });
}

fn systems(ui: &mut Ui, l: Lang, v: &VehicleSpec, d: &DamageState) {
    let Some(s) = &d.systems else { return };
    ui.horizontal_wrapped(|ui| {
        let hot = s.temperature_c >= 108.;
        ui.label(
            Text::new(format!("{:.0} °C", s.temperature_c))
                .font(bold(14.))
                .color(if hot { WARM } else { TEXT }),
        )
        .on_hover_text(l.t("Soğutma suyu sıcaklığı", "Coolant temperature"));
        ui.label(
            Text::new(format!("{} {:.0}%", l.t("Güç", "Power"), 100. * s.power))
                .font(bold(14.))
                .color(if s.power < 1. { WARM } else { TEXT }),
        )
        .on_hover_text(l.t("Kullanılabilir motor gücü", "Available engine power"));
        if hot {
            ui.colored_label(WARM, l.t("Hararet", "Overheating"));
        }
    });
    egui::CollapsingHeader::new(l.t("Mekanik sistemler", "Mechanical systems"))
        .id_salt("mechanical-systems")
        .show(ui, |ui| {
            ui.small(l.t("Hasar · %0 = sağlam", "Damage · 0% = intact"));
            for (label, value) in [
                (l.t("Soğutma", "Cooling"), s.cooling),
                (l.t("Motor", "Engine"), s.engine),
                (l.t("Yağlama", "Lubrication"), s.oil),
                (l.t("Şanzıman", "Gearbox"), s.transmission),
                (l.t("Egzoz", "Exhaust"), s.exhaust),
            ] {
                ui.horizontal(|ui| {
                    let width = ui.available_width();
                    ui.add_sized(
                        [69., 16.],
                        egui::Label::new(Text::new(label).size(12.)).truncate(),
                    );
                    ui.add(
                        egui::ProgressBar::new(value as f32)
                            .desired_width((width - 116.).max(14.))
                            .corner_radius(0)
                            .desired_height(4.)
                            .fill(WARM),
                    );
                    ui.label(loss(value));
                });
            }
            let heading = |name| Text::new(name).size(11.5).color(MUTED);
            ui.separator();
            failure_row(
                ui,
                l.t("Teker", "Wheel"),
                heading(l.t("Süsp.", "Susp.")),
                heading(l.t("Fren", "Brake")),
            );
            for (i, (&shock, &brake)) in s.suspension.iter().zip(&s.brakes).enumerate() {
                let suffix = if d.detached_wheels.contains(&i) {
                    " ×"
                } else {
                    ""
                };
                failure_row(
                    ui,
                    &format!("{:02}{suffix}", i + 1),
                    loss(shock),
                    loss(brake),
                );
            }
            let mut show_header = true;
            for (p, (&latch, &hinge)) in v.panels.iter().zip(s.latches.iter().zip(&s.hinges)) {
                if p.angle_deg == 0. && latch == 0. && hinge == 0. {
                    continue;
                }
                if show_header {
                    show_header = false;
                    ui.separator();
                    failure_row(
                        ui,
                        l.t("Panel", "Panel"),
                        heading(l.t("Kilit", "Latch")),
                        heading(l.t("Menteşe", "Hinge")),
                    );
                }
                if d.detached_panels.contains(&p.id) {
                    failure_row(ui, &format!("× {}", p.id), loss(latch), loss(hinge));
                } else {
                    failure_row(ui, &p.id, loss(latch), loss(hinge));
                }
            }
        });
}

impl Preview {
    fn damage_panel(&mut self, ui: &mut Ui, l: Lang) {
        let Some(d) = self.state.as_ref().and_then(|s| s.damage.as_ref()) else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(
                Text::new(format!(
                    "{}   {:.0}%",
                    l.t("Mekanik hasar", "Mechanical damage"),
                    d.amount * 100.
                ))
                .color(if d.smoking || d.disabled { WARM } else { MUTED }),
            )
            .on_hover_text(l.t(
                "Hafif sürtme ve ezilmeler sürüşü etkilemeden iz bırakabilir.",
                "A scrape or a dent can leave a mark without affecting handling.",
            ));
            if d.exploded {
                ui.colored_label(WARM, l.t("Ağır hasar", "Wrecked"));
            } else if d.disabled {
                ui.colored_label(WARM, l.t("Motor durdu", "Disabled"));
            } else if d.smoking {
                ui.colored_label(WARM, l.t("Duman", "Smoking"));
            }
            if d.hits > 0 {
                ui.monospace(format!("Δv {:.1} m/s", d.last_impact_mps));
            }
        });
        if d.hits > 0 {
            let detached = d.detached_panels.len() + d.detached_wheels.len();
            ui.small(format!(
                "{} {}   ·   {} {}",
                d.hits,
                l.t("darbe", "hits"),
                detached,
                l.t("kopan parça", "parts lost")
            ));
        }
        let count = self.body_marks.iter().flatten().count();
        if count == 0 {
            return;
        }
        let title = l.t("Gövde izleri", "Body marks");
        if count > 2 {
            ui.label(Text::new(format!("{title}   {count}/{MAX_BODY_MARKS}")).color(MUTED));
        }
        // Keep the usual short row for an isolated impact. Numbering makes
        // identical dents distinct in the existing scrollable Details pane.
        ui.horizontal_wrapped(|ui| {
            if count <= 2 {
                ui.label(Text::new(title).color(MUTED));
            }
            for (slot, mark) in self.body_marks.into_iter().flatten().enumerate() {
                let side = match mark.zone {
                    ImpactZone::Left => l.t("Sol", "Left"),
                    ImpactZone::Right => l.t("Sağ", "Right"),
                    ImpactZone::Top => l.t("Üst", "Top"),
                    ImpactZone::Front => l.t("Ön", "Front"),
                    ImpactZone::Rear => l.t("Arka", "Rear"),
                    ImpactZone::Bottom => l.t("Alt", "Bottom"),
                };
                let metric = if mark.scratch_m > 0. {
                    let length = format!("{:.2}", mark.scratch_m);
                    let length = if l == Lang::Tr {
                        length.replace('.', ",")
                    } else {
                        length
                    };
                    format!("{} {length} m", l.t("Çizik", "Scratch"))
                } else {
                    format!("{} {:.0}%", l.t("Göçük", "Dent"), mark.dent * 100.)
                };
                let text = Text::new(if count > 2 {
                    format!("{:02}   {side} · {metric}", slot + 1)
                } else {
                    format!("{side} · {metric}")
                })
                .color(WARM);
                if ui
                    .add(egui::Button::new(text).selected(self.mark_focus == Some(mark)))
                    .on_hover_text(l.t(
                        "İzi yakından incele. Sürükleyerek bak, Ortala ile geri dön.",
                        "Inspect this mark. Drag to orbit, Center to restore the exterior view.",
                    ))
                    .clicked()
                {
                    self.inspect_mark(mark);
                }
            }
        });
        if self.has_loads && self.mark_focus.is_some() {
            ui.checkbox(
                &mut self.hide_loads,
                l.t("Hareketli yükleri gizle", "Hide dynamic props"),
            )
            .on_hover_text(l.t(
                "Yalnızca bu inceleme kamerasında gizler. Temas sürer.",
                "Only in the inspection camera. Contacts stay active.",
            ));
        }
    }

    // Keep the usual picker in Studio, authoring and damage-free projects.
    // During a drive, annotate that same choice rather than changing the
    // camera or selected wheel in response to a hit.
    fn live_picker(&mut self, ui: &mut Ui, l: Lang, n: usize) {
        let Some(Telemetry {
            wheels,
            damage: Some(d),
            ..
        }) = self.state.as_ref().filter(|t| t.wheels.len() == n)
        else {
            return self.picker(ui, n);
        };
        let detached = &d.detached_wheels;
        self.wheel = self.wheel.min(n - 1);
        ui.horizontal_wrapped(|ui| {
            ui.label(Text::new(l.t("Teker", "Wheel")).color(MUTED));
            for (i, w) in wheels.iter().enumerate() {
                let (mark, tip) = if detached.contains(&i) {
                    (" ×", l.t("Teker koptu", "Wheel detached"))
                } else if w.pressure <= 0. {
                    (" !", l.t("Lastik patladı", "Flat tire"))
                } else if w.pressure < 1. || w.rim_damage > 0. || w.toe_offset != 0. {
                    (" !", l.t("Hasarlı teker", "Damaged wheel"))
                } else if d.systems.as_ref().is_some_and(|s| {
                    s.suspension.get(i).is_some_and(|&x| x > 0.)
                        || s.brakes.get(i).is_some_and(|&x| x > 0.)
                }) {
                    (
                        " !",
                        l.t("Süspansiyon veya fren hasarı", "Suspension or brake damage"),
                    )
                } else {
                    ("", l.t("Sağlam teker", "Intact wheel"))
                };
                let label = Text::new(format!("{:02}{mark}", i + 1));
                ui.selectable_value(
                    &mut self.wheel,
                    i,
                    if mark.is_empty() {
                        label
                    } else {
                        label.color(WARM)
                    },
                )
                .on_hover_text(tip);
            }
        });
        if detached.contains(&self.wheel) {
            ui.colored_label(WARM, l.t("Teker koptu", "Wheel detached"));
        } else {
            wheel_condition(ui, l, &wheels[self.wheel]);
        }
    }

    pub fn dashboard(&mut self, ui: &mut Ui, l: Lang, doc: &Document) {
        if self.studio.is_some() {
            return self.studio_panel(ui, l, doc);
        }
        let Some(id) = self.driver else { return };
        let node = &doc.nodes[id.get() as usize - 1];
        let Some(v) = &node.vehicle else { return };
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(GREEN, "●");
            ui.label(
                Text::new(if node.name.is_empty() {
                    &node.id
                } else {
                    &node.name
                })
                .font(bold(14.)),
            );
            ui.label(Text::new(l.t("Fizik 120 Hz", "Physics 120 Hz")).color(MUTED))
                .on_hover_text(l.t(
                    "Saniyedeki fizik adımı. Kare hızı alt çubukta.",
                    "Simulation steps per second. See the bottom bar for the frame rate.",
                ));
        });
        ui.horizontal_wrapped(|ui| {
            if doc
                .nodes
                .iter()
                .filter(|n| n.vehicle.is_some())
                .nth(1)
                .is_some()
            {
                self.next |= ui
                    .button(l.t("Araç", "Switch"))
                    .on_hover_text(l.t("Sonraki araca geç", "Switch to the next vehicle"))
                    .clicked();
            }
            self.reset |= ui
                .button(l.t("Aracı sıfırla", "Reset car"))
                .on_hover_text(l.t(
                    "Aracı başlangıca getir ve hasarı temizle",
                    "Return to the start and clear damage",
                ))
                .clicked();
            let labels = [
                l.t("Takip", "Chase"),
                l.t("Kaput", "Hood"),
                l.t("Yukarıdan", "Overhead"),
                l.t("Teker", "Wheel"),
                l.t("Dış çekim", "Exterior"),
                l.t("Sürücü", "Driver"),
            ];
            let count = if v
                .instruments
                .as_ref()
                .is_some_and(|i| i.steering_wheel.is_some())
            {
                6
            } else {
                5
            };
            let before = self.camera;
            ComboBox::from_id_salt("inspector-view")
                .width(114.)
                .selected_text(labels[self.camera as usize])
                .show_ui(ui, |ui| {
                    ui.label(Text::new(l.t("Kamera", "Camera")).color(MUTED));
                    for (i, label) in labels[..count].iter().enumerate() {
                        ui.selectable_value(&mut self.camera, i as u8, *label);
                    }
                });
            let center = ui
                .small_button(l.t("Ortala", "Center"))
                .on_hover_text(l.t(
                    "Bakışı ve yakınlığı sıfırla. Aracı sürmeye devam et.",
                    "Reset the view and zoom while driving.",
                ))
                .clicked();
            if before != self.camera || center {
                self.center_view();
                self.last_view = None;
            }
            if self.camera == 3
                && let Some(w) = v.wheels.get(self.wheel)
                && ui
                    .small_button(l.t("Yandan", "Side view"))
                    .on_hover_text(l.t(
                        "Seçili lastiği ve jantı yandan incele",
                        "Inspect the selected tyre and rim from the side",
                    ))
                    .clicked()
            {
                self.wheel_side_view(w);
            }
        });
        ui.label(
            Text::new(format!(
                "{} {}   {} {}   {} {}   {} {}",
                shortcut(self.mapped.as_ref(), "throttle", "W/S"),
                l.t("gaz", "gas"),
                shortcut(self.mapped.as_ref(), "steer", "A/D"),
                l.t("yön", "steer"),
                shortcut(self.mapped.as_ref(), "brake", "←"),
                l.t("fren", "brake"),
                shortcut(self.mapped.as_ref(), "handbrake", "→"),
                l.t("el freni", "handbrake")
            ))
            .color(MUTED)
            .size(12.),
        );
        ui.label(
            Text::new(l.t(
                "Sol sürükle · bakış     Kaydır · yakınlık",
                "Left drag to look     Scroll to zoom",
            ))
            .color(MUTED)
            .size(12.),
        );
        ui.checkbox(
            &mut self.contacts,
            l.t("Teker temaslarını göster", "Show wheel contacts"),
        );
        if !v.transmission.automatic {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.gear, -1, "R");
                ui.selectable_value(&mut self.gear, 0, "N");
                for i in 1..=v.transmission.ratios.len() as i8 {
                    ui.selectable_value(&mut self.gear, i, i.to_string());
                }
            });
            ui.add(egui::Slider::new(&mut self.clutch, 0.0..=1.).text(l.t("Debriyaj", "Clutch")));
        }
        if v.panels.iter().any(|p| p.angle_deg != 0.) {
            ui.push_id(("panels", id.get()), |ui| {
                ui.collapsing(l.t("Gövde panelleri", "Body panels"), |ui| {
                    self.panels.entry(id.get()).or_default().draw(
                        ui,
                        l,
                        v,
                        stage::BodyView::Complete,
                    );
                });
            });
        }
        self.damage_panel(ui, l);
        if let Some(damage) = self.state.as_ref().and_then(|state| state.damage.as_ref()) {
            systems(ui, l, v, damage);
        }
        self.live_picker(ui, l, v.wheels.len());
        self.measure.controls(ui, l, &v.wheels[self.wheel]);
        if self.camera == 3 {
            ui.label(
                Text::new(l.t(
                    "Teker numarasıyla kamerayı değiştir",
                    "Pick a wheel to move the camera",
                ))
                .color(MUTED)
                .size(12.),
            );
        }
        let Some(t) = &self.state else { return };
        let Some(w) = t.wheels.get(self.wheel) else {
            return;
        };
        let gear = match t.gear {
            -1 => "R".into(),
            0 => "N".into(),
            n => format!("{}{n}", if v.transmission.automatic { "D" } else { "M" }),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(Text::new(format!("{:03.0} km/h", t.speed.abs() * 3.6)).font(bold(19.)));
            ui.label(
                Text::new(gear)
                    .font(bold(16.))
                    .color(if t.shifting { WARM } else { BLUE }),
            );
            ui.monospace(format!("{:.0} rpm", t.rpm));
        });
        ui.add(
            egui::ProgressBar::new((t.rpm / v.engine.max_rpm) as f32)
                .fill(if t.rpm > v.transmission.up_rpm {
                    WARM
                } else {
                    BLUE
                })
                .desired_height(4.),
        );
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 68.), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 4, FIELD);
        let col = rect.width() / t.wheels.len() as f32;
        for (i, ws) in t.wheels.iter().enumerate() {
            let load = (ws.load / (v.mass * 9.81 / t.wheels.len() as f64 * 2.)) as f32;
            let tint = if !ws.contact {
                MUTED
            } else if ws.abs || ws.traction_control {
                WARM
            } else {
                GREEN
            };
            let x = rect.left() + col * (i as f32 + 0.5);
            let base = rect.bottom() - 22.;
            let width = (col * 0.44).min(27.);
            let at = pos2(x - width / 2., base - 38.);
            p.rect_filled(egui::Rect::from_min_size(at, vec2(width, 38.)), 2, LINE);
            p.rect_filled(
                egui::Rect::from_min_max(
                    pos2(at.x, base - load.clamp(0., 1.) * 38.),
                    pos2(at.x + width, base),
                ),
                2,
                tint,
            );
            p.text(
                pos2(x, base + 11.),
                egui::Align2::CENTER_CENTER,
                format!("{}", i + 1),
                bold(11.),
                if i == self.wheel { BLUE } else { TEXT },
            );
        }
        // A detached wheel can still be selected to inspect the empty hub.
        // It has no tire forces and should not be reported as airborne.
        if t.damage
            .as_ref()
            .is_some_and(|d| d.detached_wheels.contains(&self.wheel))
        {
            return;
        }
        ui.horizontal(|ui| {
            ui.colored_label(
                if w.contact { GREEN } else { WARM },
                if w.contact {
                    l.t("Temas", "Contact")
                } else {
                    l.t("Havada", "Airborne")
                },
            );
            if w.abs {
                ui.colored_label(WARM, "ABS");
            }
            if w.traction_control {
                ui.colored_label(WARM, "TC");
            }
        });
        friction(ui, l, w);
        egui::Grid::new("tire-data").num_columns(2).show(ui, |ui| {
            for (label, value) in [
                (l.t("Yük", "Load"), format!("{:.1} N", w.load)),
                (
                    l.t("Sıkışma", "Travel"),
                    format!("{:+.1} mm", w.compression * 1000.),
                ),
                (l.t("Tutunma", "Friction"), format!("{:.3}", w.grip)),
                (l.t("Kayma", "Slip"), format!("{:+.2} %", w.slip * 100.)),
                (
                    l.t("Kayma açısı", "Slip angle"),
                    format!("{:+.1}°", w.slip_angle.to_degrees()),
                ),
                (
                    l.t("Boyuna", "Longitudinal"),
                    format!("{:+.1} N", w.longitudinal),
                ),
                (l.t("Yanal", "Lateral"), format!("{:+.1} N", w.lateral)),
                (l.t("Tahrik", "Drive"), format!("{:+.1} Nm", w.drive_torque)),
                (l.t("Fren", "Brake"), format!("{:.1} Nm", w.brake_torque)),
                (
                    l.t("Direksiyon", "Steering"),
                    format!("{:+.1}°", w.steer.to_degrees()),
                ),
                (
                    l.t("Teker hızı", "Wheel speed"),
                    format!("{:.1} rpm", w.angular_speed * 60. / std::f64::consts::TAU),
                ),
            ] {
                ui.label(Text::new(label).color(MUTED));
                ui.monospace(value);
                ui.end_row();
            }
        });
    }
}

impl Level {
    /// Draw in viewport coordinates so editor aids never enter game or MCP frames.
    pub(in crate::editor) fn wheel_overlay(
        &self,
        ui: &Ui,
        view: egui::Rect,
        tools: &crate::editor::tools::Tools,
        l: Lang,
    ) {
        if !self.live_vehicle() {
            return;
        }
        self.ride.measure.draw(ui, l, view, tools);
        if !self.ride.contacts {
            return;
        }
        let Some(t) = self.ride.state.as_ref() else {
            return;
        };
        let Some(id) = self.ride.driver else { return };
        let Some(v) = &self.current.doc.nodes[id.get() as usize - 1].vehicle else {
            return;
        };
        let reference = v.mass * 9.81 / t.wheels.len() as f64;
        let p = ui.painter().with_clip_rect(view);
        for (i, w) in t.wheels.iter().enumerate() {
            let Some(center) = tools.project(view, w.center) else {
                continue;
            };
            let color = if !w.contact {
                MUTED
            } else if w.abs || w.traction_control {
                WARM
            } else {
                GREEN
            };
            let selected = i == self.ride.wheel;
            if w.contact
                && let Some(point) = tools.project(view, w.point)
            {
                let lift = (w.load / reference).min(3.) * v.wheels[i].radius;
                let end = std::array::from_fn(|k| w.point[k] + w.normal[k] * lift);
                p.line_segment([center, point], Stroke::new(4., FIELD));
                p.line_segment([center, point], Stroke::new(1., MUTED));
                if let Some(top) = tools.project(view, end) {
                    p.line_segment(
                        [point, top],
                        Stroke::new(if selected { 3. } else { 2. }, color),
                    );
                }
                p.circle_filled(point, 5., FIELD);
                p.circle_filled(point, 3., color);
            }
            let half = vec2(12., 10.);
            let r = egui::Rect::from_min_max(center - half, center + half);
            p.rect_filled(r, 5, if selected { BLUE } else { PANEL });
            p.text(
                center,
                egui::Align2::CENTER_CENTER,
                format!("{:02}", i + 1),
                bold(11.),
                if selected { FIELD } else { color },
            );
        }
    }
}

fn friction(ui: &mut Ui, l: Lang, w: &WheelState) {
    let cap = w.grip * w.load;
    let fraction = if cap > 0. {
        w.longitudinal.hypot(w.lateral) / cap
    } else {
        0.
    };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 76.), egui::Sense::hover());
    let p = ui.painter();
    let axis = r.left_center() + vec2(40., 0.);
    let c = if !w.contact || cap == 0. {
        MUTED
    } else if fraction > 0.92 {
        WARM
    } else {
        GREEN
    };
    p.rect_filled(r, 4, FIELD);
    p.circle_stroke(axis, 29., Stroke::new(1., MUTED));
    for delta in [vec2(29., 0.), vec2(0., 29.)] {
        p.line_segment([axis - delta, axis + delta], Stroke::new(1., LINE));
    }
    if cap > 0. {
        let tip = axis + vec2((w.lateral / cap) as f32, (-w.longitudinal / cap) as f32) * 29.;
        p.line_segment([axis, tip], Stroke::new(2., c));
        p.circle_filled(tip, 3., c);
    }
    let align = egui::Align2::LEFT_CENTER;
    let label = axis + vec2(43., 0.);
    p.text(
        label - vec2(0., 11.),
        align,
        l.t("Tutuş kullanımı", "Grip usage"),
        bold(12.),
        MUTED,
    );
    let text = if cap > 0. {
        format!("{:.0} %", fraction * 100.)
    } else {
        "—".into()
    };
    p.text(label + vec2(0., 10.), align, text, bold(17.), c);
}

#[test]
fn live_wheel_picker_tracks_damage_without_changing_camera_or_selection() {
    for (l, width) in [(Lang::Tr, 184.), (Lang::En, 292.)] {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        let mut t = Telemetry {
            damage: Some(Default::default()),
            wheels: vec![WheelState::default(); 4],
            ..Default::default()
        };
        t.wheels[1].pressure = 0.;
        t.wheels[1].rim_damage = 0.65;
        t.wheels[1].toe_offset = -3.5_f64.to_radians();
        t.damage.as_mut().unwrap().detached_wheels.push(2);
        let mut preview = Preview {
            state: Some(t),
            camera: 3,
            wheel: 1,
            ..Default::default()
        };
        let draw = |preview: &mut Preview| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(width, 400.),
                )),
                ..Default::default()
            };
            let frame = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        preview.live_picker(ui, l, 4);
                        assert!(ui.min_rect().width() <= width + 1.);
                    });
            });
            frame
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let _ = draw(&mut preview); // Warm up the narrow grid's column widths.
        let labels = draw(&mut preview);
        for label in [
            "02 !",
            "03 ×",
            "0%",
            "65%",
            "-3.5°",
            l.t("Basınç", "Pressure"),
        ] {
            assert!(labels.iter().any(|s| s == label), "{label}: {labels:?}");
        }
        assert_eq!((preview.camera, preview.wheel), (3, 1));
        preview.wheel = 2;
        let labels = draw(&mut preview);
        assert!(
            labels
                .iter()
                .any(|s| s == l.t("Teker koptu", "Wheel detached"))
        );
        assert!(!labels.iter().any(|s| s == l.t("Basınç", "Pressure")));
    }
}

#[test]
fn driving_hints_follow_custom_keys_and_pad_only_bindings() {
    let map: Bindings = serde_json::from_str(
        r#"{
        "throttle":[{"source":"KeyI"},{"source":"KeyK","scale":-1},{"source":"PadRightTrigger"}],
        "steer":[{"source":"PadLeftX"}],
        "brake":[{"source":"ArrowDown"}]
    }"#,
    )
    .unwrap();
    luma_engine::actions::validate(&map).unwrap();
    assert_eq!(shortcut(Some(&map), "throttle", "W/S"), "I/K");
    assert_eq!(shortcut(Some(&map), "steer", "A/D"), "LS X");
    assert_eq!(shortcut(Some(&map), "brake", "←"), "↓");
    assert_eq!(shortcut(Some(&map), "handbrake", "→"), "—");
    assert_eq!(shortcut(None, "handbrake", "→"), "→");
    assert_eq!(shortcut(Some(&Bindings::new()), "steer", "A/D"), "—");
}

#[test]
fn body_marks_do_not_move_the_camera_until_clicked() {
    let scratch = BodyMark {
        zone: ImpactZone::Left,
        position: [-0.91, 0.06, 0.],
        scratch_m: 1.2,
        dent: 0.,
    };
    let roof = BodyMark {
        zone: ImpactZone::Top,
        position: [0., 0.65, -0.3],
        scratch_m: 0.,
        dent: 0.72,
    };
    for (lang, width) in [(Lang::Tr, 184.), (Lang::En, 292.)] {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        let mut preview = Preview {
            state: Some(Telemetry {
                damage: Some(Default::default()),
                ..Default::default()
            }),
            camera: 3,
            wheel: 2,
            ..Default::default()
        };
        preview.body_marks[..2].copy_from_slice(&[Some(scratch), Some(roof)]);
        let draw = |preview: &mut Preview, events| {
            let input = egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(width, 580.),
                )),
                ..Default::default()
            };
            let frame = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        preview.damage_panel(ui, lang);
                        assert!(ui.min_rect().width() <= width + 1.);
                    });
            });
            frame
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => {
                        Some((t.galley.text().to_owned(), t.pos + vec2(4., 7.)))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let click = |preview: &mut Preview, pos| {
            for pressed in [true, false] {
                draw(
                    preview,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        let labels = draw(&mut preview, vec![]);
        assert_eq!((preview.camera, preview.wheel), (3, 2));
        assert!(
            labels
                .iter()
                .any(|(text, _)| text == lang.t("Mekanik hasar   0%", "Mechanical damage   0%"))
        );
        let spec = VehicleSpec::default();
        for (mark, label) in [
            (
                scratch,
                lang.t("Sol · Çizik 1,20 m", "Left · Scratch 1.20 m"),
            ),
            (roof, lang.t("Üst · Göçük 72%", "Top · Dent 72%")),
        ] {
            let pos = labels
                .iter()
                .find(|(text, _)| text == label)
                .unwrap_or_else(|| panic!("{label} in {labels:?}"))
                .1;
            click(&mut preview, pos);
            assert_eq!(preview.mark_focus, Some(mark));
            assert_eq!((preview.camera, preview.wheel), (4, 2));
            let (eye, aim) = preview.mark_view(mark, &spec);
            assert_eq!(aim, mark.position.map(f64::from));
            if mark.zone == ImpactZone::Left {
                assert!(eye[0] < aim[0]);
            } else {
                assert!(eye[1] > aim[1] + 1.);
            }
            preview.orbit += 0.3;
            assert_ne!(eye, preview.mark_view(mark, &spec).0);
            preview.center_view();
            assert!(preview.mark_focus.is_none());
        }
        preview.body_marks = std::array::from_fn(|i| {
            Some(BodyMark {
                position: [-0.91, 0.06, -1.65 + i as f32 * 0.3],
                ..scratch
            })
        });
        preview.has_loads = true;
        preview.inspect_mark(preview.body_marks[0].unwrap());
        preview.hide_loads = true;
        let labels = draw(&mut preview, vec![]);
        for (i, mark) in preview.body_marks.into_iter().flatten().enumerate() {
            let label = format!(
                "{:02}   {}",
                i + 1,
                lang.t("Sol · Çizik 1,20 m", "Left · Scratch 1.20 m")
            );
            let pos = labels
                .iter()
                .find(|(text, _)| text == &label)
                .unwrap_or_else(|| panic!("{label} in {labels:?}"))
                .1;
            click(&mut preview, pos);
            assert_eq!(preview.mark_focus, Some(mark));
            assert!(preview.hide_loads);
        }
        preview.center_view();
        assert!(!preview.hide_loads);
    }
}

#[test]
fn damage_systems_fit_narrow_details_in_both_languages() {
    use luma_engine::vehicle::{DamageSystems, VehiclePanel};
    let mut v = VehicleSpec::default();
    let mut door = VehiclePanel::new("a-very-long-left-door-identifier", "door.glb");
    door.angle_deg = 72.;
    v.panels.push(door);
    let damage = DamageState {
        systems: Some(DamageSystems {
            power: 0.67,
            temperature_c: 111.,
            cooling: 0.78,
            engine: 0.33,
            oil: 0.02,
            transmission: 0.25,
            exhaust: 0.12,
            suspension: vec![0.12, 0., 0., 0.],
            brakes: vec![0., 0., 0.93, 0.],
            latches: vec![1.],
            hinges: vec![0.44],
        }),
        ..Default::default()
    };
    for (l, width) in [(Lang::Tr, 184.), (Lang::En, 292.)] {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        ctx.memory_mut(|m| m.set_everything_is_visible(true));
        let labels = |damage: &DamageState| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(width, 720.),
                )),
                ..Default::default()
            };
            let frame = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        systems(ui, l, &v, damage);
                        assert!(ui.min_rect().width() <= width + 1.);
                    });
            });
            frame
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let legacy = labels(&DamageState::default());
        assert!(!legacy.iter().any(|s| s.contains("°C")));
        let labels = labels(&damage);
        for label in [
            "111 °C",
            l.t("Güç 67%", "Power 67%"),
            l.t("Hararet", "Overheating"),
            "78%",
            "33%",
            "2%",
            "25%",
            "12%",
            "93%",
            "100%",
            "44%",
        ] {
            assert!(labels.iter().any(|s| s == label), "{label} in {labels:?}");
        }
    }
}
