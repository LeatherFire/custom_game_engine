use super::*;
use crate::editor::theme::*;
use egui::{Color32, ComboBox, DragValue, RichText, Ui, vec2};
use luma_engine::document::scatter::{MAX_VARIANTS, MAX_ZONES, Pattern};

fn mesh_name(mesh: &Mesh, l: Lang) -> &str {
    match mesh {
        Mesh::Box => l.t("Kutu", "Box"),
        Mesh::Sphere => l.t("Küre", "Sphere"),
        Mesh::Model(p) => p.rsplit('/').next().unwrap_or(p),
        Mesh::Ground => l.t("Zemin", "Ground"),
    }
}
fn field(
    ui: &mut Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [86., 20.],
            DragValue::new(value)
                .speed(step)
                .range(range)
                .max_decimals(3),
        );
        ui.label(label);
    });
}
fn vector(ui: &mut Ui, v: &mut [f64; 2]) {
    ui.horizontal(|ui| {
        for (n, x) in ["X ", "Z "].into_iter().zip(v) {
            ui.add_sized(
                [94., 21.],
                DragValue::new(x)
                    .speed(0.05)
                    .range(-100000.0..=100000.)
                    .prefix(n),
            );
        }
    });
}
fn pick(ui: &mut Ui, active: &mut Option<PointEdit>, label: &str, what: PointEdit) {
    if ui.selectable_label(*active == Some(what), label).clicked() {
        *active = if *active == Some(what) {
            None
        } else {
            Some(what)
        };
    }
}

impl Tool {
    fn parameters(&mut self, ui: &mut Ui, l: Lang, doc: &Document, models: &[String]) {
        let r = &mut self.rule;
        ui.horizontal(|ui| {
            let before = r.pattern;
            ui.selectable_value(&mut r.pattern, Pattern::Area, l.t("Alan", "Area"));
            ui.selectable_value(&mut r.pattern, Pattern::Line, l.t("Çizgi", "Line"));
            if before != r.pattern {
                let line = r.pattern == Pattern::Line;
                r.jitter = if line { 0. } else { 0.6 };
                r.random_yaw_deg = if line { 0. } else { 180. };
            }
            ui.separator();
            ui.label(l.t("Tohum", "Seed"));
            ui.add(DragValue::new(&mut r.seed).speed(1));
            if ui
                .small_button("+1")
                .on_hover_text(l.t("Sonraki tohum", "Next seed"))
                .clicked()
            {
                r.seed = r.seed.wrapping_add(1)
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.small(l.t("3B görünümden seç", "Pick from viewport"));
            pick(
                ui,
                &mut self.pick,
                l.t("Başlangıç", "Start"),
                PointEdit::Start,
            );
            pick(ui, &mut self.pick, l.t("Bitiş", "End"), PointEdit::End);
            if r.zones.len() < MAX_ZONES {
                pick(ui, &mut self.pick, l.t("Engel", "Exclude"), PointEdit::Zone);
            }
        });
        if self.pick.is_some() {
            ui.colored_label(
                WARM,
                l.t(
                    "Görünümde bir noktaya tıkla. Esc ile vazgeç.",
                    "Click a point in the viewport. Esc cancels.",
                ),
            );
        }
        super::super::view::axis(
            ui,
            l.t("Başlangıç / m", "Start / m"),
            &mut self.anchor.position,
            0.05,
            false,
        );
        ui.horizontal_wrapped(|ui| {
            vector(ui, &mut r.extent);
            ui.label(l.t("Uzanım / m", "Span / m"));
        });
        field(
            ui,
            l.t("En az aralık / m", "Min spacing / m"),
            &mut r.spacing,
            0.05..=10000.,
            0.03,
        );
        ui.add(egui::Slider::new(&mut r.jitter, 0.0..=1.0).text(l.t("Sapma", "Jitter")));
        let surface = r
            .surface
            .as_deref()
            .map_or(l.t("Yatay düzlem", "Horizontal plane"), |p| p);
        ui.small(l.t("Yerleştirme yüzeyi", "Placement surface"));
        ComboBox::from_id_salt("surface")
            .selected_text(surface)
            .width(ui.available_width())
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut r.surface,
                    None,
                    l.t("Yatay düzlem", "Horizontal plane"),
                );

                for n in &doc.nodes {
                    if n.mesh.is_some()
                        && n.animation.is_none()
                        && !n.body.is_some_and(|v| v.dynamic)
                        && (self.group.is_none() || n.parent != self.group)
                    {
                        ui.selectable_value(&mut r.surface, Some(n.id.clone()), &n.id);
                    }
                }
            });
        ui.add_enabled_ui(r.surface.is_some(), |ui| {
            ui.add(
                egui::Slider::new(&mut r.max_slope_deg, 0.0..=90.)
                    .suffix("°")
                    .text(l.t("En çok eğim", "Max slope")),
            );
        });
        ui.separator();
        ui.label(RichText::new(l.t("Modeller ve ağırlıklar", "Models and weights")).strong());
        let mut remove = None;
        let can_remove = r.choices.len() > 1;
        for (i, c) in r.choices.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(BLUE, format!("{:02}", i + 1));
                    ComboBox::from_id_salt("model")
                        .selected_text(mesh_name(&c.mesh, l))
                        .width((ui.available_width() - 112.).max(90.))
                        .truncate()
                        .show_ui(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.query)
                                    .hint_text(l.t("Model ara", "Find model")),
                            );
                            ui.selectable_value(&mut c.mesh, Mesh::Box, l.t("Kutu", "Box"));
                            ui.selectable_value(&mut c.mesh, Mesh::Sphere, l.t("Küre", "Sphere"));
                            let query = self.query.to_lowercase();
                            for path in models.iter().filter(|m| m.to_lowercase().contains(&query))
                            {
                                if ui
                                    .selectable_value(&mut c.mesh, Mesh::Model(path.clone()), path)
                                    .clicked()
                                {
                                    self.query.clear()
                                }
                            }
                        });
                    ui.add(DragValue::new(&mut c.weight).range(1..=10000))
                        .on_hover_text(l.t("Seçim ağırlığı", "Selection weight"));
                    if ui
                        .add_enabled(can_remove, egui::Button::new("×").small())
                        .clicked()
                    {
                        remove = Some(i)
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(
                        DragValue::new(&mut c.scale)
                            .speed(0.01)
                            .prefix("× ")
                            .range(0.001..=1000.),
                    )
                    .on_hover_text(l.t("Ölçek", "Scale"));
                    ui.add(
                        DragValue::new(&mut c.lift)
                            .speed(0.01)
                            .prefix("Y ")
                            .suffix(" m")
                            .range(-1000.0..=1000.),
                    )
                    .on_hover_text(l.t("Taban farkı", "Bottom offset"));
                });
            });
        }
        if let Some(i) = remove {
            r.choices.remove(i);
        }
        if r.choices.len() < MAX_VARIANTS && ui.small_button(l.t("+ Model", "+ Model")).clicked() {
            r.choices.push(Choice::new(Mesh::Sphere));
        }
        ui.collapsing(l.t("Boyut ve yön", "Scale and direction"), |ui| {
            let [a, b] = &mut r.scale;
            field(ui, l.t("En küçük ölçek", "Min scale"), a, 0.001..=*b, 0.01);
            field(ui, l.t("En büyük ölçek", "Max scale"), b, *a..=1000., 0.01);
            field(
                ui,
                l.t("Yön / °", "Yaw / °"),
                &mut r.yaw_deg,
                -360.0..=360.,
                1.,
            );
            field(
                ui,
                l.t("Rastgele ± °", "Random ± °"),
                &mut r.random_yaw_deg,
                0.0..=180.,
                1.,
            );
        });
        ui.checkbox(
            &mut r.avoid_existing,
            l.t("Mevcut nesnelerden kaçın", "Avoid existing objects"),
        );
        field(
            ui,
            l.t("Engel payı / m", "Clearance / m"),
            &mut r.padding,
            0.0..=10000.,
            0.02,
        );
        let mut remove = None;
        for (i, zone) in r.zones.iter_mut().enumerate() {
            ui.push_id(("zone", i), |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(WARM, format!("{} {}", l.t("Engel", "Exclusion"), i + 1));
                    ui.add(
                        DragValue::new(&mut zone.radius)
                            .speed(0.05)
                            .range(0.01..=100000.)
                            .prefix("r ")
                            .suffix(" m"),
                    );
                    if ui.small_button("×").clicked() {
                        remove = Some(i)
                    }
                });
                vector(ui, &mut zone.center);
            });
        }
        if let Some(i) = remove {
            r.zones.remove(i);
        }
        if r.zones.len() < MAX_ZONES
            && ui
                .small_button(l.t("+ Engel alanı", "+ Exclusion zone"))
                .clicked()
        {
            r.zones.push(Zone {
                center: r.extent.map(|v| v * 0.5),
                radius: r.spacing,
            });
        }
    }
}

impl Level {
    pub(in crate::editor) fn distribution_dialog(
        &mut self,
        ctx: &egui::Context,
        l: Lang,
        view: egui::Rect,
    ) {
        let Some(tool) = self.distribution.as_mut() else {
            return;
        };
        let width = 333.;
        let screen = ctx.screen_rect();
        let mut open = true;
        let win = egui::Window::new(l.t("PCG    /    Dağıtım", "PCG    /    Scatter"))
            .id(egui::Id::new("distribution"))
            .default_pos(egui::pos2(screen.right() - width - 26., view.top() + 6.))
            .default_width(width)
            .min_width(276.)
            .max_width(480.)
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(6., 5.);
                ui.set_width(width.min(screen.width() - 40.));
                // Exclude immutable authored IDs from the per-frame parameter comparison.
                let members = std::mem::take(&mut tool.rule.members);
                let before = tool.rule.clone();
                let anchor = tool.anchor;
                egui::ScrollArea::vertical()
                    .max_height((screen.height() - 238.).max(109.))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        tool.parameters(ui, l, &self.current.doc, &self.source.models);
                    });
                let changed = tool.rule != before;
                tool.rule.members = members;
                if changed || tool.anchor != anchor {
                    tool.dirty = true;
                    tool.error = None;
                }
                ui.separator();
                if let Some(err) = &tool.error {
                    ui.colored_label(WARM, err);
                } else if let Some(preview) = &tool.preview {
                    let c = &preview.counts;
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            if tool.dirty { WARM } else { GREEN },
                            format!(
                                "{} / {}   {}",
                                c.kept,
                                c.total,
                                if tool.dirty {
                                    l.t("Önizlemeyi yenile", "Refresh preview")
                                } else {
                                    l.t("yerleşti", "placed")
                                }
                            ),
                        );
                    });
                    ui.small(format!(
                        "{} {}   ·   {} {}   ·   {} {}   ·   {} {}",
                        c.blocked,
                        l.t("engel", "blocked"),
                        c.slope,
                        l.t("eğim", "steep"),
                        c.near,
                        l.t("yakın", "near"),
                        c.outside,
                        l.t("dışarıda", "outside")
                    ));
                } else {
                    ui.small(l.t(
                        "Önizlemeden sonra tek işlemle uygula.",
                        "Preview, then apply as one undoable edit.",
                    ));
                }
                ui.horizontal(|ui| {
                    if ui
                        .button(if tool.preview.is_some() || tool.group.is_some() {
                            l.t("Yeniden üret", "Regenerate")
                        } else {
                            l.t("Önizle", "Preview")
                        })
                        .clicked()
                    {
                        tool.pending = Some(Command::Preview);
                    }
                    let ready =
                        !tool.dirty && tool.preview.as_ref().is_some_and(|p| p.counts.kept > 0);
                    if ui
                        .add_enabled(
                            ready,
                            egui::Button::new(
                                RichText::new(l.t("Uygula", "Apply")).color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(31, 102, 166)),
                        )
                        .clicked()
                    {
                        tool.pending = Some(Command::Apply);
                    }
                    if ui.button(l.t("Vazgeç", "Cancel")).clicked() {
                        tool.pending = Some(Command::Cancel)
                    }
                });
            });
        if !open {
            tool.pending = Some(Command::Cancel)
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && tool.pick.take().is_none() {
            tool.pending = Some(Command::Cancel);
        }
        if tool.pick.is_some()
            && let Some(p) = ctx.pointer_hover_pos()
            && view.contains(p)
            && win.is_none_or(|w| !w.response.rect.contains(p))
        {
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            if ctx.input(|i| i.pointer.primary_clicked()) {
                let uv = (p - view.min) / view.size();
                tool.pending = Some(Command::Place([uv.x, uv.y]));
            }
        }
    }
}
