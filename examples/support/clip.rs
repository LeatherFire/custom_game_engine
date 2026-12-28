//! A capture stores the same 30 Hz interval of video and native audio.
//! The two languages use identical UI hit tests and no frame generation.
use super::support::Result;
use luma_engine::Engine;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Child, Command, Stdio},
};

pub fn click(e: &mut Engine, id: &str) -> Result<()> {
    let ui: Value = serde_json::from_str(&e.diagnostic_inventory())?;
    let item = ui["ui"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == id)
        .unwrap_or_else(|| panic!("UI button {id}"));
    let b = &item["bounds"];
    let mid = |i: usize| (b[i].as_f64().unwrap() + b[i + 2].as_f64().unwrap() * 0.5) as f32;
    for event in ["down", "up"] {
        assert!(e.ui_pointer(event, mid(0), mid(1), 0.));
    }
    Ok(())
}

pub struct Clip {
    movie: Option<Child>,
    mix: Vec<f32>,
    targets: Vec<Value>,
}

impl Clip {
    pub fn new(out: &Path, enabled: bool, circuit: bool) -> Result<Self> {
        let scratch = out.join("private");
        fs::create_dir_all(&scratch)?;
        let movie = if enabled {
            Some(
            Command::new("ffmpeg")
                .args([
                    "-n",
                    "-loglevel",
                    "error",
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                    "-s",
                    "1280x720",
                    "-r",
                    "30",
                    "-i",
                    "pipe:0",
                    "-an",
                    "-metadata",
                    if circuit {"comment=Vela GT adapts Car Concept by Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, CC BY 4.0, https://creativecommons.org/licenses/by/4.0/ . Changes and sources: https://github.com/LeatherFire/custom_game_engine/blob/main/assets/vehicles/LICENSE.md"} else {"comment=Regent LX 2001, original Luma sample. Metal renderer and offline Kira mix."},
                    "-vf","scale=out_color_matrix=bt709",
                    "-colorspace","bt709",
                    "-vcodec",
                    "libx264",
                    "-threads",
                    "3",
                    "-pix_fmt",
                    "yuv420p",
                    "-crf",
                    "17",
                    "-movflags",
                    "+faststart",
                ])
                .arg(scratch.join("motion.mp4"))
                .stdin(Stdio::piped())
                .spawn()?,
        )
        } else {
            None
        };

        Ok(Self {
            movie,
            mix: Vec::new(),
            targets: Vec::new(),
        })
    }

    pub fn sound(&mut self, e: &mut Engine, frame: usize) -> Result<()> {
        let mut block = [0_f32; 3200];
        e.mix_offline_audio(&mut block)?;
        if frame >= 10 {
            self.mix.extend_from_slice(&block);
            self.targets.push(json!(e.offline_voice_targets()));
        }
        Ok(())
    }

    pub fn filming(&self) -> bool {
        self.movie.is_some()
    }
    pub fn submit(&mut self, pixels: &[u8]) -> Result<()> {
        if let Some(m) = &mut self.movie {
            m.stdin.as_mut().unwrap().write_all(pixels)?;
        }
        Ok(())
    }

    pub fn finish(self, out: &Path, lang: &str, file: &str) -> Result<()> {
        let scratch = out.join("private");
        let Self {
            mix,
            mut movie,
            targets,
        } = self;
        assert_eq!(mix.len(), targets.len() * 3200);
        assert!(mix.iter().all(|v| v.is_finite() && v.abs() <= 1.));
        let audio = scratch.join(format!("{lang}.f32le"));
        fs::write(&audio, bytemuck::cast_slice(&mix))?;
        fs::write(
            scratch.join(format!("{lang}-sound.json")),
            serde_json::to_vec(&targets)?,
        )?;
        if let Some(mut m) = movie.take() {
            drop(m.stdin.take());
            assert!(m.wait()?.success());
            let ok = Command::new("ffmpeg")
                .args(["-nostdin", "-n", "-loglevel", "error", "-i"])
                .arg(scratch.join("motion.mp4"))
                .args(["-f", "f32le", "-ar", "48000", "-ac", "2", "-i"])
                .arg(audio)
                .args([
                    "-map",
                    "0:v",
                    "-map",
                    "1:a",
                    "-map_metadata",
                    "0",
                    "-c:v",
                    "copy",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "192k",
                    "-movflags",
                    "+faststart",
                ])
                .arg(out.join(file))
                .status()?;
            assert!(ok.success());
        }

        Ok(())
    }
}
