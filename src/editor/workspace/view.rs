use super::*;
use egui::{Align2, Color32 as Color, FontId, Painter, Sense, Stroke, StrokeKind, Ui, vec2};
use glam::{Mat4, Vec4};

const PLATE: Color = Color::from_rgba_premultiplied(20, 23, 28, 230);
const AXIS: [Color; 3] = [
    Color::from_rgb(247, 111, 109),
    Color::from_rgb(124, 210, 145),
    Color::from_rgb(104, 165, 255),
];
pub(in crate::editor) fn plate(p: &Painter, r: Rect) {
    p.rect_filled(r.translate(vec2(0., 1.5)), 6, Color::from_black_alpha(46));
    p.rect(
        r,
        6,
        PLATE,
        Stroke::new(1., Color::from_white_alpha(34)),
        StrokeKind::Inside,
    );
}
fn label(ui: &Ui, rect: Rect, id: usize, name: &str, hint: &str, active: bool) -> bool {
    let r = ui
        .interact(rect, ui.id().with(("guide", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if r.hovered() || active {
        p.rect_filled(
            rect.shrink(2.),
            4,
            if active {
                Color::from_rgb(35, 71, 112)
            } else {
                HOVER
            },
        );
    }
    if r.has_focus() {
        p.rect_stroke(rect, 4, (1., BLUE), StrokeKind::Inside);
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        name,
        if active {
            bold(11.5)
        } else {
            FontId::proportional(11.5)
        },
        if active { BLUE } else { TEXT },
    );
    r.on_hover_text(hint).clicked()
}

impl Workspace {
    pub(in crate::editor) fn viewport(
        &mut self,
        ui: &mut Ui,
        view: Rect,
        l: Lang,
        editing: bool,
        editing_blocked: bool,
        projection: (Mat4, [f64; 3]),
        collision: Option<&mut bool>,
    ) {
        self.zones.clear();
        if view.width() < 172. || view.height() < 92. {
            return;
        }
        let p = ui.painter().with_clip_rect(view);
        if editing {
            self.guides(&p, view);
            if self.prefs.grid {
                self.grid(&p, view, projection)
            }
            if !editing_blocked {
                if self.prefs.toolbar {
                    self.controls(ui, view, l);
                    if let Some(enabled) = collision {
                        self.collision_button(ui, view, l, enabled);
                    }
                }
                if self.prefs.axes && view.width() > 280. && view.height() > 152. {
                    self.compass(ui, view, l);
                }
            }
        }
        if self.join.is_some() && editing {
            let label = l.t(
                "Hedef nesneye tıkla · Esc iptal",
                "Click a target object · Esc to cancel",
            );
            let rect =
                Rect::from_center_size(view.center_bottom() - vec2(0., 27.), vec2(234., 28.));
            plate(&p, rect);
            p.text(rect.center(), Align2::CENTER_CENTER, label, bold(12.), WARM);
        } else if let Some((text, t)) = &self.notice {
            if t.elapsed().as_secs_f32() > 2.4 {
                self.notice = None;
                return;
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
            let font = FontId::proportional(12.);
            let w = p.layout_no_wrap(text.clone(), font.clone(), TEXT).size().x + 26.;
            let r = Rect::from_center_size(view.center_bottom() - vec2(0., 27.), vec2(w, 28.));
            plate(&p, r);
            p.text(r.center(), Align2::CENTER_CENTER, text, font, TEXT);
        }
    }

    fn collision_button(&mut self, ui: &Ui, view: Rect, l: Lang, enabled: &mut bool) {
        let wide = view.width() >= 600.;
        let offset = match view.width() {
            w if w > 522. => 387.,
            w if w >= 465. => 332.,
            w if w < 383. => 116.,
            _ => 12.,
        };
        let pos = view.min + vec2(offset, if offset == 12. { 46. } else { 12. });
        let rect = Rect::from_min_size(pos, vec2(if wide { 103. } else { 32. }, 28.));
        self.zones.push(rect);
        let r = ui
            .interact(rect, ui.id().with("collision-view"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(l.t(
                "Çarpışma sınırlarını göster veya gizle",
                "Show or hide collision bounds",
            ));
        if r.clicked() {
            *enabled = !*enabled;
        }
        let p = ui.painter();
        plate(p, rect);
        if *enabled || r.hovered() {
            p.rect_filled(
                rect.shrink(2.),
                4,
                if *enabled {
                    Color::from_rgb(35, 71, 112)
                } else {
                    HOVER
                },
            );
        }
        let color = if *enabled || r.has_focus() {
            BLUE
        } else {
            TEXT
        };
        let c = rect.left_center() + vec2(16., 0.);
        let point = |x, y| c + vec2(x, y);
        let stroke = (1.3, color);
        for d in [-1., 1.] {
            p.add(egui::Shape::line(
                vec![
                    point(0., -8.),
                    point(d * 7., -4.),
                    point(d * 7., 4.),
                    point(0., 8.),
                ],
                stroke,
            ));
            p.line_segment([point(d * 7., -4.), c], stroke);
        }
        p.line_segment([c, point(0., 8.)], stroke);
        if wide {
            p.text(
                c + vec2(15., 0.),
                Align2::LEFT_CENTER,
                l.t("Çarpışma", "Collision"),
                bold(11.5),
                color,
            );
        }
    }

    // Evaluate the press only after every viewport tool has registered its bounds.
    pub(in crate::editor) fn pan(&mut self, ui: &Ui, view: Rect) {
        if view.width() < 172. || view.height() < 92. {
            return;
        }
        if let Some(camera) = self.camera {
            let pan = ui.input(|i| {
                let mouse = &i.pointer;
                mouse.secondary_down()
                    && mouse
                        .press_origin()
                        .is_some_and(|pos| view.contains(pos) && !self.hit(pos))
            });
            if pan {
                let delta = ui.input(|i| i.pointer.delta());
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                if delta.length_sq() > 0. {
                    self.next = Some((
                        Self::nudge(camera, delta, view.height(), self.prefs.pan),
                        false,
                    ))
                }
            }
        }
    }

    fn controls(&mut self, ui: &Ui, view: Rect, l: Lang) {
        let Some(v) = self.camera else { return };
        let p = ui.painter();
        let at = view.left_top() + vec2(12., 12.);
        let full = view.width() > 522.;
        let camera_w = if full { 118. } else { 63. };
        let rect = Rect::from_min_size(at, vec2(camera_w + 34., 28.));
        self.zones.push(rect);
        plate(p, rect);
        let fov = if full {
            format!("{}   {:.0}°", l.t("Perspektif", "Perspective"), v.fov)
        } else {
            format!("{:.0}°", v.fov)
        };
        let camera = Rect::from_min_size(at, vec2(camera_w, 28.));
        if label(
            ui,
            camera,
            0,
            &fov,
            l.t("Bakışlar ve kamera", "Camera and views"),
            false,
        ) {
            self.show(Page::Camera)
        }
        let button = Rect::from_min_max(camera.right_top(), rect.max);
        let r = ui.interact(button, ui.id().with("frame-object"), Sense::click());
        p.vline(
            button.left(),
            button.top() + 6. ..=button.bottom() - 6.,
            (1., LINE),
        );
        let c = button.center();
        let tint = if r.hovered() { BLUE } else { TEXT };
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                let corner = c + vec2(i, j) * 7.;
                p.line_segment([corner, corner - vec2(i * 4., 0.)], (1.4, tint));
                p.line_segment([corner, corner - vec2(0., j * 4.)], (1.4, tint));
            }
        }
        p.circle_stroke(c, 3.2, (1.3, tint));
        if r.on_hover_text(l.t("Seçime odaklan · ⇧F", "Frame selection · ⇧F"))
            .clicked()
        {
            self.frame = true;
        }
        if view.width() < 383. {
            return;
        }
        let at = rect.right_top() + vec2(7., 0.);
        let rect = Rect::from_min_size(at, vec2(209., 28.));
        plate(p, rect);
        self.zones.push(rect);
        let snap = &mut self.prefs.snap;
        let grid = Rect::from_min_size(at, vec2(29., 28.));
        let r = ui.interact(grid, ui.id().with("show-grid"), Sense::click());
        let col = if self.prefs.grid {
            BLUE
        } else if r.hovered() {
            TEXT
        } else {
            MUTED
        };
        for x in [-6., -2., 2., 6.] {
            let c = grid.center();
            p.line_segment([c + vec2(x, -6.), c + vec2(x, 6.)], (1., col));
            p.line_segment([c + vec2(-6., x), c + vec2(6., x)], (1., col));
        }
        if r.on_hover_text(l.t("Kılavuz ızgarası", "Reference grid"))
            .clicked()
        {
            self.prefs.grid = !self.prefs.grid;
        }
        let meters = if snap.meters < 1. {
            format!("{} cm", (snap.meters * 1000.).round() / 10.)
        } else {
            format!("{} m", snap.meters)
        };
        for (i, (name, hint, toggle)) in [
            (meters, l.t("Taşıma adımı", "Move step"), &mut snap.linear),
            (
                format!("{}°", snap.degrees),
                l.t("Döndürme adımı", "Rotation step"),
                &mut snap.angular,
            ),
            (
                format!("{}%", snap.percent),
                l.t("Ölçek adımı", "Scale step"),
                &mut snap.scaling,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let b = Rect::from_min_size(at + vec2(29. + 51. * i as f32, 0.), vec2(51., 28.));
            if label(ui, b, i + 1, &name, hint, *toggle) {
                *toggle = !*toggle
            }
        }
        let more = Rect::from_min_size(at + vec2(182., 0.), vec2(26., 28.));
        if label(
            ui,
            more,
            5,
            "•••",
            l.t("Hizalama ayarları", "Snap settings"),
            false,
        ) {
            self.show(Page::Snap)
        }
    }

    fn compass(&mut self, ui: &Ui, view: Rect, l: Lang) {
        let Some(cam) = self.camera else { return };
        let n = (DVec3::from(cam.target) - DVec3::from(cam.eye)).normalize_or(DVec3::NEG_Z);
        let right = n
            .cross(if n.y.abs() > 0.999 {
                DVec3::Z
            } else {
                DVec3::Y
            })
            .normalize();
        let up = right.cross(n);
        let c = view.right_top() + vec2(-53., 51.);
        let p = ui.painter();
        p.circle_filled(c, 39., Color::from_black_alpha(65));
        p.circle_stroke(c, 39., (1., Color::from_white_alpha(42)));
        let mut axes = [DVec3::X, DVec3::Y, DVec3::Z].map(|v| (n.dot(v), v));
        axes.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, v) in axes {
            let i = if v.x > 0. {
                0
            } else if v.y > 0. {
                1
            } else {
                2
            };
            let d = vec2(right.dot(v) as f32, -up.dot(v) as f32) * 27.;
            let color = AXIS[i];
            let tip = c + d;
            p.line_segment([c - d, c], (1.3, color.gamma_multiply(0.5)));
            p.circle_filled(c - d, 3., color.gamma_multiply(0.65));
            p.line_segment([c, tip], (2., color));
            p.circle_filled(tip, 8.5, color);
            p.text(
                tip,
                Align2::CENTER_CENTER,
                ["X", "Y", "Z"][i],
                bold(10.),
                BG,
            );
            let r = Rect::from_center_size(tip, vec2(19., 19.));
            self.zones.push(r);
            let click = ui.interact(r, ui.id().with(("compass", i)), Sense::click());
            if click.hovered() {
                p.circle_stroke(tip, 10., (1.5, TEXT));
            }
            if click
                .on_hover_text(l.t(
                    "Eksenden bak · Shift ile ters yön",
                    "Look along axis · Shift to reverse",
                ))
                .clicked()
            {
                self.orient(if ui.input(|i| i.modifiers.shift) {
                    -v
                } else {
                    v
                });
            }
        }
    }

    fn guides(&self, p: &Painter, view: Rect) {
        let mut frame = view;
        let r = [0., 16. / 9., 2.39, 4. / 3., 1.][self.prefs.ratio];
        if r > 0. {
            let w = view.width().min(view.height() * r);
            frame = Rect::from_center_size(view.center(), vec2(w, w / r));
            let shade = Color::from_black_alpha(135);
            if frame.height() < view.height() - 0.01 {
                p.rect_filled(Rect::from_min_max(view.min, frame.right_top()), 0, shade);
                p.rect_filled(Rect::from_min_max(frame.left_bottom(), view.max), 0, shade);
            } else {
                p.rect_filled(Rect::from_min_max(view.min, frame.left_bottom()), 0, shade);
                p.rect_filled(Rect::from_min_max(frame.right_top(), view.max), 0, shade);
            }
        }
        let line = Stroke::new(1., Color::from_white_alpha(159));
        if self.prefs.safety {
            p.rect_stroke(
                frame.shrink2(frame.size() * 0.05),
                0,
                line,
                StrokeKind::Inside,
            );
        }
        if self.prefs.thirds {
            for fract in [1. / 3., 2. / 3.] {
                let pos = frame.min + frame.size() * fract;
                p.hline(frame.x_range(), pos.y, line);
                p.vline(pos.x, frame.y_range(), line);
            }
        }
        if self.prefs.reticle {
            for v in [vec2(9., 0.), vec2(0., 9.)] {
                p.line_segment([view.center() - v, view.center() + v], line);
            }
        }
    }

    fn grid(&self, p: &Painter, view: Rect, (vp, origin): (Mat4, [f64; 3])) {
        let Some(cam) = self.camera else { return };
        let step = self.prefs.grid_size;
        let base = DVec3::from(cam.target);
        let center = (base / step).round() * step;
        let mut mid = center - DVec3::from(origin);
        mid.y = self.prefs.grid_y - origin[1];
        for i in -20i32..=20 {
            for (axis, along, color) in
                [(DVec3::X, DVec3::Z, AXIS[2]), (DVec3::Z, DVec3::X, AXIS[0])]
            {
                let point = mid + axis * (i as f64 * step);
                let delta = along * 20. * step;
                let clip = |p: DVec3| vp * p.as_vec3().extend(1.);
                let a = clip(point - delta);
                let b = clip(point + delta);
                if let Some([a, b]) = segment(a, b, view) {
                    let axis_line = (center.dot(axis) + i as f64 * step).abs() < step * 0.01;
                    let col = if axis_line {
                        color.gamma_multiply(0.85)
                    } else {
                        Color::from_white_alpha(if i % 5 == 0 { 90 } else { 42 })
                    };
                    p.line_segment([a, b], (if axis_line { 1.4 } else { 0.75 }, col));
                }
            }
        }
    }
}

fn segment(mut a: Vec4, mut b: Vec4, view: Rect) -> Option<[Pos2; 2]> {
    // Clip before perspective divide. A segment crossing the camera plane
    // must never wrap around the horizon.
    for normal in [
        Vec4::W + Vec4::X,
        Vec4::W - Vec4::X,
        Vec4::W + Vec4::Y,
        Vec4::W - Vec4::Y,
        Vec4::W - Vec4::Z,
        Vec4::Z,
    ] {
        let x = normal.dot(a);
        let y = normal.dot(b);
        if x < 0. && y < 0. {
            return None;
        }
        if x < 0. {
            a = a.lerp(b, x / (x - y));
        } else if y < 0. {
            b = b.lerp(a, y / (y - x));
        }
    }
    if a.w <= 0. || b.w <= 0. {
        return None;
    }
    Some([a, b].map(|v| view.center() + view.size() * vec2(v.x, -v.y) * (0.5 / v.w)))
}

// Only the selected light gets a wire volume. At radius R a spot ends
// on a sphere, not on a disc R metres along its axis. Inner/outer angles
// match the attenuation evaluated by pack_lights in the renderer.
pub(in crate::editor) fn light_volume(
    p: &Painter,
    view: Rect,
    vp: Mat4,
    origin: [f64; 3],
    spec: luma_engine::editor_scene::LightSpec,
) {
    use glam::Vec3;
    let c = (DVec3::from(spec.position) - DVec3::from(origin)).as_vec3();
    let orange = Color::from_rgba_unmultiplied(247, 179, 87, 170);
    let soft = Color::from_rgba_unmultiplied(255, 211, 133, 105);
    let line = |a: Vec3, b: Vec3, color| {
        if let Some(points) = segment(vp * a.extend(1.), vp * b.extend(1.), view) {
            p.line_segment(points, (1.15, color));
        }
    };
    let ring = |center: Vec3, x: Vec3, y: Vec3, r: f32, col| {
        let mut prev = center + x * r;
        for i in 1..=64 {
            let (s, co) = (std::f32::consts::TAU * i as f32 / 64.).sin_cos();
            let pt = center + (x * co + y * s) * r;
            line(prev, pt, col);
            prev = pt;
        }
    };
    let r = spec.range;
    if spec.kind == luma_engine::game::LightKind::Point {
        for (x, y) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
            ring(c, x, y, r, orange);
        }
        return;
    }
    let n = Vec3::from(spec.direction).normalize_or(Vec3::NEG_Y);
    let (x, y) = n.any_orthonormal_pair();
    let theta = spec.angle;
    let arc = |t: f32, side: Vec3| c + (n * t.cos() + side * t.sin()) * r;
    let draw = |t: f32, col| ring(c + n * (r * t.cos()), x, y, r * t.sin(), col);
    draw(theta, orange);
    if spec.penumbra > 0. && spec.penumbra < 1. {
        draw(theta * (1. - spec.penumbra), soft)
    }
    for side in [x, y, -x, -y] {
        let end = arc(theta, side);
        line(c, end, orange);
        let mut last = c + n * r;
        for i in 1..=12 {
            let q = arc(theta * (i as f32 / 12.), side);
            line(last, q, soft);
            last = q;
        }
    }
}
