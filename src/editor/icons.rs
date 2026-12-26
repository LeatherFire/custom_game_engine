//! Resolution-independent artwork, in points, relative to the center of each control.
use egui::{Color32 as Color, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};

pub enum Icon {
    Back,
    Next,
    Down,
    Hide,
    Camera,
    Wind,
    Cloud,
    Fog,
}

pub fn logo(p: &Painter, at: Pos2) {
    logo_scaled(p, at, 1., 1.);
}

pub fn logo_scaled(p: &Painter, at: Pos2, scale: f32, alpha: f32) {
    let tint = |r, g, b| Color::from_rgb(r, g, b).gamma_multiply(alpha);
    let face = |pts: &[(f32, f32)], color| {
        p.add(Shape::convex_polygon(
            pts.iter().map(|&(x, y)| at + vec2(x, y) * scale).collect(),
            color,
            Stroke::NONE,
        ));
    };
    // The folded planes and warm sphere of the macOS app icon.
    face(
        &[(-12., -6.), (0., -13.), (0., -3.), (-12., 4.)],
        tint(137, 190, 255),
    );
    face(
        &[(-12., 4.), (0., -3.), (12., 4.), (0., 11.)],
        tint(101, 132, 255),
    );
    face(
        &[(-12., 4.), (0., 11.), (0., 14.), (-12., 7.)],
        tint(70, 130, 225),
    );
    face(
        &[(0., 11.), (12., 4.), (12., 7.), (0., 14.)],
        tint(63, 79, 175),
    );
    p.circle_filled(at + vec2(3., -3.) * scale, 6.8 * scale, tint(255, 157, 93));
    p.circle_filled(
        at + vec2(2., -4.5) * scale,
        5.35 * scale,
        tint(255, 199, 124),
    );
    p.circle_filled(
        at + vec2(0.5, -6.5) * scale,
        2.7 * scale,
        tint(255, 231, 181),
    );
}

pub fn draw(p: &Painter, at: Pos2, icon: Icon, color: Color) {
    let pen = Stroke::new(1.4, color);
    let path = |points: &[(f32, f32)]| {
        p.add(Shape::line(
            points.iter().map(|&(x, y)| at + vec2(x, y)).collect(),
            pen,
        ));
    };
    match icon {
        Icon::Back => path(&[(2., -4.5), (-2.5, 0.), (2., 4.5)]),
        Icon::Next => path(&[(-2., -4.5), (2.5, 0.), (-2., 4.5)]),
        Icon::Down => path(&[(-4., -2.), (0., 2.), (4., -2.)]),
        Icon::Hide => {
            p.rect_stroke(
                Rect::from_center_size(at, vec2(16., 14.)),
                3,
                pen,
                StrokeKind::Middle,
            );
            path(&[(2., -7.), (2., 7.)]);
        }
        Icon::Camera => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    path(&[
                        (3. * x, 7. * y),
                        (6. * x, 7. * y),
                        (7. * x, 6. * y),
                        (7. * x, 3. * y),
                    ]);
                }
            }
            p.circle_stroke(at, 3., pen);
        }
        Icon::Wind => {
            path(&[
                (-8., -3.),
                (-1., -3.),
                (0.5, -4.),
                (1., -5.5),
                (0., -7.),
                (-1.7, -7.4),
                (-3.3, -6.2),
            ]);
            path(&[
                (-6., 0.5),
                (6., 0.5),
                (7.5, -0.5),
                (8., -2.),
                (7., -3.7),
                (5., -4.),
                (3.7, -3.),
            ]);
            path(&[
                (-8., 4.),
                (2., 4.),
                (3.5, 5.),
                (3.5, 7.),
                (2., 8.),
                (0., 7.5),
            ]);
        }
        Icon::Cloud => path(&[
            (-4., 5.),
            (-6., 4.7),
            (-8., 3.),
            (-8.7, 1.),
            (-8., -1.),
            (-6.6, -2.4),
            (-5., -2.7),
            (-4., -5.),
            (-2., -6.4),
            (0., -6.8),
            (2.6, -6.1),
            (4.4, -4.3),
            (5., -2.2),
            (7., -1.4),
            (8.2, 0.),
            (8.4, 2.),
            (7., 4.),
            (5., 5.),
            (-4., 5.),
        ]),
        Icon::Fog => {
            path(&[(-7., -5.), (3., -5.)]);
            path(&[(-3., -1.5), (8., -1.5)]);
            path(&[(-8., 2.), (-5., 2.)]);
            path(&[(-2., 2.), (5., 2.)]);
            path(&[(-5., 5.5), (8., 5.5)]);
        }
    }
}

pub(super) fn tab(p: &Painter, at: Pos2, tab: super::dock::Tab, c: Color) {
    use super::dock::Tab::*;
    let pen = Stroke::new(1.3, c);
    let line = |x: f32, y: f32, u: f32, v: f32| {
        p.line_segment([at + vec2(x, y), at + vec2(u, v)], pen);
    };
    let square = |x: f32, y: f32| {
        p.rect_filled(
            Rect::from_center_size(at + vec2(x, y), vec2(3.5, 3.5)),
            1,
            c,
        );
    };
    match tab {
        Tree => {
            square(-4., -5.);
            line(-4., -3., -4., 5.);
            for y in [0., 5.] {
                line(-4., y, 1., y);
                square(3., y)
            }
        }
        Details => {
            for y in [-5., 0., 5.] {
                square(-5., y);
                line(-1., y, 6., y);
            }
        }
        World => {
            p.circle_stroke(at, 6.5, pen);
            line(-6., 0., 6., 0.);
            p.add(Shape::ellipse_stroke(at, vec2(3., 6.5), pen));
        }
        Content => {
            p.add(Shape::closed_line(
                [
                    (-7., -5.),
                    (-2., -5.),
                    (0., -3.),
                    (7., -3.),
                    (7., 5.),
                    (-7., 5.),
                ]
                .map(|(x, y)| at + vec2(x, y))
                .to_vec(),
                pen,
            ));
            line(-7., -1., 7., -1.);
        }
        Log => {
            line(-6., -4., -2., 0.);
            line(-2., 0., -6., 4.);
            line(0., 4., 6., 4.);
        }
        Stats => {
            for (x, y) in [(-5., 1.), (0., -5.), (5., -2.)] {
                line(x, y, x, 5.)
            }
            line(-7., 6., 7., 6.);
        }
    }
}
