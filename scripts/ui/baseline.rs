//! UI02 öncesi ve sonrası aynı kamera ve materyalleri sabit adımlarla çalıştır.
//! Bu dosya iki geçici kopyada da examples/ui_baseline.rs olarak derlenir.
#[allow(dead_code)]
mod support;
use luma_engine::game::{Commands, Object};
use std::{env, fmt::Write, fs, path::PathBuf, time::Instant};

const WIDTH: u32 = 960;
const HEIGHT: u32 = 600;
const WARMUP: usize = 16;
const SAMPLES: usize = 24;

fn main() -> support::Result<()> {
    let mut args = env::args_os().skip(1);
    let out = PathBuf::from(args.next().unwrap());
    let run = args.next().unwrap().into_string().unwrap();
    let mut target = support::Capture::new(WIDTH, HEIGHT)?;
    let mut scene = Commands::default();
    scene.reset();
    scene.camera([1., 2.35, 6.85], [0., 0.96, 0.], 32.);
    scene.sun([-2.8, 3.3, 3.6], 1.);
    scene.spawn(Object::ground());
    scene.spawn(Object::cube().at([-1., 0.7, 0.]).size([1.4; 3]).yaw(0.35));
    scene.spawn(Object::sphere().at([1., 0.8, 0.]).size([1.6; 3]));
    target.engine.apply_commands(&mut scene)?;
    let mut frames = String::new();
    for i in 0..WARMUP + SAMPLES {
        let start = Instant::now();
        target.tick(&[])?;
        target.engine.device.poll(wgpu::PollType::Wait)?;
        let ms = start.elapsed().as_secs_f64() * 1000.;
        if i >= WARMUP {
            writeln!(frames, "{run}\t{}\t{ms:.6}", i - WARMUP)?;
        }
    }
    // İlk koşunun son kare RGB değerleri referanstır. PNG kodlayıcısının
    // oluşturduğu dosya boyutu veya alfa kanalı fark hesabına girmez.
    let rgb: Vec<u8> = target
        .read()?
        .chunks_exact(4)
        .flat_map(|px| [px[0], px[1], px[2]])
        .collect();
    image::save_buffer(
        out.join(format!("{run}.png")),
        &rgb,
        WIDTH,
        HEIGHT,
        image::ColorType::Rgb8,
    )?;
    let reference = image::open(out.join("before-1.png"))?.into_rgb8();
    assert_eq!(reference.dimensions(), (WIDTH, HEIGHT));
    let mut changed = 0;
    let mut max = 0;
    let mut sum = 0_u64;
    for (a, b) in rgb.chunks_exact(3).zip(reference.as_raw().chunks_exact(3)) {
        changed += usize::from(a != b);
        for (x, y) in a.iter().zip(b) {
            let difference = x.abs_diff(*y);
            max = max.max(difference);
            sum += u64::from(difference);
        }
    }
    fs::OpenOptions::new()
        .append(true)
        .open(out.join("frames.tsv"))?
        .write_all(frames.as_bytes())?;
    let mean = sum as f64 / rgb.len() as f64;
    let row = format!("{run}\t{changed}\t{max}\t{mean:.9}\n");
    fs::OpenOptions::new()
        .append(true)
        .open(out.join("rgb.tsv"))?
        .write_all(row.as_bytes())?;
    print!("{row}");
    Ok(())
}

use std::io::Write as _;
