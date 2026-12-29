//! Project-space collision guides. These never enter the renderer or saved scene.
use super::*;
use crate::editor::{theme::*, tools::Tools};
use egui::{Align2, Color32, Pos2, Rect, Stroke, Ui, vec2};
use glam::{DVec3, Vec4};

const CHASSIS: Color32 = Color32::from_rgb(213, 164, 255);

pub(super) fn badge(n: &Node, l: Lang) -> Option<(&'static str, Color32)> {
    if n.vehicle.is_some() {
        return Some((l.t("Şasi", "Chassis"), CHASSIS));
    }
    n.mesh.as_ref()?;
    Some(match n.body {
        None => (l.t("Kapalı", "Off"), WARM),
        Some(b) if b.dynamic => (l.t("Dinamik", "Dynamic"), BLUE),
        Some(_) => (l.t("Sabit", "Fixed"), GREEN),
    })
}

fn segment(view: Rect, a: Vec4, b: Vec4) -> Option<[Pos2; 2]> {
    // Clip the segment, not just its ends. A ground edge can straddle the eye.
    let planes = |p: Vec4| [p.w + p.x, p.w - p.x, p.w + p.y, p.w - p.y, p.z, p.w - p.z];
    let (mut start, mut end) = (0_f32, 1_f32);
    for (from, to) in planes(a).into_iter().zip(planes(b)) {
        if from < 0. && to < 0. {
            return None;
        }
        if from < 0. {
            start = start.max(from / (from - to))
        }
        if to < 0. {
            end = end.min(from / (from - to))
        }
    }
    if start >= end {
        return None;
    }
    let screen = |p: Vec4| view.center() + vec2(p.x, -p.y) / p.w * view.size() * 0.5;
    let line = [screen(a.lerp(b, start)), screen(a.lerp(b, end))];
    line.iter().all(|p| p.is_finite()).then_some(line)
}

impl Level {
    pub(in crate::editor) fn draw_colliders(&self, ui: &Ui, view: Rect, tools: &Tools, l: Lang) {
        if !view.is_positive() {
            return;
        }
        let Ok(poses) = self.current.doc.resolve() else {
            return;
        };
        let p = ui.painter().with_clip_rect(view);
        let (vp, origin) = tools.projection();
        let mut totals = [0; 4];
        let visible = self.visible_mask();
        for (i, (n, pose)) in self.current.doc.nodes.iter().zip(poses).enumerate() {
            if visible.is_some_and(|mask| !mask[i]) {
                continue;
            }
            let Some((_, color)) = badge(n, l) else {
                continue;
            };
            let slot = if n.vehicle.is_some() {
                2
            } else if let Some(b) = n.body {
                usize::from(b.dynamic)
            } else {
                3
            };
            totals[slot] += 1;
            let Some(size) = n.vehicle.as_ref().map(|v| DVec3::from(v.size)).or_else(|| {
                let body = n.body?;
                Some(match &n.mesh {
                    Some(Mesh::Ground) => pose.scale.with_y(1.),
                    Some(Mesh::Model(_)) => DVec3::from(body.box_size?) * pose.scale,
                    _ => pose.scale,
                })
            }) else {
                continue;
            };
            let selected = self.current.selected.as_ref() == Some(&n.id);
            let offset = if n.mesh == Some(Mesh::Ground) {
                DVec3::NEG_Y * 0.5
            } else {
                DVec3::ZERO
            };
            let center = pose.position - DVec3::from(origin) + pose.rotation * offset;
            let project = |point: DVec3| {
                vp * (center + pose.rotation * (point * size * 0.5))
                    .as_vec3()
                    .extend(1.)
            };
            let edge = |a: DVec3, b: DVec3| {
                if let Some(points) = segment(view, project(a), project(b)) {
                    let width = if selected { 2. } else { 1.25 };
                    p.line_segment(
                        points,
                        Stroke::new(width + 1.5, Color32::from_black_alpha(150)),
                    );
                    p.line_segment(points, Stroke::new(width, color));
                }
            };
            let axes = [DVec3::X, DVec3::Y, DVec3::Z];
            for axis in 0..3 {
                let (x, y, z) = (axes[axis], axes[(axis + 1) % 3], axes[(axis + 2) % 3]);
                if n.mesh == Some(Mesh::Sphere) {
                    let mut prev = x;
                    for i in 1..=48 {
                        let (s, c) = (std::f64::consts::TAU * i as f64 / 48.).sin_cos();
                        let next = x * c + y * s;
                        edge(prev, next);
                        prev = next;
                    }
                } else {
                    for a in [x, -x] {
                        for b in [y, -y] {
                            edge(a + b - z, a + b + z)
                        }
                    }
                }
            }
        }
        if view.width() < 360. || view.height() < 190. {
            return;
        }
        let mut at = view.left_bottom() + vec2(12., -14.);
        for ((name, color), count) in [
            (l.t("Sabit", "Fixed"), GREEN),
            (l.t("Dinamik", "Dynamic"), BLUE),
            (l.t("Şasi", "Chassis"), CHASSIS),
            (l.t("Kapalı", "Off"), WARM),
        ]
        .into_iter()
        .zip(totals)
        {
            if count == 0 {
                continue;
            }
            let text = format!("{name}   {count}");
            let w = p.layout_no_wrap(text.clone(), bold(11.5), color).size().x + 21.;
            if at.x + w > view.right() - 8. {
                at = view.left_bottom() + vec2(12., -42.);
            }
            let r = Rect::from_min_size(at - vec2(0., 24.), vec2(w, 24.));
            p.rect_filled(r, 5, Color32::from_rgba_premultiplied(19, 22, 26, 237));
            p.text(r.center(), Align2::CENTER_CENTER, text, bold(11.5), color);
            at.x += w + 4.;
        }
    }
}

#[cfg(test)]
#[test]
fn bound_crosses_near_plane_and_stays_in_view() {
    let r = Rect::from_min_size(Pos2::ZERO, vec2(640., 320.));
    let a = Vec4::new(0., 0., -1., -0.5);
    let b = Vec4::new(0.25, 0., 0.5, 1.);
    let points = segment(r, a, b).unwrap();
    assert!(points.into_iter().all(|p| r.contains(p)));
    assert!(segment(r, a, -Vec4::ONE).is_none());
    assert!(segment(r, Vec4::new(2., 0., 0.5, 1.), Vec4::new(2., 1., 0.5, 1.)).is_none());
}
