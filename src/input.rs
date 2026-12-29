//! Native input sampled once per rendered frame. Camera deltas remain physical
//! pixels. Only the click threshold uses points, independent of Retina density.
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    keyboard::{KeyCode, ModifiersState},
};

type Point = PhysicalPosition<f64>;
const LEFT: u8 = 16;
const RIGHT: u8 = 32;
const WASD: u8 = 15;

#[derive(Default)]
pub struct Input {
    pub modifiers: ModifiersState,
    held: u8,
    pressed: u8,
    cursor: Option<Point>,
    origin: Option<Point>,
    dragging: bool,
    click: Option<Point>,
    dx: f32,
    dy: f32,
    pub zoom: f32,
}

impl Input {
    // Clear game actions without losing OS state when switching scenes.
    pub fn reset(&mut self) {
        *self = Self {
            cursor: self.cursor,
            modifiers: self.modifiers,
            ..Self::default()
        }
    }

    // A pointer click on a non-modal HUD must not release the throttle.
    pub fn reset_pointer(&mut self) {
        (self.origin, self.click) = (None, None);
        self.dragging = false;
        self.dx = 0.;
        self.dy = 0.;
        self.zoom = 0.;
    }

    // Return false only for unclaimed presses, which go to viewer shortcuts.
    pub fn key(&mut self, code: KeyCode, down: bool, movement: bool) -> bool {
        let bit = match code {
            KeyCode::KeyW => 1,
            KeyCode::KeyA => 2,
            KeyCode::KeyS => 4,
            KeyCode::KeyD => 8,
            KeyCode::ArrowLeft => LEFT,
            KeyCode::ArrowRight => RIGHT,
            _ => 0,
        };
        // Releases must be honored even if a modifier or the input owner changed.
        if !down {
            self.held &= !bit;
            return true;
        }
        let mods = self.modifiers;
        if mods.super_key() || mods.control_key() || mods.alt_key() {
            return true;
        }
        if bit == 0 || (bit & WASD != 0 && !movement) {
            return false;
        }
        self.held |= bit;
        self.pressed |= bit;
        true
    }

    #[cfg(any(feature = "editor", test))]
    pub fn pointer_down(&self) -> bool {
        self.origin.is_some()
    }

    pub fn button(&mut self, down: bool) {
        if down {
            self.origin = self.cursor;
        } else if self.origin.take().is_some() && !self.dragging {
            self.click = self.cursor;
        }
        self.dragging = false;
    }

    pub fn leave(&mut self) {
        self.cursor = None;
        self.origin = None;
        self.dragging = false;
    }

    pub fn motion(&mut self, position: Point, scale: f64) {
        let previous = self.cursor.replace(position);
        let Some(origin) = self.origin else { return };
        let start = if self.dragging {
            previous.unwrap_or(origin)
        } else {
            let x = position.x - origin.x;
            let y = position.y - origin.y;
            if x * x + y * y <= (4. * scale).powi(2) {
                return;
            }
            self.dragging = true;
            origin
        };
        self.dx += (position.x - start.x) as f32;
        self.dy += (position.y - start.y) as f32;
    }

    pub fn take(&mut self, dt: f32, size: PhysicalSize<u32>) -> ([f32; 4], [f32; 4]) {
        let mask = self.held | std::mem::take(&mut self.pressed);
        let axis = (mask & RIGHT != 0) as i8 - (mask & LEFT != 0) as i8;
        let camera = [self.dx, self.dy, self.zoom, f32::from(axis) * dt];
        (self.dx, self.dy, self.zoom) = (0., 0., 0.);
        // Only the game viewport counts. While dragging across an editor seam
        // keep the orbit, but never turn a panel release into a scene click.
        let within = |p: &Point| {
            (0.0..f64::from(size.width)).contains(&p.x)
                && (0.0..f64::from(size.height)).contains(&p.y)
        };
        let click = self.click.take().filter(within);
        let [x, y] = click
            .or(self.cursor.filter(within))
            .map_or([-1., -1.], |p| {
                [
                    (p.x / f64::from(size.width)) as f32,
                    (p.y / f64::from(size.height)) as f32,
                ]
            });
        let flags = u8::from(click.is_some()) | (u8::from(self.dragging) << 1);
        (camera, [f32::from(mask & WASD), x, y, f32::from(flags)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    const VIEW: PhysicalSize<u32> = PhysicalSize::new(1920, 1080);
    const IDLE: [f32; 4] = [0., -1., -1., 0.];

    #[test]
    fn viewport_actions_clear_mouse_but_keep_driving_keys() {
        let mut input = Input::default();
        input.key(KeyW, true, true);
        input.key(KeyD, true, true);
        input.motion(Point::new(156., 240.), 2.);
        input.button(true);
        input.motion(Point::new(300., 200.), 2.);
        input.zoom = 4.;
        input.reset_pointer();
        input.leave();
        assert_eq!(input.take(1. / 30., VIEW), ([0.; 4], [9., -1., -1., 0.]));
        assert_eq!(input.take(1. / 60., VIEW).1[0], 9.);
        input.key(KeyD, false, true);
        input.key(KeyW, false, true);
        assert_eq!(input.take(1. / 60., VIEW).1, IDLE);
    }

    #[test]
    fn quick_presses_and_held_diagonals_survive_sampling() {
        let mut state = Input::default();
        for key in [KeyW, KeyD, ArrowRight] {
            assert!(state.key(key, true, true));
        }
        assert!(state.key(KeyD, false, true));
        assert!(state.key(ArrowRight, false, true));
        assert_eq!(
            state.take(0.05, VIEW),
            ([0., 0., 0., 0.05], [9., -1., -1., 0.])
        );
        assert_eq!(state.take(0.05, VIEW), ([0.; 4], [1., -1., -1., 0.]));
        state.key(KeyW, false, true);
        state.key(KeyS, true, true);
        state.key(KeyA, true, true);
        assert_eq!(state.take(0.05, VIEW).1[0], 6.);
        state.reset();
        assert_eq!(state.take(0.05, VIEW).1, IDLE);
    }

    #[test]
    fn viewer_shortcuts_modifiers_and_releases_do_not_steal_movement() {
        let mut state = Input::default();
        for key in [KeyW, KeyA, KeyD] {
            assert!(!state.key(key, true, false));
        }
        assert!(!state.key(KeyS, true, false));
        assert!(state.key(KeyW, true, true));
        assert_eq!(state.take(0., VIEW).1[0], 1.);
        state.modifiers = ModifiersState::SHIFT;
        for key in [KeyW, KeyA, KeyD] {
            assert!(state.key(key, true, true));
            state.key(key, false, true);
        }
        assert!(state.key(KeyS, true, true));
        assert!(state.key(KeyS, false, true));
        assert_eq!(state.take(0., VIEW).1[0], 15.);
        state.modifiers = ModifiersState::SUPER;
        assert!(state.key(KeyW, false, false));
        assert!(state.key(KeyA, true, true));
        assert_eq!(state.take(0., VIEW).1, IDLE);
    }

    #[test]
    fn a_click_keeps_its_own_coordinates_for_exactly_one_frame() {
        let mut state = Input::default();
        state.motion(Point::new(952., 270.), 2.);
        state.button(true);
        state.motion(Point::new(960., 270.), 2.);
        state.button(false);
        state.motion(Point::new(480., 540.), 2.);
        assert_eq!(state.take(0., VIEW), ([0.; 4], [0., 0.5, 0.25, 1.]));
        assert_eq!(state.take(0., VIEW), ([0.; 4], [0., 0.25, 0.5, 0.]));
        state.button(true);
        state.button(false);
        state.motion(Point::new(960., 540.), 2.);
        state.button(true);
        state.button(false);
        assert_eq!(state.take(0., VIEW).1, [0., 0.5, 0.5, 1.]);
        assert_eq!(state.take(0., VIEW).1[3], 0.);
    }

    #[test]
    fn drag_threshold_scales_with_retina_and_never_clicks_on_return() {
        for scale in [1., 2.] {
            let mut state = Input::default();
            let point = |x: f64| Point::new(x * scale, 90.);
            state.motion(point(10.), scale);
            state.button(true);
            assert!(state.pointer_down());
            state.motion(point(14.), scale);
            assert_eq!(state.take(0., VIEW).0, [0.; 4]);
            state.motion(point(15.), scale);
            state.motion(point(17.), scale);
            let (camera, game) = state.take(0., VIEW);
            assert_eq!(camera[0], 7. * scale as f32);
            assert_eq!(game[3], 2.);
            state.motion(point(10.), scale);
            state.button(false);
            let (camera, game) = state.take(0., VIEW);
            assert_eq!(camera[0], -7. * scale as f32);
            assert_eq!(game[3], 0.);
        }
    }

    #[test]
    fn panel_and_cancelled_gestures_cannot_emit_clicks() {
        let mut state = Input::default();
        state.motion(Point::new(1919., 540.), 2.);
        state.button(true);
        state.motion(Point::new(1920., 540.), 2.);
        state.button(false);
        assert_eq!(state.take(0., VIEW), ([0.; 4], IDLE));
        state.motion(Point::new(960., 540.), 2.);
        state.button(true);
        state.leave();
        assert!(!state.pointer_down());
        state.motion(Point::new(960., 540.), 2.);
        state.button(false);
        assert_eq!(state.take(0., VIEW).1, [0., 0.5, 0.5, 0.]);
    }
}
