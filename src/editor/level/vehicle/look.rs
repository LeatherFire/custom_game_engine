//! Keep the public pointer units unchanged. Convert accumulated device travel
//! to camera motion exactly once, independently of the render/physics clocks.
#[derive(Default)]
pub(super) struct Motion {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
}

impl Motion {
    pub fn from_pixels([x, y, wheel, _]: [f32; 4]) -> Self {
        Self {
            yaw: f64::from(x) / 320.,
            pitch: f64::from(y) / 320.,
            zoom: f64::from(wheel) * 0.001,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use luma_engine::input::Input;
    use winit::dpi::{PhysicalPosition as Cursor, PhysicalSize};

    #[test]
    fn drag_across_panel_and_regrab_never_accumulate_cursor_warps() {
        let mut input = Input::default();
        let viewport = PhysicalSize::new(1000, 600);
        let take = |input: &mut Input| Motion::from_pixels(input.take(1. / 60., viewport).0);
        input.motion(Cursor::new(994., 125.), 2.);
        input.button(true);
        input.motion(Cursor::new(1004., 130.), 2.);
        let motion = take(&mut input);
        assert_eq!(motion.yaw, 10. / 320.);
        assert!(motion.yaw.to_degrees() < 2.);
        assert_eq!(motion.pitch, 5. / 320.);
        input.button(false);
        input.motion(Cursor::new(41., 562.), 2.);
        input.button(true);
        assert_eq!(take(&mut input).yaw, 0.);
        input.motion(Cursor::new(31., 557.), 2.);
        let back = take(&mut input);
        assert_eq!(back.yaw + motion.yaw, 0.);
        assert_eq!(back.pitch + motion.pitch, 0.);
        input.leave();
        input.motion(Cursor::new(910., 215.), 2.);
        assert_eq!(take(&mut input).yaw, 0.);
    }

    #[test]
    fn cut_restores_all_three_axes() {
        let mut rig = super::super::Preview {
            orbit: 1.6,
            height: 6.,
            distance: 14.,
            ..Default::default()
        };
        rig.center_view();
        assert_eq!((rig.orbit, rig.height, rig.distance), (0., 1.86, 6.85));
    }

    #[test]
    fn same_travel_is_independent_of_frame_count_and_wheel_steps() {
        for steps in [1, 5, 30, 60, 120] {
            let n = steps as f32;
            let delta = Motion::from_pixels([240. / n, -120. / n, 90. / n, 0.]);
            let total = f64::from(steps);
            assert!((total * delta.yaw - 0.75).abs() < 1e-7);
            assert!((total * delta.pitch + 0.375).abs() < 1e-7);
            assert!((delta.zoom.exp().powi(steps) - 0.09_f64.exp()).abs() < 1e-7);
        }
    }
}
