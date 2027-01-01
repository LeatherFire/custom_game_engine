// Isolated live Metal test. Never compiled in a distributed editor.
// The visible viewport, the panel and the display surface are all real.
use super::{Action, Engine, Live, Result};
use std::{path::PathBuf, time::Instant};
use winit::keyboard::KeyCode;

const SEGMENTS: [(&str, f64); 6] = [
    ("edit", 9.),
    ("studio", 7.),
    ("park", 7.),
    ("drive", 6.),
    ("brake", 4.),
    ("rest", 6.),
];

pub(super) struct Trace {
    output: PathBuf,
    start: Instant,
    enter: Instant,
    last: Instant,
    stage: usize,
    records: Vec<serde_json::Value>,
    duration: Option<f64>,
    long: bool,
    braking: bool,
    #[cfg(feature = "live-check")]
    media_start: f64,
}
impl Trace {
    pub(super) fn new(engine: &mut Engine, document: bool) -> Result<Option<Self>> {
        let Some(dir) = std::env::var_os("LUMA_EDITOR_DRIVE_TRACE") else {
            return Ok(None);
        };
        if !document || engine.frame_generation() {
            return Err("Trace needs --document and real frames".into());
        }
        let output = PathBuf::from(dir);
        std::fs::create_dir(&output)?;
        if engine.gpu_profiling() && !engine.start_gpu_trace() {
            return Err("No GPU trace".into());
        }
        #[cfg(feature = "live-check")]
        crate::presentation_probe::TIMES
            .lock()
            .unwrap()
            .resize(65536, None);
        #[cfg(feature = "live-check")]
        crate::presentation_probe::GPU
            .lock()
            .unwrap()
            .resize(65536, Default::default());
        let start = Instant::now();
        Ok(Some(Self {
            #[cfg(feature = "live-check")]
            media_start: crate::presentation_probe::now(),
            output,
            start,
            enter: start,
            last: start,
            stage: 0,
            long: std::env::var_os("LUMA_EDITOR_LONG_DRIVE").is_some(),
            braking: false,
            records: Vec::with_capacity(6000),
            duration: std::env::var("LUMA_EDITOR_IDLE_SECONDS")
                .ok()
                .and_then(|x| x.parse().ok()),
        }))
    }
    // The Metal handler may run out of order. Join by the HAL's presentation
    // sequence only after the last measured submission. Preserve zero and
    // missing timestamps so a dropped frame is never counted as displayed.
    #[cfg(feature = "live-check")]
    fn finish_display(&mut self) -> Result<()> {
        use crate::presentation_probe::{GPU, TIMES};
        use std::time::Duration;
        let deadline = Instant::now() + Duration::from_secs(2);
        let count = self.records.len();
        loop {
            let times = TIMES.lock().unwrap();
            let gpu = GPU.lock().unwrap();
            if count > times.len() || times[count..].iter().any(Option::is_some) {
                return Err("Unexpected presentation outside the measured route".into());
            }
            let complete = times[..count].iter().all(Option::is_some)
                && gpu[..count]
                    .iter()
                    .all(|span| span.completed == span.submitted);
            if complete || Instant::now() >= deadline {
                for ((row, value), span) in
                    self.records.iter_mut().zip(times.iter()).zip(gpu.iter())
                {
                    let relative = |t: f64| {
                        if t == 0. {
                            0
                        } else {
                            ((t * 1000. - self.media_start) * 1000.).round() as i64
                        }
                    };
                    row["presentedUs"] = serde_json::json!(value.map(relative));
                    row["gpuBuffers"] = serde_json::json!(span.submitted);
                    row["gpuTimed"] = serde_json::json!(span.valid);
                    let valid = span.valid > 0 && span.submitted == span.valid;
                    row["gpuStartUs"] = serde_json::json!(valid.then(|| relative(span.first)));
                    row["gpuEndUs"] = serde_json::json!(valid.then(|| relative(span.last)));
                }
                return Ok(());
            }
            drop(gpu);
            drop(times);
            std::thread::sleep(Duration::from_millis(4));
        }
    }
}
impl Live {
    pub(super) fn trace_drive(
        &mut self,
        wait: Instant,
        acquired: Instant,
        input_sample: Instant,
        dt: f32,
        t: [Instant; 6],
    ) -> Result<bool> {
        let Some(trace) = &mut self.ride_trace else {
            return Ok(false);
        };
        if trace.stage >= SEGMENTS.len() || (trace.duration.is_some() && trace.stage > 0) {
            return Ok(true);
        }
        let [begin, step, scripted, drawn, panel, present] = t;
        if trace.records.is_empty() {
            eprintln!(
                "Trace begins {} us earlier",
                present.duration_since(trace.start).as_micros()
            );
        }
        let age = present.duration_since(trace.enter).as_secs_f64();
        let (phase, limit) = SEGMENTS[trace.stage];
        let starts = [trace.last, begin, step, scripted, drawn, panel];
        let id = self
            .engine
            .editor_vehicle(1)
            .ok_or("Interrupted editor route (vehicle 1 was unloaded)")?;
        let world = self.engine.world();
        let car = world.vehicle(id);
        let mut body_z = None;
        world.for_each(|object, p| {
            if object.get() == id.get() {
                body_z = Some(p[2]);
            }
        });
        let body_z = body_z.ok_or("Missing rendered vehicle pose")?;
        let wall = t
            .into_iter()
            .zip(starts)
            .map(|(b, a)| b.duration_since(a).as_micros() as u64)
            .collect::<Vec<_>>();
        trace.last = present;
        trace.records.push(serde_json::json!({
            "phase":phase, "time":present.duration_since(trace.start).as_micros() as u64,
            "age":(age*1e6) as u64, "us":wall,
            "inputUs":input_sample.duration_since(trace.start).as_micros() as u64,
            "bodyZ":body_z,"simUs":(f64::from(dt)*1e6).round() as u64,
            "stepUs":step.duration_since(trace.start).as_micros() as u64,
            "acquireStartUs":wait.duration_since(trace.start).as_micros() as u64,
            "acquireEndUs":acquired.duration_since(trace.start).as_micros() as u64,
            "surfaceUs":acquired.duration_since(wait).as_micros() as u64,
            "viewport":self.editor.viewport(&self.window), "focus":self.window.has_focus(),
            "gi":self.engine.gi_work(), "reflection":self.engine.reflection_work(),
            "speed":car.map(|v| v.speed), "position":car.map(|v| v.position),
            "braking":trace.braking || phase=="brake"
        }));
        // Six four-second runs fit on the start straight. Brake with the
        // service pedal rather than reversing or resetting the vehicle.
        let extended = phase == "drive" && trace.long;
        let limit = if extended { 24. } else { limit };
        if age < trace.duration.unwrap_or(limit) {
            let brake = age % 4. >= 1.6;
            if extended && trace.braking != brake {
                trace.braking = brake;
                self.trace_key(KeyCode::KeyW, !brake);
                self.trace_key(KeyCode::ArrowLeft, brake);
            }
            return Ok(false);
        }
        eprintln!("editor Metal {phase}: {} frames", trace.records.len());
        trace.stage += 1;
        trace.enter = Instant::now();
        match (trace.duration, trace.stage) {
            (None, 1) => {
                self.editor.trace_studio();
                self.action(Action::Play);
            }
            (None, 2) => {
                self.action(Action::Play);
                self.action(Action::Play);
            }
            (None, 3) => self.trace_key(KeyCode::KeyW, true),
            (None, 4) => {
                trace.braking = false;
                self.trace_key(KeyCode::KeyW, false);
                self.trace_key(KeyCode::ArrowLeft, true);
            }
            (None, 5) => self.trace_key(KeyCode::ArrowLeft, false),
            _ => {
                if self.engine.gpu_profiling() {
                    self.engine.finish_gpu_profile()?;
                    std::fs::write(
                        trace.output.join("passes.tsv"),
                        self.engine.take_gpu_trace().ok_or("Missing timestamps")?,
                    )?;
                }
                #[cfg(feature = "live-check")]
                trace.finish_display()?;
                std::fs::write(
                    trace.output.join("frames.json"),
                    serde_json::to_vec(&trace.records)?,
                )?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn trace_key(&mut self, code: KeyCode, down: bool) {
        self.input.key(code, down, true);
        self.engine.action_code(code, down);
    }
}

// Route simulated pointer events through the real app and egui, not through
// the camera helper. This does not move the user's mouse or send system input.
impl super::App {
    pub(super) fn check_command(&mut self, events: &super::ActiveEventLoop, command: &str) {
        use winit::{
            application::ApplicationHandler,
            dpi::PhysicalPosition,
            event::{DeviceId, ElementState, MouseButton, WindowEvent},
        };

        let Some(live) = self.state.as_mut() else {
            return;
        };
        let device_id = DeviceId::dummy();
        let window = live.window.id();
        let [x, y, width, height] = live.editor.viewport(&live.window);
        let scale = live.window.scale_factor();
        let event = match command {
            // Fixed Retina test layout. The drag starts 36 physical pixels
            // short of the inspector, then travels 240 pixels to its right.
            "look-start" | "look-right" | "look-new" | "look-left" | "look-top" => {
                let dx = match command {
                    "look-start" => width as f64 - 36.,
                    "look-right" => width as f64 + 204.,
                    "look-new" => 540.,
                    _ => 300.,
                };
                let position = if command == "look-top" {
                    PhysicalPosition::new(295. * scale, 56. * scale)
                } else {
                    PhysicalPosition::new(x as f64 + dx, y as f64 + height as f64 * 0.45)
                };
                WindowEvent::CursorMoved {
                    device_id,
                    position,
                }
            }
            "look-down" | "look-up" => WindowEvent::MouseInput {
                device_id,
                state: if command == "look-down" {
                    ElementState::Pressed
                } else {
                    ElementState::Released
                },
                button: MouseButton::Left,
            },
            "look-gas" | "look-coast" => {
                live.trace_key(KeyCode::KeyW, command == "look-gas");
                return;
            }
            _ => {
                if let Some(action) = live.editor.check_session(command, &live.engine) {
                    live.action(action);
                }
                return;
            }
        };
        self.window_event(events, window, event);
    }
}
