//! CPAL owns one Web Audio stream. Keep its handle so a user gesture can
//! resume that same stream without replacing Kira or reloading the samples.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use kira::backend::{Backend, Renderer, cpal::cpal};

pub(super) struct WebOutput {
    device: cpal::Device,
    config: cpal::StreamConfig,
    stream: Option<cpal::Stream>,
}

impl Backend for WebOutput {
    type Settings = ();
    type Error = String;

    fn setup(_: (), _: usize) -> Result<(Self, u32), String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("No Web Audio output")?;
        let config = device
            .default_output_config()
            .map_err(|e| e.to_string())?
            .config();
        let rate = config.sample_rate;
        Ok((
            Self {
                device,
                config,
                stream: None,
            },
            rate,
        ))
    }

    fn start(&mut self, mut renderer: Renderer) -> Result<(), String> {
        let channels = self.config.channels;
        let stream = self
            .device
            .build_output_stream(
                self.config,
                move |samples: &mut [f32], _| {
                    renderer.on_start_processing();
                    renderer.process(samples, channels);
                },
                |e| super::warn(&format!("Web Audio: {e}")),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        self.stream = Some(stream);
        Ok(())
    }
}

impl WebOutput {
    pub(super) fn run(&self, active: bool) {
        let Some(stream) = &self.stream else { return };
        // On non-threaded WASM the context state is directly observable.
        #[cfg(not(target_feature = "atomics"))]
        {
            let cpal::platform::StreamInner::WebAudio(inner) = stream.as_inner();
            if active && inner.audio_context().state() == web_sys::AudioContextState::Running {
                return;
            }
        }
        let result = if active {
            stream.play()
        } else {
            stream.pause()
        };
        if let Err(error) = result {
            super::warn(&format!("Web Audio: {error}"));
        }
    }
}
