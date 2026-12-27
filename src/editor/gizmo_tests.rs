use super::*;
use egui::{Event, Modifiers, PointerButton, RawInput, pos2};

const START: Pose = Pose {
    position: [0.; 3],
    rotation: [0.; 3],
    scale: [1.; 3],
};

fn view() -> Rect {
    Rect::from_min_size(pos2(270., 78.), vec2(800., 400.))
}

fn camera(eye: Vec3) -> Mat4 {
    Mat4::perspective_rh(40_f32.to_radians(), 2., 500., 0.05)
        * Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y)
}

fn model(tool: Tool) -> Handles {
    Handles::project(view(), camera(Vec3::Z * 5.), [0.; 3], START, tool, false).unwrap()
}

fn begin(h: Handles, start: Pos2, pose: Pose) -> Drag {
    Drag {
        handles: h,
        hit: h.pick(start).unwrap(),
        initial: pose,
        start,
        last: start,
        radians: 0.,
    }
}

#[test]
fn clip_and_constant_handle_size_use_the_docked_viewport() {
    let near = model(Tool::Move);
    let far = Handles::project(
        view(),
        camera(Vec3::Z * 200.),
        [0.; 3],
        START,
        Tool::Move,
        false,
    )
    .unwrap();
    assert_eq!(near.center, view().center());
    assert!((near.arm(0).unwrap() - far.arm(0).unwrap()).length() < 0.01);
    assert!(near.arm(2).is_none());
    assert!(near.pick(near.center + vec2(24., 0.)).is_some());
    assert!(near.pick(near.center + vec2(-24., 0.)).is_none());
    for z in [5., 6., -600.] {
        let pose = Pose {
            position: [0., 0., z],
            ..START
        };
        assert!(
            Handles::project(
                view(),
                camera(Vec3::Z * 5.),
                [0.; 3],
                pose,
                Tool::Move,
                false
            )
            .is_none()
        );
    }
}

#[test]
fn move_keeps_screen_displacement_and_origin_precision() {
    let origin = [100_000.000_1, 0., 0.];
    let pose = Pose {
        position: origin,
        ..START
    };
    let camera = camera(Vec3::new(4., 3., 5.));
    let h = Handles::project(view(), camera, origin, pose, Tool::Move, false).unwrap();
    for axis in 0..3 {
        let arm = h.arm(axis).unwrap();
        let mut drag = begin(h, h.center + arm, pose);
        assert_eq!(drag.hit.axis, axis);
        let (moved, _) = drag.update(drag.start + arm * 0.45);
        for (other, coordinate) in moved.position.iter().enumerate() {
            if other != axis {
                assert_eq!(*coordinate, origin[other])
            }
        }
        let projected = Handles::project(view(), camera, origin, moved, Tool::Move, false).unwrap();
        assert!((projected.center - h.center - arm * 0.45).length() < 0.001);
        assert_eq!(drag.update(drag.start).0.position, origin);
    }
}

#[test]
fn object_axes_and_uniform_scale_have_distinct_controls() {
    let pose = Pose {
        rotation: [0., 0., 90.],
        scale: [1., 2., 3.],
        ..START
    };
    let camera = camera(Vec3::Z * 5.);
    let h = Handles::project(view(), camera, [0.; 3], pose, Tool::Move, true).unwrap();
    let mut drag = begin(h, h.center + vec2(0., -40.), pose);
    assert_eq!(drag.hit.axis, 0);
    let moved = drag.update(drag.start + vec2(0., -40.)).0;
    assert!(moved.position[1] > 0. && moved.position[0].abs() < 1e-6);
    let h = Handles::project(view(), camera, [0.; 3], pose, Tool::Scale, false).unwrap();
    let mut drag = begin(h, h.center + vec2(0., -40.), pose);
    assert_eq!(
        drag.update(drag.start + vec2(0., -h.radius)).0.scale,
        [2., 2., 3.]
    );
    let mut drag = begin(h, h.center, pose);
    assert_eq!(
        drag.update(h.center + vec2(h.radius, 0.)).0.scale,
        [2., 4., 6.]
    );
    assert!(
        drag.update(h.center - vec2(h.radius * 2., 0.))
            .0
            .scale
            .iter()
            .all(|&s| s > 0.)
    );
}

#[test]
fn ring_follows_signed_rotation_through_the_wrap() {
    let h = model(Tool::Rotate);
    let ring = h.ring(2);
    let mut drag = begin(h, h.center + ring.point(5), START);
    assert_eq!(drag.hit.axis, 2);
    for k in 6..=23 {
        drag.update(h.center + ring.point(k));
    }
    assert!((drag.radians - FRAC_PI_2).abs() < 1e-4);
    let result = drag.update(h.center + ring.point(23)).0;
    assert!((result.rotation[2] - 90.).abs() < 0.01);
    let edge = h.ring(0);
    assert!(
        edge.delta(h.radius, edge.angle(12), edge.point(12), edge.point(13))
            .is_finite()
    );
}

#[test]
fn one_release_finishes_a_drag_even_outside_the_view() {
    let ctx = egui::Context::default();
    super::super::theme::setup(&ctx);
    let mut gizmo = Gizmo::default();
    let frame = |gizmo: &mut Gizmo, events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 854.))),
            events,
            ..Default::default()
        };
        let mut output = None;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    output = gizmo.show(
                        ui,
                        view(),
                        camera(Vec3::Z * 5.),
                        [0.; 3],
                        START,
                        Tool::Move,
                        false,
                    );
                });
        });
        output
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let start = view().center() + vec2(35., 0.);
    let end = view().right_center() + vec2(25., 0.);
    assert!(frame(&mut gizmo, vec![]).is_none());
    assert!(gizmo.hit(start));
    assert!(
        !frame(
            &mut gizmo,
            vec![Event::PointerMoved(start), button(start, true)]
        )
        .unwrap()
        .finished
    );
    assert!(gizmo.active());
    let result = frame(&mut gizmo, vec![Event::PointerMoved(end)]).unwrap();
    assert!(!result.finished && result.pose.position[0] > 0.);
    assert!(
        frame(&mut gizmo, vec![button(end, false)])
            .unwrap()
            .finished
    );
    assert!(!gizmo.active());
    assert!(frame(&mut gizmo, vec![]).is_none());
    frame(
        &mut gizmo,
        vec![Event::PointerMoved(start), button(start, true)],
    );
    assert!(gizmo.active());
    gizmo.cancel();
    assert!(frame(&mut gizmo, vec![button(end, false)]).is_none());
}

#[test]
fn snapping_is_relative_at_100km_and_does_not_discard_small_motion() {
    let snap = super::super::workspace::Snap {
        linear: true,
        angular: true,
        scaling: true,
        ..Default::default()
    };
    let origin = [100_000.001_2, 0., 0.];
    let pose = Pose {
        position: origin,
        ..START
    };
    let h = Handles::project(
        view(),
        camera(Vec3::Z * 5.),
        origin,
        pose,
        Tool::Move,
        false,
    )
    .unwrap();
    let mut drag = begin(h, h.center + vec2(32., 0.), pose);
    let result = drag.snapped(drag.start + h.slope[0] * 0.37, snap).0;
    assert_eq!(result.position, [origin[0] + 0.25, 0., 0.]);
    let back = drag.snapped(drag.start, snap).0;
    assert_eq!(back, pose);
    let h = model(Tool::Rotate);
    let ring = h.ring(2);
    let mut drag = begin(h, h.center + ring.point(5), START);
    for i in 6..=12 {
        drag.snapped(h.center + ring.point(i), snap);
    }
    let angle = drag.snapped(h.center + ring.point(12), snap).0.rotation[2];
    assert!((angle - 30.).abs() < 0.001);
    assert!((drag.radians.to_degrees() - 35.).abs() < 0.01);
    let h = model(Tool::Scale);
    let mut drag = begin(h, h.center, START);
    assert_eq!(
        drag.snapped(h.center + vec2(h.radius * 0.18, 0.), snap)
            .0
            .scale,
        [1.2; 3]
    );
}
