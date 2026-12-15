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
