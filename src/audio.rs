//! Scene-owned emitters, one shared Kira mixer. All I/O and spatial control
//! stays outside the real-time callback. Sources are resident short PCM clips.
#[cfg(any(feature = "audio-check", test))]
mod trace;
mod wav;
#[cfg(feature = "audio-check")]
pub use trace::sound_trace;

use crate::scene::{Object, Playback, Scene, Sound};
use glam::Vec3;
use kira::{
    AudioManager, DefaultBackend, Tween,
    backend::Backend,
    sound::{
        PlaybackState,
        static_sound::{StaticSoundData, StaticSoundHandle},
    },
};
use std::{collections::HashMap, time::Duration};

/// Called between sampling the skeleton and advancing its clocks.
pub(crate) fn sample(sounds: &mut [Sound], entity: hecs::Entity, playback: &Playback) {
    for sound in sounds {
        if sound.follow == Some(entity)
            && let Some(clip) = &sound.clip
        {
            sound.sample = playback.audio(clip);
        }
    }
}

fn ramp() -> Tween {
    Tween {
        duration: Duration::from_millis(16),
        ..Default::default()
    }
}

fn warn(message: &str) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::warn_1(&message.into());
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{message}");
}

#[derive(Clone, Copy, Debug)]
struct Target {
    pan: f32,
    db: f32,
    phase: f64,
    speed: f64,
}

impl Target {
    fn for_sound(s: &Sound, scene: &Scene) -> Option<Self> {
        let (phase, speed, weight) = if s.clip.is_some() {
            s.sample?
        } else {
            (0., 1., 1.)
        };
        if speed <= 0. || weight <= 0. {
            return None;
        }
        let (pan, gain) = if let Some(entity) = s.follow {
            let obj = scene.world.get::<&Object>(entity).ok()?;
            let eye = scene.camera.eye;
            let v = ((obj.position - scene.origin) - eye.as_dvec3()).as_vec3();
            let forward = (scene.camera.focus - eye).normalize_or_zero();
            let right = forward.cross(Vec3::Y).normalize_or_zero();
            // Inverse distance in the far field, smooth within 6 m. Centre
            // sources right at the ear to avoid a sudden pan at a crossing.
            let distance = v.length();
            let pan = v.dot(right) / distance.max(0.5);
            (
                pan.clamp(-1., 1.),
                (1. + distance * distance / 36.).sqrt().recip(),
            )
        } else {
            (0., 1.)
        };
        Some(Self {
            pan,
            db: 20. * (gain * weight).clamp(0.001, 1.).log10(),
            phase,
            // Bound work in Kira's variable-rate resampler for extreme game speeds.
            speed: speed.min(8.),
        })
    }
}

struct Voice {
    handle: StaticSoundHandle,
    target: Target,
    seen: bool,
}

impl Voice {
    fn steer(&mut self, target: Target, bound: bool, period: f64) {
        let old = self.target;
        let h = &mut self.handle;
        if old.pan != target.pan {
            h.set_panning(target.pan, ramp());
        }
        if old.db != target.db {
            h.set_volume(target.db, ramp());
        }
        if bound {
            // Correct slow drift without seeking on every video frame. A
            // large discontinuity (e.g. tab suspension) starts from a new phase.
            let delta =
                (target.phase - h.position() + period * 0.5).rem_euclid(period) - period * 0.5;
            let mut rate = target.speed;
            if delta.abs() > 0.18 * rate.max(1.) {
                h.seek_to(target.phase.rem_euclid(period));
            } else if delta.abs() > 0.05 * rate {
                rate += delta.clamp(-rate * 0.03, rate * 0.03);
            }
            if self.target.speed != rate {
                h.set_playback_rate(rate, ramp());
            }
            self.target = Target {
                speed: rate,
                ..target
            };
        } else {
            self.target = target;
        }
        self.seen = true;
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        self.handle.stop(ramp());
    }
}

enum Asset {
    Pending,
    Ready(Box<StaticSoundData>),
    Failed,
}

#[derive(Default)]
struct Library {
    files: HashMap<String, Asset>,
    requests: Vec<String>,
    generation: u64,
}

impl Library {
    fn get(&mut self, path: &str) -> Option<&StaticSoundData> {
        if !self.files.contains_key(path) {
            self.requests.push(path.into());
            self.files.insert(path.into(), Asset::Pending);
        }
        match self.files.get(path) {
            Some(Asset::Ready(data)) => Some(data),
            _ => None,
        }
    }

    fn provide(
        &mut self,
        generation: u64,
        path: &str,
        load: impl FnOnce() -> Result<StaticSoundData, String>,
    ) {
        // A reloaded scene may have started a new request for the same path.
        if generation == self.generation
            && let Some(asset @ Asset::Pending) = self.files.get_mut(path)
        {
            *asset = match load() {
                Ok(data) => Asset::Ready(Box::new(data)),
                Err(e) => {
                    warn(&format!("Audio {path}: {e}"));
                    Asset::Failed
                }
            };
        }
    }
}

struct Mixer<B: Backend> {
    manager: AudioManager<B>,
    library: Library,
    voices: HashMap<u32, Voice>,
    paused: bool,
}

impl<B: Backend> Mixer<B> {
    fn new(manager: AudioManager<B>) -> Self {
        Self {
            manager,
            library: Library::default(),
            voices: HashMap::new(),
            paused: false,
        }
    }

    fn pause(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        for v in self.voices.values_mut() {
            if paused {
                v.handle.pause(ramp());
            } else {
                v.handle.resume(ramp());
            }
        }
    }

    fn update(&mut self, scene: &mut Scene) {
        if self.library.generation != scene.audio_generation {
            self.voices.clear();
            self.library.files.retain(|path, file| {
                matches!(file, Asset::Ready(_)) && scene.sounds.iter().any(|s| &s.path == path)
            });
            self.library.requests.clear();
            self.library.generation = scene.audio_generation;
        }
        if self.paused {
            return;
        }
        for v in self.voices.values_mut() {
            v.seen = false;
        }
        let mut finished = Vec::new();
        for s in &scene.sounds {
            let Some(data) = self.library.get(&s.path) else {
                if matches!(self.library.files.get(&s.path), Some(Asset::Failed)) {
                    finished.push(s.id);
                }
                continue;
            };
            let Some(target) = Target::for_sound(s, scene) else {
                continue;
            };
            let period = data.duration().as_secs_f64();
            let bound = s.clip.is_some();
            if let Some(v) = self.voices.get_mut(&s.id) {
                if v.handle.state() == PlaybackState::Stopped {
                    finished.push(s.id);
                } else {
                    v.steer(target, bound, period);
                }
                continue;
            }
            let mut data = data
                .start_position(target.phase.rem_euclid(period))
                .playback_rate(target.speed)
                .volume(target.db)
                .panning(target.pan)
                .fade_in_tween(ramp());
            if s.looping || bound {
                data = data.loop_region(..);
            }
            match self.manager.play(data) {
                Ok(handle) => {
                    self.voices.insert(
                        s.id,
                        Voice {
                            handle,
                            target,
                            seen: true,
                        },
                    );
                }
                Err(e) => {
                    warn(&format!("Audio {}: {e}", s.path));
                    finished.push(s.id);
                }
            }
        }
        self.voices.retain(|_, voice| voice.seen);
        if !finished.is_empty() {
            scene.sounds.retain(|s| !finished.contains(&s.id));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct Loaded {
    generation: u64,
    path: String,
    data: Result<StaticSoundData, String>,
}

#[derive(Default)]
pub(crate) struct Output {
    enabled: bool,
    paused: bool,
    mixer: Option<Mixer<DefaultBackend>>,
    #[cfg(not(target_arch = "wasm32"))]
    opening: Option<std::thread::JoinHandle<Result<AudioManager, String>>>,
    #[cfg(all(not(target_arch = "wasm32"), any(test, feature = "audio-check")))]
    pub(crate) silent_master: bool,
    #[cfg(not(target_arch = "wasm32"))]
    jobs: Vec<std::sync::mpsc::Receiver<Loaded>>,
}

impl Output {
    #[cfg(all(target_os = "macos", feature = "audio-check"))]
    pub fn playing_sources(&self) -> usize {
        self.mixer.as_ref().map_or(0, |m| {
            m.voices
                .values()
                .filter(|v| v.handle.state() == PlaybackState::Playing)
                .count()
        })
    }

    pub fn enable(&mut self) {
        self.enabled = true;
        // Web Audio must open synchronously in the user gesture.
        #[cfg(target_arch = "wasm32")]
        self.connect();
    }

    fn connect(&mut self) {
        if self.mixer.is_some() || !self.enabled {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        let result = AudioManager::new(Default::default());
        // Device enumeration can take longer than a second on a cold Mac.
        // Do not block a single render waiting for it.
        #[cfg(not(target_arch = "wasm32"))]
        let result = if let Some(job) = &self.opening {
            if !job.is_finished() {
                return;
            }
            self.opening
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("Audio device thread failed".into()))
        } else {
            #[cfg(any(test, feature = "audio-check"))]
            let silent = self.silent_master;
            match std::thread::Builder::new()
                .name("Luma audio device".into())
                .spawn(move || {
                    let settings = kira::AudioManagerSettings::<DefaultBackend>::default();
                    #[cfg(any(test, feature = "audio-check"))]
                    let settings = if silent {
                        kira::AudioManagerSettings {
                            main_track_builder: settings
                                .main_track_builder
                                .volume(kira::Decibels::SILENCE),
                            ..settings
                        }
                    } else {
                        settings
                    };
                    AudioManager::new(settings).map_err(|e| e.to_string())
                }) {
                Ok(job) => {
                    self.opening = Some(job);
                    return;
                }
                Err(e) => Err(e.to_string()),
            }
        };
        match result {
            Ok(manager) => self.mixer = Some(Mixer::new(manager)),
            Err(e) => {
                self.enabled = false;
                warn(&format!("Audio unavailable: {e}"));
            }
        }
    }

    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
        if paused && let Some(mixer) = &mut self.mixer {
            mixer.pause(true);
        }
    }

    pub fn update(&mut self, scene: &mut Scene, covered: bool) {
        #[cfg(not(target_arch = "wasm32"))]
        if !scene.sounds.is_empty() && !covered && !self.paused {
            self.connect();
        }
        let Some(mixer) = &mut self.mixer else {
            // Do not replay a backlog of transient events at browser unlock
            // or let it grow without bound when there is no output device.
            if !self.enabled {
                scene.sounds.retain(|s| s.looping || s.clip.is_some());
            }
            return;
        };
        mixer.pause(self.paused || covered);
        mixer.update(scene);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.jobs.retain(|rx| {
                loop {
                    use std::sync::mpsc::TryRecvError;
                    match rx.try_recv() {
                        Ok(job) => mixer
                            .library
                            .provide(job.generation, &job.path, || job.data),
                        Err(TryRecvError::Empty) => break true,
                        Err(TryRecvError::Disconnected) => break false,
                    }
                }
            });
            if !mixer.library.requests.is_empty() {
                let paths = std::mem::take(&mut mixer.library.requests);
                let generation = mixer.library.generation;
                let (tx, rx) = std::sync::mpsc::channel();
                self.jobs.push(rx);
                std::thread::spawn(move || {
                    for path in paths {
                        let data = wav::read(&path);
                        if tx
                            .send(Loaded {
                                generation,
                                path,
                                data,
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                });
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn next(&mut self) -> Option<String> {
        self.mixer.as_mut()?.library.requests.pop()
    }
    #[cfg(target_arch = "wasm32")]
    pub fn provide(&mut self, generation: u64, path: &str, bytes: &[u8]) {
        if let Some(mixer) = &mut self.mixer {
            mixer
                .library
                .provide(generation, path, || wav::decode(bytes));
        }
    }
}
