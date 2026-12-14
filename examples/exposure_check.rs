//! Run the production exposure shader on synthetic HDR strips and light steps.
//! cargo run --release --locked --example exposure_check
#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("This check requires the native macOS Metal renderer.");
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::mpsc;
    use wgpu::*;

    const SOURCE: &str = concat!(
        include_str!("../src/screen/common.wgsl"),
        "\n",
        include_str!("../src/screen/meter.wgsl")
    );
    // Reflect the View layout so adding a camera matrix cannot move the
    // timestep or reset flag out from under this check.
    let module = naga::front::wgsl::parse_str(SOURCE)?;
    let (_, view) = module
        .types
        .iter()
        .find(|(_, ty)| ty.name.as_deref() == Some("View"))
        .ok_or("Missing View")?;
    let naga::TypeInner::Struct { members, span } = &view.inner else {
        return Err("Invalid View".into());
    };
    let offset = members
        .iter()
        .find(|m| m.name.as_deref() == Some("options"))
        .ok_or("Missing View.options")?
        .offset;

    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: Some("Exposure check"),
        layout: None,
        module: &device.create_shader_module(ShaderModuleDescriptor {
            label: None,
            source: ShaderSource::Wgsl(SOURCE.into()),
        }),
        entry_point: Some("meter"),
        compilation_options: Default::default(),
        cache: None,
    });

    // All rows are identical for a full-height stripe. Use one texture row
    // while preserving the meter's vertical sample weights.
    const W: usize = 1920;
    const N: usize = 128;
    let size = Extent3d {
        width: W as u32,
        height: 1,
        depth_or_array_layers: 1,
    };
    let image = device.create_texture(&TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba16Float,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let buffer = |size, usage| {
        device.create_buffer(&BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let camera = buffer(
        u64::from(*span),
        BufferUsages::UNIFORM | BufferUsages::COPY_DST,
    );
    let exposure = buffer(4, BufferUsages::STORAGE | BufferUsages::COPY_SRC);
    let texture = image.create_view(&Default::default());
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::TextureView(&texture),
            },
            BindGroupEntry {
                binding: 2,
                resource: exposure.as_entire_binding(),
            },
        ],
    });

    // Reset each stripe position to measure raw targets, then pan normally.
    let mut frames = Vec::new();
    for reset in [true, false] {
        for x in (W - N) / 2..(W + N) / 2 {
            frames.push((0.216, Some(x), 1. / 60., reset));
        }
    }
    for fps in [30, 60] {
        frames.push((0.001, None, 0., true));
        for i in 0..5 * fps {
            frames.push((
                if i < 2 * fps { 4. } else { 0.001 },
                None,
                1. / fps as f32,
                false,
            ));
        }
    }
    frames.push((4., None, 0., false));
    frames.push((4., None, 0., true));
    let staging = buffer(
        4 * frames.len() as u64,
        BufferUsages::COPY_DST | BufferUsages::MAP_READ,
    );
    let gray = |v| {
        let f = half::f16::from_f32(v).to_bits();
        [f, f, f, half::f16::ONE.to_bits()]
    };
    let mut row = vec![gray(0.); W];
    for (i, (level, stripe, dt, reset)) in frames.into_iter().enumerate() {
        row.fill(gray(level));
        if let Some(x) = stripe {
            row[x..x + 4].fill(gray(100.));
        }
        queue.write_texture(
            image.as_image_copy(),
            bytemuck::cast_slice(&row),
            TexelCopyBufferLayout::default(),
            size,
        );
        queue.write_buffer(
            &camera,
            u64::from(offset),
            bytemuck::cast_slice(&[0., dt, 0., f32::from(reset)]),
        );
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&exposure, 0, &staging, 4 * i as u64, 4);
        queue.submit([encoder.finish()]);
    }
    let (tx, rx) = mpsc::channel();
    staging.slice(..).map_async(MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(PollType::Wait)?;
    rx.recv()??;
    let ev: Vec<_> = bytemuck::cast_slice::<u8, f32>(&staging.slice(..).get_mapped_range())
        .iter()
        .map(|x| x.log2())
        .collect();
    staging.unmap();
    if ev.iter().any(|x| !x.is_finite()) {
        return Err("Invalid exposure".into());
    }
    let range = |xs: &[f32]| {
        xs.iter().copied().fold(f32::NEG_INFINITY, f32::max)
            - xs.iter().copied().fold(f32::INFINITY, f32::min)
    };
    let target = range(&ev[..N]);
    let pan = range(&ev[N..2 * N]);
    let (slow, fast) = ev[2 * N..].split_at(151);
    let mismatch = slow
        .iter()
        .zip(fast.iter().step_by(2))
        .map(|(a, b)| (a - b).abs())
        .fold(0., f32::max);
    println!(
        "4 px highlight across 128 positions · target span {target:.6} EV · adapted span {pan:.6} EV"
    );
    println!(
        "30/60 Hz max difference {mismatch:.6} EV · dark → bright → dark {:.4} → {:.4} → {:.4} EV · reset {:.4} EV",
        fast[0], fast[120], fast[300], fast[302]
    );
    if target > 0.02 || pan > 0.005 || mismatch > 0.001 {
        return Err("Unstable exposure during pan or timestep change".into());
    }
    if (fast[0] - 1.65).abs() > 0.001
        || fast[120] > -1.5
        || fast[300] < 1.4
        || fast[300] != fast[301]
        || (fast[302] + 1.7).abs() > 0.001
        || fast[..=120]
            .windows(2)
            .any(|p| !(0.0..=0.0401).contains(&(p[0] - p[1])))
        || fast[120..=300]
            .windows(2)
            .any(|p| !(0.0..=0.0234).contains(&(p[1] - p[0])))
    {
        return Err("Unexpected adaptation speed, pause or scene reset".into());
    }
    Ok(())
}
