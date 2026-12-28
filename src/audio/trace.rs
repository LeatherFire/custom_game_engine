//! Drive the same Kira renderer with a deterministic output clock, no device.
use super::*;
use kira::{AudioManagerSettings, backend::Renderer};
use std::convert::Infallible;

struct Sink(Option<Renderer>);
impl Backend for Sink {
    type Settings = ();
    type Error = Infallible;
    fn setup(_: (), _: usize) -> Result<(Self, u32), Infallible> {
        Ok((Self(None), 48000))
    }
    fn start(&mut self, renderer: Renderer) -> Result<(), Infallible> {
        self.0 = Some(renderer);
        Ok(())
    }
}

impl Mixer<Sink> {
    fn offline() -> Self {
        Self::new(AudioManager::new(AudioManagerSettings::default()).unwrap())
    }

    fn write(&mut self, samples: &mut [f32]) {
        let renderer = self.manager.backend_mut().0.as_mut().unwrap();
        renderer.on_start_processing();
        renderer.process(samples, 2);
    }
}

/// Record the live game scene without a device. No extra mixer, file reads
/// or sample buffers exist in player builds. For offline checks, supply one
/// stereo buffer per render, at 48 kHz (1600 floats for a 1/60 second step).
#[cfg(all(feature = "audio-check", target_os = "macos"))]
pub(super) struct Recording(Mixer<Sink>);

#[cfg(all(feature = "audio-check", target_os = "macos"))]
impl crate::Engine {
    pub fn enable_offline_audio(&mut self) {
        self.audio.offline = Some(Recording(Mixer::offline()));
    }

    /// Diagnostic only. Read the mixer after the current block. This never
    /// starts a device or changes parameter interpolation.
    pub fn offline_voice_targets(&self) -> Vec<(u32, &str, f64, f32)> {
        let Some(Recording(mixer)) = &self.audio.offline else {
            return Vec::new();
        };
        self.game
            .sounds
            .iter()
            .filter_map(|s| {
                let v = mixer.voices.get(&s.id)?;
                Some((s.id, s.path.as_str(), v.target.speed, v.target.db))
            })
            .collect()
    }

    pub fn mix_offline_audio(&mut self, stereo: &mut [f32]) -> Result<(), String> {
        if !stereo.len().is_multiple_of(2) || stereo.is_empty() {
            return Err("Expected interleaved stereo".into());
        }
        let Recording(mixer) = self.audio.offline.as_mut().ok_or("No recording")?;
        let scene = &mut self.game;
        mixer.pause(self.audio.paused || self.show_sample || scene.ui.paused);
        mixer.library.sync(scene);
        // The frame clock is stopped during disk I/O. No simulated latency.
        for sound in &scene.sounds {
            let file = &sound.path;
            if !mixer.library.files.contains_key(file) {
                let data = wav::read(file).map_err(|e| format!("{file}: {e}"))?;
                mixer
                    .library
                    .files
                    .insert(file.clone(), Asset::Ready(Box::new(data)));
            }
        }
        mixer.update(scene);
        mixer.write(stereo);
        Ok(())
    }
}

/// Test-only crane fixture. Each packet advances 1/60 s and emits 800 stereo frames.
#[cfg(feature = "audio-check")]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn sound_trace(
    mut packets: &[u8],
    wings: &[u8],
    water: &[u8],
    wind: &[u8],
) -> Result<Vec<f32>, String> {
    let parts = crate::mesh::load(include_bytes!("../../assets/animation/crane.glb"), |_| None)?;
    let rig = parts[0]
        .skin
        .as_ref()
        .ok_or("Missing crane skeleton")?
        .rig
        .as_ref();
    let mut mixer = Mixer::offline();
    for (path, bytes) in [("wings", wings), ("water", water), ("wind", wind)] {
        mixer.library.files.insert(
            format!("assets/audio/{path}.wav"),
            Asset::Ready(Box::new(wav::decode(bytes)?)),
        );
    }
    let mut scene = Scene::default();
    let mut out = vec![];
    let dt = 1. / 60.;
    while !packets.is_empty() {
        let (head, rest) = packets.split_at_checked(8).ok_or("Truncated S01 header")?;
        let len = u32::from_le_bytes(head[..4].try_into().unwrap()) as usize;
        let (payload, rest) = rest
            .split_at_checked(len.checked_mul(4).ok_or("S01 packet overflow")?)
            .ok_or("Truncated S01 packet")?;
        let commands: Vec<_> = payload
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        packets = rest;
        scene.apply(&commands)?;
        scene.follow_viewer();
        for (entity, p) in scene.world.query_mut::<&mut Playback>() {
            p.prepare([rig].into_iter())?;
            sample(&mut scene.sounds, entity, p);
            p.advance(dt);
        }
        mixer.update(&mut scene);
        if !mixer.library.requests.is_empty() {
            return Err("Unexpected sound file in S01".into());
        }
        let offset = out.len();
        if offset >= 48000 * 2 * 60 {
            return Err("S01 recording too long".into());
        }
        out.resize(offset + 1600, 0.);
        mixer.write(&mut out[offset..]);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
