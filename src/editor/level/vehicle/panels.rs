//! The inspection set and a live preview share the same hinge controls.
//! Persist only for the lifetime of the preview, independently per vehicle.
use super::stage::BodyView;
use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub(in crate::editor::level) struct PanelControls {
    pub(in crate::editor::level) openings: BTreeMap<String, f64>,
    sent: BTreeMap<String, f64>,
}

impl PanelControls {
    /// The studio can rebuild the inspected subject without closing the panel.
    pub(super) fn rebuilt(&mut self) {
        self.sent.clear();
    }

    pub(super) fn send(
        &mut self,
        commands: &mut Commands,
        spec: &VehicleSpec,
        id: VehicleId,
        mode: BodyView,
    ) {
        for p in &spec.panels {
            if p.angle_deg == 0.
                || mode == BodyView::Frame
                || (p.cutaway && mode == BodyView::Section)
            {
                continue;
            }
            let opening = self.openings.get(&p.id).copied().unwrap_or(0.);
            if opening != self.sent.get(&p.id).copied().unwrap_or(0.) {
                commands.panel(id, &p.id, opening);
                self.sent.insert(p.id.clone(), opening);
            }
        }
    }

    pub(super) fn draw(&mut self, ui: &mut Ui, l: Lang, spec: &VehicleSpec, mode: BodyView) {
        if mode == BodyView::Frame {
            return;
        }
        let moving = spec
            .panels
            .iter()
            .filter(|p| p.angle_deg != 0. && (mode == BodyView::Complete || !p.cutaway));
        if moving.clone().next().is_none() {
            return;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(
                Text::new(l.t("PANELLER", "PANELS"))
                    .font(bold(11.))
                    .color(MUTED),
            );
            for (opening, label) in [
                (1., l.t("Tümünü aç", "Open all")),
                (0., l.t("Kapat", "Close all")),
            ] {
                if ui.small_button(label).clicked() {
                    for panel in moving.clone() {
                        self.openings.insert(panel.id.clone(), opening);
                    }
                }
            }
        });
        for panel in moving {
            let value = self.openings.entry(panel.id.clone()).or_default();
            ui.push_id(&panel.id, |ui| {
                ui.horizontal(|ui| {
                    let label = panel.id.as_str();
                    if ui
                        .add_sized(
                            [98., 18.],
                            egui::Button::selectable(
                                *value > 0.,
                                egui::RichText::new(label).small(),
                            )
                            .truncate(),
                        )
                        .on_hover_text(label)
                        .clicked()
                    {
                        *value = if *value > 0. { 0. } else { 1. };
                    }
                    ui.spacing_mut().slider_width = (ui.available_width() - 45.).clamp(40., 160.);
                    ui.add(egui::Slider::new(value, 0.0..=1.0).show_value(false))
                        .on_hover_text(format!("{:.1}°", panel.angle_deg * *value));
                    ui.label(Text::new(format!("{:.0}%", 100. * *value)).small());
                });
            });
        }
        ui.separator();
    }
}
