//! Editör tutamaçları. Çizim ve tıklama aynı ekran koordinatlarını kullanır.
//! Bir sürükleme boyunca eksen ve ilk dönüşüm sabittir, önizlemeler birikmez.
use super::{
    edit::{Change, Pose},
    theme::{BG, TEXT, WARM, bold},
};
use egui::{
    Align2, Color32 as Color, CursorIcon, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, Vec2,
    vec2,
};
use glam::{DVec3, EulerRot, Mat4, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tool {
    #[default]
    Select,
    Move,
    Rotate,
    Scale,
}

const COLORS: [Color; 3] = [
    Color::from_rgb(248, 114, 116),
    Color::from_rgb(128, 208, 131),
    Color::from_rgb(112, 173, 255),
];
const LABELS: [&str; 4] = ["X", "Y", "Z", "XYZ"];
const UNIFORM: usize = 3;
const SHADOW: Color = Color::from_black_alpha(162);
const STEPS: usize = 72;

#[derive(Default)]
pub(super) struct Gizmo {
    pub snap: super::workspace::Snap,
    pub selecting: bool,
    last: Option<Handles>,
    drag: Option<Drag>,
}

fn rotation(pose: Pose) -> Quat {
    let [x, y, z] = pose.rotation.map(f32::to_radians);
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}

#[derive(Clone, Copy)]
struct Handles {
    tool: Tool,
    clip: Rect,
    center: Pos2,
    axis: [Vec3; 3],
    // Eksen başına bir dünya biriminin piksel türevi ve göreli derinlik farkı.
    slope: [Vec2; 3],
    depth: [f32; 3],
    density: f32,
    radius: f32,
}

impl Handles {
    fn project(
        view: Rect,
        camera: Mat4,
        origin: [f64; 3],
        pose: Pose,
        tool: Tool,
        local: bool,
    ) -> Option<Self> {
        if tool == Tool::Select || !view.is_positive() {
            return None;
        }
        let point = (DVec3::from_array(pose.position) - DVec3::from_array(origin)).as_vec3();
        let clip = camera * point.extend(1.);
        if !clip.is_finite() || clip.w <= 0. || !(0. ..=clip.w).contains(&clip.z) {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        let pixels = |v: Vec3| vec2(v.x * view.width(), -v.y * view.height()) * 0.5;
        let center = view.center() + pixels(ndc);
        if !view.contains(center) {
            return None;
        }
        // Dünya eksenine göre ölçekleme, dönmüş bir nesnede kayma üretir.
        // Konum, yönelim ve ölçek ile kayıpsız ifade edilen nesne eksenlerini kullan.
        let basis = if local || tool == Tool::Scale {
            rotation(pose)
        } else {
            Quat::IDENTITY
        };
        let axis = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| basis * a);
        let directions = axis.map(|a| (camera * a.extend(0.)) / clip.w);
        let slope = directions.map(|d| pixels(d.truncate() - ndc * d.w));
        let density = (0.5 * slope.into_iter().map(Vec2::length_sq).sum::<f32>()).sqrt();
        if !density.is_finite() || density < 1e-6 {
            return None;
        }
        Some(Self {
            tool,
            clip: view.shrink(3.),
            center,
            axis,
            slope,
            depth: directions.map(|d| d.w),
            density,
            radius: (view.width().min(view.height()) * 0.26).clamp(36., 78.),
        })
    }

    fn arm(&self, i: usize) -> Option<Vec2> {
        let axis = self.slope[i] / self.density;
        // Bakış doğrultusuyla çakışan eksen için kararlı bir sürükleme yok.
        (axis.length() > 0.08)
            .then(|| axis.normalized() * axis.length().clamp(0.48, 1.) * self.radius)
    }

    fn ring(&self, i: usize) -> Ring {
        let (a, b) = ((i + 1) % 3, (i + 2) % 3);
        let size = self.radius / self.density;
        Ring {
            u: self.slope[a] * size,
            v: self.slope[b] * size,
            // Yakın yarım çemberi önde ve parlak çiz.
            start: self.depth[b].atan2(self.depth[a]) + FRAC_PI_2,
        }
    }

    fn pick(&self, point: Pos2) -> Option<Hit> {
        if !self.clip.contains(point) {
            return None;
        }
        let cursor = point - self.center;
        if self.tool == Tool::Scale && cursor.length() < 10. {
            return Some(Hit {
                axis: UNIFORM,
                angle: 0.,
            });
        }
        let mut best = 7.5_f32.powi(2);
        let mut hit = None;
        for axis in 0..3 {
            let mut test = |a: Vec2, b: Vec2, angle: f32| {
                let ab = b - a;
                let t = ((cursor - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0., 1.);
                let distance = (cursor - (a + ab * t)).length_sq();
                if distance < best {
                    best = distance;
                    hit = Some(Hit {
                        axis,
                        angle: angle + t * TAU / STEPS as f32,
                    });
                }
            };
            if self.tool == Tool::Rotate {
                let ring = self.ring(axis);
                let mut a = ring.point(0);
                for k in 1..=STEPS {
                    let b = ring.point(k);
                    test(a, b, ring.angle(k - 1));
                    a = b;
                }
            } else if let Some(arm) = self.arm(axis) {
                let dir = arm.normalized();
                test(dir * 13., arm + dir * 12., 0.);
            }
        }
        hit
    }

    fn paint(&self, p: &Painter, hot: Option<usize>) {
        for (i, &base) in COLORS.iter().enumerate() {
            let color = if hot == Some(i) { WARM } else { base };
            let line = Stroke::new(if hot == Some(i) { 3.2 } else { 2.3 }, color);
            if self.tool == Tool::Rotate {
                let ring = self.ring(i);
                for start in [STEPS / 2, 0] {
                    let points = (start..=start + STEPS / 2)
                        .map(|k| self.center + ring.point(k))
                        .collect::<Vec<_>>();
                    let back = start != 0 && hot != Some(i);
                    if !back {
                        p.line(points.clone(), Stroke::new(line.width + 1.8, SHADOW));
                    }
                    p.line(
                        points,
                        if back {
                            Stroke::new(1.4, color.gamma_multiply(0.62))
                        } else {
                            line
                        },
                    );
                }
                continue;
            }
            let Some(arm) = self.arm(i) else { continue };
            let dir = arm.normalized();
            let tip = self.center + arm;
            let end = if self.tool == Tool::Move {
                tip - dir * 9.
            } else {
                tip
            };
            p.line_segment([self.center, end], Stroke::new(line.width + 2., SHADOW));
            p.line_segment([self.center, end], line);
            let border = Stroke::new(1., SHADOW);
            if self.tool == Tool::Move {
                let wing = dir.rot90() * 5.;
                p.add(Shape::convex_polygon(
                    vec![tip, end + wing, end - wing],
                    color,
                    border,
                ));
            } else {
                p.rect(
                    Rect::from_center_size(tip, Vec2::splat(10.)),
                    2,
                    color,
                    border,
                    StrokeKind::Outside,
                );
            }
            let label = tip + dir * 12.;
            p.circle_filled(label, 8., BG);
            p.text(label, Align2::CENTER_CENTER, LABELS[i], bold(10.5), color);
        }
        if self.tool == Tool::Scale {
            p.rect(
                Rect::from_center_size(self.center, Vec2::splat(12.)),
                2,
                if hot == Some(UNIFORM) { WARM } else { TEXT },
                Stroke::new(1.4, BG),
                StrokeKind::Outside,
            );
        } else {
            p.circle(self.center, 4., TEXT, Stroke::new(1.5, BG));
        }
    }
}

struct Ring {
    u: Vec2,
    v: Vec2,
    start: f32,
}
impl Ring {
    fn angle(&self, k: usize) -> f32 {
        self.start + k as f32 * TAU / STEPS as f32
    }
    fn point(&self, k: usize) -> Vec2 {
        let (s, c) = self.angle(k).sin_cos();
        self.u * c + self.v * s
    }
    fn delta(&self, radius: f32, start: f32, a: Vec2, b: Vec2) -> f32 {
        let det = self.u.dot(self.v.rot90());
        // Kenardan görülen halkanın izdüşümü çizgiye yaklaşır. Bu durumda
        // elipsin tersini almak yerine yakalanan noktadaki teğet boyunca sürükle.
        if det.abs() < 0.22 * radius * radius {
            let (s, c) = start.sin_cos();
            return (b - a).dot((self.v * c - self.u * s).normalized()) / radius;
        }
        if a.length() < 3. || b.length() < 3. {
            return 0.;
        }
        let angle = |p: Vec2| self.u.dot(p.rot90()).atan2(p.dot(self.v.rot90()));
        (angle(b) - angle(a) + PI).rem_euclid(TAU) - PI
    }
}

#[derive(Clone, Copy)]
struct Hit {
    axis: usize,
    angle: f32,
}

struct Drag {
    handles: Handles,
    hit: Hit,
    initial: Pose,
    start: Pos2,
    last: Pos2,
    radians: f32,
}

impl Drag {
    #[cfg(test)]
    fn update(&mut self, point: Pos2) -> (Pose, String) {
        self.snapped(point, Default::default())
    }
    fn snapped(&mut self, point: Pos2, snap: super::workspace::Snap) -> (Pose, String) {
        let h = &self.handles;
        let i = self.hit.axis;
        let mut result = self.initial;
        let cursor = point - self.start;
        let value = match h.tool {
            Tool::Move => {
                // Çizgisel ekran farkını perspektif bölmesinden önceki dünya
                // mesafesine çevir. Ufukta paydanın işaret değiştirmesini önle.
                let t = cursor.dot(h.slope[i]) / h.slope[i].length_sq();
                let meters = snap.distance(f64::from(t / (1. - t * h.depth[i]).max(0.1)));
                result.position = (DVec3::from_array(self.initial.position)
                    + h.axis[i].as_dvec3() * meters)
                    .to_array();
                format!("{meters:+.3} m")
            }
            Tool::Rotate => {
                self.radians += h.ring(i).delta(
                    h.radius,
                    self.hit.angle,
                    self.last - h.center,
                    point - h.center,
                );
                let radians = snap.angle(self.radians);
                if radians.abs() > 1e-6 {
                    let q = Quat::from_axis_angle(h.axis[i], radians) * rotation(self.initial);
                    let (y, x, z) = q.normalize().to_euler(EulerRot::YXZ);
                    result.rotation = [x, y, z].map(f32::to_degrees);
                }
                format!("{:+.1}°", radians.to_degrees())
            }
            Tool::Scale => {
                let direction = if i == UNIFORM {
                    vec2(1., -1.)
                } else {
                    h.slope[i].normalized()
                };
                let factor = snap.factor((1. + cursor.dot(direction) / h.radius).max(0.001));
                for (j, s) in result.scale.iter_mut().enumerate() {
                    if j == i || i == UNIFORM {
                        *s *= factor;
                    }
                }
                format!("×{factor:.3}")
            }
            Tool::Select => unreachable!(),
        };
        self.last = point;
        (result, format!("{}   {value}", LABELS[i]))
    }
}

impl Gizmo {
    pub fn cancel(&mut self) {
        self.last = None;
        self.drag = None;
    }

    pub fn active(&self) -> bool {
        self.drag.is_some()
    }

    pub fn hit(&self, p: Pos2) -> bool {
        self.last.is_some_and(|h| h.pick(p).is_some())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        view: Rect,
        camera: Mat4,
        origin: [f64; 3],
        pose: Pose,
        tool: Tool,
        local: bool,
    ) -> Option<Change> {
        let handles = Handles::project(view, camera, origin, pose, tool, local);
        let (pointer, press, down, released) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.interact_pos(),
                p.press_origin().filter(|_| p.primary_pressed()),
                p.primary_down(),
                p.primary_released(),
            )
        });
        // Winit kamera girişini son çizilen kollarla ayırdı. Burada da aynı
        // başlangıç kullanılır. Bir sürükleme sırasında pivot yer değiştirebilir.
        if let Some(start) = press
            && !(self.selecting
                && ui.input(|i| i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift))
            && let Some(previous) = self.last
            && previous.tool == tool
            && let Some(hit) = previous.pick(start)
            && ui
                .ctx()
                .layer_id_at(start)
                .is_none_or(|layer| layer == ui.layer_id())
        {
            self.drag = Some(Drag {
                handles: previous,
                hit,
                initial: pose,
                start,
                last: start,
                radians: 0.,
            });
        }
        self.last = handles;
        let active = self.drag.as_ref().map(|d| d.hit.axis);
        let hovered = pointer.and_then(|p| handles?.pick(p)).map(|hit| hit.axis);
        let hot = active.or(hovered);
        if hot.is_some() {
            ui.ctx().set_cursor_icon(if active.is_some() {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }
        let painter = ui.painter().with_clip_rect(view);
        if let Some(h) = handles {
            h.paint(&painter, hot);
        }
        let drag = self.drag.as_mut()?;
        if !down && !released {
            self.cancel();
            return None;
        }
        let point = pointer.unwrap_or(drag.last);
        let (pose, text) = drag.snapped(point, self.snap);
        if released {
            self.drag = None;
        } else {
            let pos = view
                .shrink2(vec2(58., 16.).min(view.size() * 0.45))
                .clamp(point + vec2(64., -24.));
            let font = egui::FontId::monospace(11.5);
            let galley = painter.layout_no_wrap(text, font, TEXT);
            let rect = Rect::from_center_size(pos, galley.size() + vec2(14., 8.));
            painter.rect_filled(rect, 4, BG);
            painter.galley(pos - galley.size() * 0.5, galley, TEXT);
        }
        Some(Change {
            pose,
            finished: released,
        })
    }
}

#[cfg(test)]
#[path = "gizmo_tests.rs"]
mod tests;
