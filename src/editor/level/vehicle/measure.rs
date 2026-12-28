//! Studio and live views use the same pivots as the interpolated meshes.
//! Measurements are editor overlays and cannot reach a player's render target.
use super::*;
use egui::{Align2, Rect};
use luma_engine::editor_scene::WheelMeasure;

#[derive(Default)]
pub(in crate::editor::level) struct Measure {
    pub(in crate::editor::level) enabled: bool,
    pub(in crate::editor::level) index: usize,
    pub(in crate::editor::level) sample: Option<WheelMeasure>,
}

impl Measure {
    pub(super) fn controls(&mut self, ui: &mut Ui, l: Lang, w: &Wheel) {
        ui.checkbox(
            &mut self.enabled,
            l.t("Süspansiyonu ölç", "Measure suspension"),
        );
        if !self.enabled {
            return;
        }
        self.index = self.index.min(w.links.len().saturating_sub(1));
        if !w.links.is_empty() {
            let title = |k: usize| {
                let file = w.links[k].model.rsplit('/').next().unwrap_or_default();
                format!("{:02}  /  {}", k + 1, file.trim_end_matches(".glb"))
            };
            ComboBox::from_id_salt("wheel-measure")
                .width(ui.available_width().min(280.))
                .selected_text(title(self.index))
                .show_ui(ui, |ui| {
                    for i in 0..w.links.len() {
                        ui.selectable_value(&mut self.index, i, title(i));
                    }
                });
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(WARM, l.t("A  Şasi", "A  Chassis"));
                ui.colored_label(BLUE, l.t("B  Poyra", "B  Hub"));
            });
        }
        ui.label(
            Text::new(l.t(
                "Dikey kılavuz tekerin hareket sınırlarını gösterir.",
                "The vertical guide shows the wheel travel limits.",
            ))
            .size(12.)
            .color(MUTED),
        );
    }
    pub(super) fn draw(&self, ui: &Ui, l: Lang, view: Rect, tools: &crate::editor::tools::Tools) {
        if !self.enabled {
            return;
        }
        let Some(m) = &self.sample else {
            return;
        };
        let p = ui.painter().with_clip_rect(view);
        let project = |pt| tools.project(view, pt);
        // Actual hard stops and interpolated centre, even without a link GLB.
        let [low, high] = m.limits.map(project);
        if let (Some(a), Some(b)) = (low, high) {
            let axis = (b - a).normalized();
            let side = vec2(-axis.y, axis.x) * 7.;
            for (seg, width) in [
                ([a, b], 2.),
                ([a - side, a + side], 2.),
                ([b - side, b + side], 2.),
            ] {
                p.line_segment(seg, Stroke::new(width + 2., FIELD));
                p.line_segment(seg, Stroke::new(width, TEXT));
            }
        }
        if let Some(center) = project(m.center) {
            p.circle_filled(center, 6., FIELD);
            p.circle_filled(center, 4., GREEN);
        }
        if let Some(ends) = m.pivots {
            let [a, b] = ends.map(project);
            if let (Some(a), Some(b)) = (a, b) {
                p.line_segment([a, b], Stroke::new(5., FIELD));
                p.line_segment([a, b], Stroke::new(2., WARM));
            }
            for (at, c, label) in [(a, WARM, "A"), (b, BLUE, "B")] {
                if let Some(at) = at {
                    p.circle_filled(at, 10., FIELD);
                    p.circle_filled(at, 8., c);
                    p.text(at, Align2::CENTER_CENTER, label, bold(11.), FIELD);
                }
            }
        }
        if view.width() < 205. || view.height() < 110. {
            return;
        }
        let rect = Rect::from_min_size(
            view.left_top() + vec2(14., 13.),
            vec2(176., if m.pivots.is_some() { 79. } else { 55. }),
        );
        p.rect_filled(rect, 5, FIELD);
        let at = rect.left_top() + vec2(12., 13.);
        p.text(
            at,
            Align2::LEFT_CENTER,
            format!("{} {:02}", l.t("TEKER", "WHEEL"), m.wheel + 1),
            bold(11.),
            MUTED,
        );
        let line = |label: &str, y: f32, s: String, color| {
            p.text(
                at + vec2(0., y),
                Align2::LEFT_CENTER,
                label,
                bold(12.),
                TEXT,
            );
            p.text(
                at + vec2(152., y),
                Align2::RIGHT_CENTER,
                s,
                bold(13.),
                color,
            );
        };
        line(
            l.t("Sıkışma", "Travel"),
            23.,
            if m.compression.abs() < 0.00005 {
                "0.0 mm".to_owned()
            } else {
                format!("{:+.1} mm", m.compression * 1000.)
            },
            GREEN,
        );
        if let Some([a, b]) = m.pivots {
            let span = glam::DVec3::from_array(a).distance(glam::DVec3::from_array(b));
            line(
                &format!("{:02}  A–B", m.link + 1),
                47.,
                format!("{:.1} mm", span * 1000.),
                WARM,
            );
        }
    }
}
