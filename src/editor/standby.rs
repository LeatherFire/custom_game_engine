//! Wait for converged editing frames. The OS preserves the drawable when
//! nothing changes. A UI-only redraw uses the existing final display pass.
use super::*;
use luma_engine::editor_scene::Viewpoint;

// Two 32-frame lighting/sky sequences, four 16-tap jitter cycles. The static
// diffuse probe pass currently takes 1 + 4*7 frames. Restart after an upload.
const SETTLE: u8 = 64;
#[derive(Clone, Copy, PartialEq)]
struct View {
    camera: Viewpoint,
    scene: (bool, u64, u32),
    options: [bool; OptionKey::ALL.len()],
    viewport: [u32; 4],
    uploads: u32,
}
impl View {
    fn read(engine: &Engine, viewport: [u32; 4]) -> Self {
        Self {
            camera: engine.editor_viewpoint(),
            scene: engine.editor_scene_key(),
            options: flags(engine),
            viewport,
            uploads: engine.stream_stats()[5],
        }
    }
}

#[derive(Default)]
pub(super) struct Standby {
    #[cfg(luma_editor_check)]
    pub(super) renders: u64,
    #[cfg(luma_editor_check)]
    pub(super) overlays: u64,
    last: Option<View>,
    stable: u8,
    pub(super) skip_interval: bool,
    pub(super) repaint: Option<Instant>,
    pub(super) watch: Option<Instant>,
}
impl Standby {
    fn clear(&mut self) {
        self.last = None;
        self.stable = 0;
    }
    fn push(&mut self, view: View) -> bool {
        if self.last != Some(view) {
            self.last = Some(view);
            self.stable = 0;
        }
        self.stable = self.stable.saturating_add(1);
        self.stable >= SETTLE
    }
}

impl Editor {
    pub fn resting(&self) -> bool {
        self.gui.panel.rates.standby
    }

    fn can_rest(&self, engine: &Engine) -> bool {
        self.editing()
            && !self.projects()
            && !self.gui.panel.space.prefs.continuous
            && !self.gui.panel.share.active()
            && !engine.gpu_profiling()
            && engine.editor_settled()
    }
    pub fn can_hold(&self, engine: &Engine, viewport: [u32; 4]) -> bool {
        self.resting()
            && self.can_rest(engine)
            && self.still.last == Some(View::read(engine, viewport))
    }

    pub fn wake(&mut self) {
        self.still.clear();
        self.still.watch = None;
        if self.resting() {
            self.gui.panel.rates = Default::default();
            self.gui.drawn = None;
            self.still.skip_interval = true;
        }
    }
    pub fn rendered(&mut self, engine: &Engine, viewport: [u32; 4], sample: bool) {
        #[cfg(luma_editor_check)]
        {
            self.still.renders += 1;
        }
        if !sample || !self.can_rest(engine) {
            self.wake();
        } else if self.still.push(View::read(engine, viewport)) {
            self.gui.panel.rates.standby = true;
            self.gui.drawn = None;
        }
    }
    // The slot script keeps its ordinary 200ms hot-reload poll. Polling a
    // file need not acquire a drawable. D1 documents use no heartbeat.
    pub fn schedule_standby(
        &mut self,
        window: &Window,
        events: &winit::event_loop::ActiveEventLoop,
        script: &luma_engine::script::Script,
        engine: &Engine,
    ) {
        use winit::event_loop::ControlFlow;
        if !self.can_hold(engine, self.viewport(window)) {
            self.wake();
            window.request_redraw();
            return;
        }
        let now = Instant::now();
        let mut next = self.still.repaint;
        if next.is_some_and(|t| t <= now) {
            self.still.repaint = None;
            self.gui.drawn = None;
            window.request_redraw();
            return;
        }
        if !self.is_document() && !self.dirty() && !engine.showing_model() {
            let due = self.still.watch.get_or_insert(now);
            if *due <= now {
                *due = now + Duration::from_millis(200);
                if script.editor_changed() {
                    self.wake();
                    window.request_redraw();
                    return;
                }
            }
            next = Some(next.map_or(*due, |t| t.min(*due)));
        }
        // Only the test driver listens for lines on a pipe. Keep those
        // reachable without acquiring a surface or redrawing while asleep.
        #[cfg(luma_editor_check)]
        {
            let due = now + Duration::from_millis(50);
            next = Some(next.map_or(due, |t| t.min(due)));
        }
        if let Some(t) = next {
            events.set_control_flow(ControlFlow::WaitUntil(t))
        }
    }
}
#[test]
fn standby_converges_and_restarts_on_changes() {
    let mut t = Standby::default();
    let mut v = View {
        camera: Viewpoint {
            eye: [0., 1., 3.],
            target: [0.; 3],
            fov: 54.,
        },
        scene: (false, 1, 7),
        options: [false; OptionKey::ALL.len()],
        viewport: [3, 0, 600, 320],
        uploads: 0,
    };
    for i in 0..SETTLE {
        assert_eq!(t.push(v), i == SETTLE - 1);
    }
    v.uploads += 1;
    assert!(!t.push(v));
    for _ in 0..SETTLE {
        t.push(v);
    }
    v.camera.eye[0] += 1e-9;
    assert!(!t.push(v));
    for _ in 0..SETTLE {
        t.push(v);
    }
    v.options[0] = true;
    assert!(!t.push(v));
    for _ in 0..SETTLE {
        t.push(v);
    }
    v.scene.1 += 1;
    assert!(!t.push(v));
    t.clear();
    assert_eq!(t.stable, 0);
}
