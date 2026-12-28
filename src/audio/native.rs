//! Native device recovery and bounded WAV loading. CPAL already routes normal
//! default-output changes. Intervene only when the callbacks actually stop.
use super::*;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::Instant,
};

type Decoded = (String, Result<StaticSoundData, String>);

struct Batch {
    generation: u64,
    cancelled: Arc<AtomicBool>,
    results: Receiver<Decoded>,
}

#[derive(Default)]
pub(super) struct Device {
    pub(super) opening: Option<JoinHandle<Result<AudioManager, String>>>,
    retry_after: Option<Instant>,
    failures: u32,
    last_callback: Option<Instant>,
    saved: Library,
    batch: Option<Batch>,
}

impl Device {
    pub(super) fn reset_clock(&mut self) {
        self.last_callback = None;
    }

    fn stalled(&mut self, now: Instant, active: bool, progress: bool) -> bool {
        if !active {
            self.last_callback = None;
            return false;
        }
        if progress {
            self.last_callback = Some(now);
            self.failures = 0;
            return false;
        }
        // Allow Kira to restore its own stream first. An idle or covered game
        // cannot trigger a reconnect when the first visible frame arrives.
        now.saturating_duration_since(*self.last_callback.get_or_insert(now))
            >= Duration::from_secs(2)
    }

    fn failed(&mut self, now: Instant, error: &str) {
        let delay = 1 << self.failures.min(3);
        self.retry_after = Some(now + Duration::from_secs(delay));
        self.failures = self.failures.saturating_add(1);
        warn(&format!(
            "Audio unavailable: {error}. Retrying in {delay}s."
        ));
    }

    // Keep at most one file worker and one completed file in flight. On a scene
    // change discard the old batch before starting another, even under slow I/O.
    fn collect(batch_slot: &mut Option<Batch>, library: &mut Library) {
        if let Some(batch) = batch_slot {
            if batch.generation != library.generation {
                batch.cancelled.store(true, Ordering::Relaxed);
            }
            loop {
                match batch.results.try_recv() {
                    Ok((path, data)) => library.provide(batch.generation, &path, || data),
                    Err(TryRecvError::Empty) => return,
                    Err(TryRecvError::Disconnected) => break,
                }
            }
            *batch_slot = None;
        }
    }

    pub(super) fn read_files(&mut self, library: &mut Library, root: Option<&std::path::Path>) {
        Self::collect(&mut self.batch, library);
        if self.batch.is_some() || library.requests.is_empty() {
            return;
        }
        let root = root.map(std::path::Path::to_path_buf);
        let paths = std::mem::take(&mut library.requests);
        let (tx, results) = mpsc::sync_channel(1);
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = cancelled.clone();
        match thread::Builder::new()
            .name("Luma WAV".into())
            .spawn(move || {
                for path in paths {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let data = if let Some(base) = &root {
                        wav::read_at(base, &path)
                    } else {
                        wav::read(&path)
                    };
                    if tx.send((path, data)).is_err() {
                        break;
                    }
                }
            }) {
            Ok(_) => {
                self.batch = Some(Batch {
                    generation: library.generation,
                    cancelled,
                    results,
                })
            }
            Err(error) => {
                warn(&format!("Audio loader: {error}"));
                library
                    .files
                    .retain(|_, asset| !matches!(asset, Asset::Pending));
            }
        }
    }
}

impl Output {
    fn disconnected(&mut self, scene: &mut Scene) {
        let Some(mixer) = self.mixer.take() else {
            return;
        };
        if mixer.library.generation == scene.audio_generation {
            scene.sounds.retain_mut(|source| {
                if !source.looping && source.clip.is_none() {
                    return false;
                }
                if source.looping
                    && let Some(voice) = mixer.voices.get(&source.id)
                {
                    source.resume_at = voice.handle.position();
                }
                true
            });
            // Pending reads still belong to this generation. Clip phases will
            // come from the current animation pose when the device returns.
            self.native.saved = mixer.library;
        }
        self.native.last_callback = None;
    }

    pub(super) fn poll_device(&mut self, scene: &mut Scene, paused: bool) {
        let active = !paused && !scene.sounds.is_empty();
        let now = Instant::now();
        if let Some(mixer) = &mut self.mixer {
            let backend = mixer.manager.backend_mut();
            let mut progress = false;
            while backend.pop_cpu_usage().is_some() {
                progress = true;
            }
            // Kira has already handled these. Do not open a second stream in
            // response to a normal device-change notification or an underrun.
            while backend.pop_error().is_some() {}
            if !self.native.stalled(now, active, progress) {
                return;
            }
            self.disconnected(scene);
            warn("Audio callbacks stopped. Reopening the default output.");
        }

        self.native.saved.sync(scene);
        Device::collect(&mut self.native.batch, &mut self.native.saved);
        if let Some(job) = &self.native.opening {
            if !job.is_finished() {
                return;
            }
            let result = self
                .native
                .opening
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("Audio device thread failed".into()));
            match result {
                Ok(manager) => {
                    let mut mixer = Mixer::new(manager);
                    mixer.library = std::mem::take(&mut self.native.saved);
                    self.mixer = Some(mixer);
                    self.native.retry_after = None;
                }
                Err(error) => self.native.failed(now, &error),
            }
            return;
        }
        if !active || self.native.retry_after.is_some_and(|at| now < at) {
            return;
        }
        // Cold CoreAudio enumeration can take more than a second.
        #[cfg(any(test, feature = "audio-check"))]
        let silent = self.silent_master;
        let job = thread::Builder::new()
            .name("Luma audio device".into())
            .spawn(move || {
                let settings = kira::AudioManagerSettings::<LiveBackend>::default();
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
            });
        match job {
            Ok(job) => self.native.opening = Some(job),
            Err(error) => self.native.failed(now, &error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_reroute_and_long_pause_do_not_reopen_a_running_device() {
        let mut device = Device::default();
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        assert!(!device.stalled(t, true, true));
        assert!(!device.stalled(at(1400), true, false));
        assert!(!device.stalled(at(1500), true, true));
        assert!(!device.stalled(at(1800), false, false));
        assert!(!device.stalled(at(600_000), true, false));
        assert!(!device.stalled(at(601_999), true, false));
        assert!(device.stalled(at(602_000), true, false));
        for seconds in [1, 2, 4, 8, 8] {
            device.failed(t, "simulated");
            assert_eq!(device.retry_after, Some(t + Duration::from_secs(seconds)));
        }
        assert!(!device.stalled(at(603_000), true, true));
        assert_eq!(device.failures, 0);
        eprintln!(
            "S02 · simulated 1.5 s reroute + 600 s pause · no reconnect · 2 s stall detected · backoff 1/2/4/8/8 s"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "opens a muted default CoreAudio stream twice, never changes the system output"]
    fn reconnect_keeps_ambient_phase_and_rejoins_the_current_pose() {
        let mut scene = Scene::default();
        let mut script = crate::script::Script::with_scene(19).unwrap();
        scene
            .apply(&script.frame(1. / 60., 0., [0.; 4]).unwrap())
            .unwrap();
        let mut output = Output {
            enabled: true,
            silent_master: true,
            ..Default::default()
        };
        // Inject a failed opening and check that a frame during backoff
        // cannot start a second (or a blocking) attempt.
        output.native.opening = Some(thread::spawn(|| Err("simulated missing device".into())));
        let start = Instant::now();
        let wait = |out: &mut Output, s: &mut Scene, phase: f64| {
            for sound in &mut s.sounds {
                if sound.clip.is_some() {
                    sound.sample = Some((phase, 1., 1.));
                }
            }
            let until = Instant::now() + Duration::from_secs(7);
            loop {
                out.update(s, false, 1. / 60.);
                if let Some(m) = &mut out.mixer
                    && m.voices.len() == 4
                    && m.voices.values().all(|v| v.handle.position() > 0.)
                {
                    assert_eq!(m.manager.main_track().num_sounds(), 4);
                    assert_eq!(m.library.files.len(), 3);
                    return;
                }
                assert!(Instant::now() < until, "CoreAudio did not recover");
                thread::sleep(Duration::from_millis(5));
            }
        };
        wait(&mut output, &mut scene, 0.);
        let first = start.elapsed();
        assert!(first >= Duration::from_secs(1));
        thread::sleep(Duration::from_millis(180));
        output.update(&mut scene, false, 1. / 60.);
        let loaded = |library: &Library| {
            let Some(Asset::Ready(data)) = library.files.get("assets/audio/water.wav") else {
                panic!()
            };
            data.frames.clone()
        };
        let frames = loaded(&output.mixer.as_ref().unwrap().library);
        // Drive the same loss path as an absent callback. Physical device
        // selection is deliberately left to the user and to CoreAudio.
        let now = Instant::now();
        assert!(
            output
                .native
                .stalled(now + Duration::from_secs(3), true, false)
        );
        output.disconnected(&mut scene);
        assert!(output.mixer.is_none());
        let lost = Instant::now();
        wait(&mut output, &mut scene, 1.);
        let second = lost.elapsed();
        let mixer = output.mixer.as_ref().unwrap();
        assert!(Arc::ptr_eq(&frames, &loaded(&mixer.library)));
        let mut positions = vec![];
        for sound in &scene.sounds {
            let p = mixer.voices[&sound.id].handle.position();
            let initial = if sound.looping {
                assert!(sound.resume_at > 0.1);
                sound.resume_at
            } else {
                1.
            };
            assert!((p - initial).abs() < 0.15, "{p} vs {initial}");
            positions.push(p);
        }
        thread::sleep(Duration::from_millis(90));
        for (s, p) in scene.sounds.iter().zip(&positions) {
            assert!(mixer.voices[&s.id].handle.position() > *p);
        }
        eprintln!(
            "S02 · CoreAudio muted · simulated initial failure → first active {first:?} · forced reopen {second:?} · 4 advancing · reused water PCM · initial positions {positions:?}"
        );
        scene.apply(&[0.; 16]).unwrap();
        output.update(&mut scene, false, 1. / 60.);
        thread::sleep(Duration::from_millis(150));
        let mixer = output.mixer.as_mut().unwrap();
        assert!(mixer.library.files.is_empty() && mixer.voices.is_empty());
        assert_eq!(mixer.manager.main_track().num_sounds(), 0);
    }
}
