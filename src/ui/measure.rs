//! Metal üzerinden çevrimdışı UI02 ölçümü. Üretim ve normal testlerde sayaç yok.
use super::{Kind, Node};
use crate::{
    Engine,
    game::{Commands, Object},
};
use std::{
    cell::RefCell,
    fmt::Write,
    sync::mpsc,
    time::{Duration, Instant},
};
use wgpu::*;

const WIDTH: u32 = 960;
const HEIGHT: u32 = 600;
const WARMUP: usize = 8;
const SAMPLES: usize = 24;
const BYTES: u64 = 2 * QUERY_SIZE as u64;

thread_local! {
    static TIMER: RefCell<Option<QuerySet>> = const { RefCell::new(None) };
}

// Gerçek egui geçişinde yalnız bu testin o anki sorgusunu kullan.
pub(super) fn timer() -> Option<QuerySet> {
    TIMER.take()
}

fn read(device: &Device, buffer: &Buffer) -> Vec<u8> {
    let (tx, rx) = mpsc::channel();
    let slice = buffer.slice(..);
    slice.map_async(MapMode::Read, move |result| tx.send(result).unwrap());
    device.poll(PollType::Wait).unwrap();
    rx.recv().unwrap().unwrap();
    let bytes = slice.get_mapped_range().to_vec();
    buffer.unmap();
    bytes
}

fn staging(device: &Device, size: u64, usage: BufferUsages) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("UI02 ölçümü"),
        size,
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn pixels(engine: &Engine, target: &Texture) -> Vec<u8> {
    let stride = WIDTH * 4;
    assert!(stride.is_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT));
    let data = staging(
        &engine.device,
        (stride * HEIGHT).into(),
        BufferUsages::MAP_READ,
    );
    let mut encoder = engine.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &data,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        target.size(),
    );
    engine.queue.submit([encoder.finish()]);
    read(&engine.device, &data)
}

struct Gpu {
    queries: QuerySet,
    resolve: Buffer,
    output: Buffer,
}

impl Gpu {
    fn new(device: &Device) -> Self {
        assert!(device.features().contains(Features::TIMESTAMP_QUERY));
        Self {
            queries: device.create_query_set(&QuerySetDescriptor {
                label: Some("UI02"),
                ty: QueryType::Timestamp,
                count: 2,
            }),
            resolve: staging(
                device,
                BYTES,
                BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
            ),
            output: staging(device, BYTES, BufferUsages::MAP_READ),
        }
    }

    fn elapsed(&self, engine: &Engine) -> Option<f64> {
        // Metal'de son fragment zaman damgasını çözmeden önce geçişi bitir.
        engine.device.poll(PollType::Wait).unwrap();
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        encoder.resolve_query_set(&self.queries, 0..2, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.output, 0, BYTES);
        engine.queue.submit([encoder.finish()]);
        let [a, b] = bytemuck::pod_read_unaligned::<[u64; 2]>(&read(&engine.device, &self.output));
        let period = f64::from(engine.queue.get_timestamp_period());
        (a > 0 && b > a && b != u64::MAX && period.is_finite() && period > 0.)
            .then(|| (b - a) as f64 * period * 1e-6)
    }
}

fn draw(engine: &mut Engine, view: &TextureView) {
    engine
        .ui
        .draw(
            &engine.device,
            &engine.queue,
            engine.format,
            view,
            engine.size,
            &engine.game,
        )
        .unwrap();
}

fn screen() -> Node {
    let rows = (0..100).map(|i| {
        Node::new(format!("option-{i}"), Kind::Checkbox)
            .text(format!("Işık kümesi {:03}", i + 1))
            .value(f32::from(i % 3 == 0))
    });
    Node::new("panel", Kind::Panel)
        .width(400.)
        .hidden(true)
        .children([
            Node::new("title", Kind::Heading).text("Görünüm"),
            Node::new("count", Kind::Text).text("Sayaç 000"),
            Node::new("list", Kind::List).height(276.).children(rows),
            Node::new("done", Kind::Button).text("Uygula"),
        ])
}

fn update(engine: &mut Engine, i: usize) {
    let mut commands = Commands::default();
    commands.ui().text("count", format!("Sayaç {i:03}"));
    engine.apply_commands(&mut commands).unwrap();
    assert!(engine.ui_pointer("scroll", 480., 300., 19.));
}

fn full_frame(engine: &mut Engine, view: &TextureView) {
    engine.render(view, &[], [0.; 4], 1. / 60.).unwrap();
    engine.device.poll(PollType::Wait).unwrap();
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.
}

#[test]
#[ignore = "Metal GPU gerekli. TSV dosyası için LUMA_UI_COST tanımlayın."]
fn overlay_cost() {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let mut engine = pollster::block_on(Engine::new(&instance, None, WIDTH, HEIGHT)).unwrap();
    let target = engine.device.create_texture(&TextureDescriptor {
        label: Some("UI02 · 960 × 600"),
        size: Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        dimension: TextureDimension::D2,
        format: engine.format,
        mip_level_count: 1,
        sample_count: 1,
        view_formats: &[],
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
    });
    let view = target.create_view(&Default::default());
    let gpu = Gpu::new(&engine.device);
    let mut scene = Commands::default();
    scene.reset();
    scene.camera([1., 2.35, 6.85], [0., 0.96, 0.], 32.);
    scene.sun([-2.8, 3.3, 3.6], 1.);
    scene.spawn(Object::ground());
    scene.spawn(Object::cube().at([-1., 0.7, 0.]).size([1.4; 3]).yaw(0.35));
    scene.spawn(Object::sphere().at([1., 0.8, 0.]).size([1.6; 3]));
    engine.apply_commands(&mut scene).unwrap();
    for _ in 0..WARMUP {
        full_frame(&mut engine, &view);
    }

    // İki ayrı zamansal kareyi karşılaştırma. Aynı 3B renk ekinde gizli panel
    // hiçbir baytı değiştirmemeli, açılan panel ise gerçekten görünmeli.
    let mut out =
        String::from("mode\tframe\tui_cpu_ms\tui_gpu_ms\tframe_wait_ms\tchanged_pixels\n");
    for mode in ["none", "hidden", "static", "changing"] {
        let visible = matches!(mode, "static" | "changing");
        match mode {
            "hidden" => scene.ui().mount(screen()),
            "static" => scene.ui().hidden("panel", false),
            _ => {}
        }
        engine.apply_commands(&mut scene).unwrap();
        let delta = if mode == "changing" {
            None
        } else {
            let before = pixels(&engine, &target);
            draw(&mut engine, &view);
            let after = pixels(&engine, &target);
            let diff = before
                .chunks_exact(4)
                .zip(after.chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(diff > 0, visible);
            Some(diff)
        };

        let mut valid = 0;
        for i in 0..WARMUP + SAMPLES {
            // Toplamda tek 3B kare ve tek UI geçişi. GPU'nun tamamlanması dahil.
            let start = Instant::now();
            if mode == "changing" {
                update(&mut engine, 2 * i);
            }
            full_frame(&mut engine, &view);
            let total = ms(start.elapsed());
            // İzole geçişte aynı hedefe tekrar çiz. Komut üretimi ve GPU bekleme CPU süresinin dışında.
            if mode == "changing" {
                update(&mut engine, 2 * i + 1);
            }
            TIMER.set(Some(gpu.queries.clone()));
            let start = Instant::now();
            draw(&mut engine, &view);
            let cpu = ms(start.elapsed());
            let submitted = TIMER.take().is_none();
            assert_eq!(submitted, visible);
            let gpu_ms = if submitted {
                gpu.elapsed(&engine)
            } else {
                None
            };
            if i < WARMUP {
                continue;
            }
            valid += usize::from(gpu_ms.is_some());
            let time = gpu_ms.map_or_else(|| "NA".into(), |v| format!("{v:.6}"));
            let changed = delta.map_or_else(|| "NA".into(), |v| v.to_string());
            writeln!(
                out,
                "{mode}\t{}\t{cpu:.6}\t{time}\t{total:.6}\t{changed}",
                i - WARMUP
            )
            .unwrap();
        }
        assert_eq!(valid > 0, visible);
        println!("{mode} · geçerli GPU {valid}/{SAMPLES} · değişen piksel {delta:?}");
    }
    if let Some(path) = std::env::var_os("LUMA_UI_COST") {
        std::fs::write(path, out).unwrap();
    } else {
        print!("{out}");
    }
}
