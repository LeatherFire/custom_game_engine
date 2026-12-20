//! Metal doğrulaması. Örnek dizininden `cargo run --release --example check -- OUT_DIR`.
//! TS paketlerini önceden üretin. Okuma ve PNG kayıtları oyun süresine girmez.
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Amber kare karşılaştırması macOS ve Metal gerektirir.");
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    metal::run()
}

#[cfg(target_os = "macos")]
mod metal {
    use amber::Amber;
    use luma_engine::{Engine, Player};
    use std::{
        collections::BTreeMap,
        fmt::Write,
        fs,
        path::{Path, PathBuf},
        sync::mpsc,
        time::Instant,
    };
    use wgpu::*;

    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    const FRAMES: usize = 32;
    const DT: f32 = 1. / 60.;
    const SIZE: Extent3d = Extent3d {
        width: 640,
        height: 360,
        depth_or_array_layers: 1,
    };

    fn packets(file: &Path) -> Result<Vec<Vec<f32>>> {
        let bytes = fs::read(file)?;
        let mut rest = bytes.as_slice();
        let mut packets = Vec::with_capacity(FRAMES);
        for _ in 0..FRAMES {
            let (head, data) = rest.split_at_checked(4).ok_or("TS öneki eksik")?;
            let count = u32::from_le_bytes(head.try_into()?) as usize;
            let (values, tail) = data.split_at_checked(count * 4).ok_or("TS paketi eksik")?;
            packets.push(
                values
                    .chunks_exact(4)
                    .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
                    .collect(),
            );
            rest = tail;
        }
        if !rest.is_empty() {
            return Err("32 kareden sonra beklenmedik veri".into());
        }
        Ok(packets)
    }

    fn save(engine: &Engine, output: &Texture, path: &Path) -> Result<()> {
        let stride = SIZE.width * 4;
        assert!(stride.is_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT));
        let staging = engine.device.create_buffer(&BufferDescriptor {
            label: Some("Amber RGBA"),
            size: u64::from(stride) * u64::from(SIZE.height),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &staging,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            SIZE,
        );
        engine.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(MapMode::Read, move |status| {
            let _ = tx.send(status);
        });
        engine.device.poll(PollType::Wait)?;
        rx.recv()??;
        image::save_buffer(
            path,
            &slice.get_mapped_range(),
            SIZE.width,
            SIZE.height,
            image::ColorType::Rgba8,
        )?;
        staging.unmap();
        Ok(())
    }

    struct Snapshot {
        positions: BTreeMap<u32, [f64; 3]>,
        sounds: usize,
    }

    fn snapshot(engine: &Engine) -> Snapshot {
        let world = engine.world();
        let mut positions = BTreeMap::new();
        world.for_each(|id, pos| {
            assert_eq!(world.position(id), Some(pos));
            assert!(pos.into_iter().all(f64::is_finite));
            assert!(positions.insert(id.get(), pos).is_none());
        });
        assert_eq!(positions.len(), world.len());
        Snapshot {
            positions,
            sounds: world.sound_events() as usize,
        }
    }

    fn compare(distance: f64, rust: &[Snapshot], ts: &[Snapshot]) {
        assert_eq!(rust.len(), FRAMES);
        assert_eq!(ts.len(), FRAMES);
        let initial = &rust[0].positions;
        let mut collected = false;
        for (frame, (a, b)) in rust.iter().zip(ts).enumerate() {
            assert_eq!(a.sounds, b.sounds, "{distance} m · adım {frame}");
            // Tek ödül kaybolduğu karede ses kaydı gelmeli ve aynı kalmalı.
            collected |= a.positions.len() < initial.len();
            assert_eq!(a.sounds, usize::from(collected), "Ödül sesi · adım {frame}");
            assert_eq!(a.positions.len() + a.sounds, initial.len());
            assert_eq!(
                a.positions.len(),
                b.positions.len(),
                "{distance} m · adım {frame}"
            );
            for (id, p) in &a.positions {
                let q = b.positions.get(id).expect("TS sahnesinde nesne eksik");
                assert!(
                    p.iter().zip(q).all(|(a, b)| (a - b).abs() < 1e-6),
                    "{distance} m · adım {frame} · nesne {id} · Rust {p:?} · TS {q:?}"
                );
            }
        }
        assert!(collected, "Ödül silinmedi");
        assert!(
            rust[FRAMES - 1].positions[&2][0] > initial[&2][0],
            "Top sağa ilerlemedi"
        );
    }

    fn play(
        dir: &Path,
        distance: f64,
        ts: Option<&[Vec<f32>]>,
        rows: &mut String,
        timings: &mut String,
    ) -> Result<Vec<Snapshot>> {
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::METAL,
            ..Default::default()
        });
        let mut engine = pollster::block_on(Engine::new(&instance, None, SIZE.width, SIZE.height))?;
        engine.set_gpu_profiling(true);
        assert_eq!(engine.format, TextureFormat::Rgba8UnormSrgb);
        let output = engine.device.create_texture(&TextureDescriptor {
            label: Some("Amber Metal"),
            size: SIZE,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: engine.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = output.create_view(&Default::default());
        let name = if ts.is_some() { "ts" } else { "rust" };
        let mut player = ts.is_none().then(|| Player::new(Amber::new(distance)));
        let mut states = Vec::with_capacity(FRAMES);
        let (mut prepare, mut apply) = (0., 0.);
        for frame in 0..FRAMES {
            let times = if let Some(player) = &mut player {
                let start = Instant::now();
                let commands = player.prepare(&engine, [0.; 4], [8., -1., -1., 0.], DT)?;
                let ready = Instant::now();
                engine.apply_commands(commands)?;
                let done = Instant::now();
                let p = (ready - start).as_secs_f64() * 1e6;
                let a = (done - ready).as_secs_f64() * 1e6;
                prepare += p;
                apply += a;
                format!("{p:.6}\t{a:.6}")
            } else {
                "NA\tNA".to_owned()
            };
            let packet = ts.map_or(&[][..], |packets| packets[frame].as_slice());
            engine.render(&view, packet, [0.; 4], DT)?;
            // Ölçüm yuvalarının dolup örnek düşürmesini önle. Canlı FPS deneyi değil.
            engine.finish_gpu_profile()?;
            let state = snapshot(&engine);
            let [x, y, z] = state.positions[&2];
            writeln!(
                rows,
                "{distance}\t{name}\t{frame}\t{}\t{}\t{x:.12}\t{y:.12}\t{z:.12}\t{times}",
                state.positions.len(),
                state.sounds
            )?;
            states.push(state);
            if matches!(frame, 0 | 15 | 31) {
                save(
                    &engine,
                    &output,
                    &dir.join(format!("{distance}-{name}-{frame}.png")),
                )?;
            }
        }
        let cpu = if ts.is_none() {
            format!(
                "{:.6}\t{:.6}",
                prepare / FRAMES as f64,
                apply / FRAMES as f64
            )
        } else {
            "NA\tNA".to_owned()
        };
        let gpu = match engine.gpu_profile() {
            Some(p) => format!(
                "{}\t{}\t{:.6}\t{:.6}",
                p.frames, p.skipped, p.span_ms, p.p95_ms
            ),
            None => "NA\tNA\tNA\tNA".to_owned(),
        };
        writeln!(timings, "{distance}\t{name}\t{FRAMES}\t{cpu}\t{gpu}")?;
        Ok(states)
    }

    pub fn run() -> Result<()> {
        let dir = PathBuf::from(std::env::args_os().nth(1).ok_or("OUT_DIR gerekli")?);
        let mut rows = String::from(
            "distance\tlanguage\tframe\tobjects\tsounds\tx\ty\tz\tprepare_us\tapply_us\n",
        );
        let mut timings = String::from(
            "distance\tlanguage\tframes\tprepare_us\tapply_us\tgpu_frames\tgpu_skipped\tgpu_span_ms\tgpu_p95_ms\n",
        );
        for distance in [0., 100_000.] {
            let input = packets(&dir.join(format!("{distance}.bin")))?;
            let rust = play(&dir, distance, None, &mut rows, &mut timings)?;
            let ts = play(&dir, distance, Some(&input), &mut rows, &mut timings)?;
            compare(distance, &rust, &ts);
        }
        fs::write(dir.join("native.tsv"), rows)?;
        fs::write(dir.join("native-timing.tsv"), &timings)?;
        print!("{timings}");
        Ok(())
    }
}
