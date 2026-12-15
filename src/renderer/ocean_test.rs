use super::*;

const AREA: usize = (N * N) as usize;

#[test]
fn ocean_energy_and_heading_are_independent() {
    // Reverse the local wind. The long swell must keep arriving from its
    // original direction, while both short bands turn without losing power.
    let mut base = [0.; BANDS as usize];
    for side in [1., -1.] {
        let seeds = modes(side * std::f32::consts::FRAC_PI_2);
        for (band, layer) in seeds.chunks_exact(AREA).enumerate() {
            let (mut power, mut forward) = (0., 0.);
            for &[re, im, x, z] in layer {
                let p = 2. * (re * re + im * im);
                if p == 0. {
                    continue;
                }
                power += p;
                forward += p * if band == 0 { z } else { side * x } / x.hypot(z);
            }
            assert!(power > 0. && forward > 0.6 * power);
            if side > 0. {
                base[band] = power;
            } else {
                assert!((power / base[band] - 1.).abs() < 0.001);
            }
        }
    }
    assert!(base[0] > base[1] && base[1] > base[2]);
}

// Evaluate individual travelling modes in world coordinates. No FFT,
// conjugate pairing, texture indexing or packing in the reference sum.
#[cfg(target_os = "macos")]
fn direct(layer: &[[f32; 4]], band: usize, x: usize, z: usize, t: f32) -> [f64; 4] {
    let cell = f64::from(WIDTH[band]) / f64::from(N);
    let chop = [1.32, 1.16, 0.91][band];
    let mut sum = [0.; 4];
    for mode in layer {
        let [re, im, kx, kz] = mode.map(f64::from);
        let k = kx.hypot(kz);
        if k == 0. {
            continue;
        }
        let omega = (9.81 * k).sqrt();
        let phase = (x as f64 * kx + z as f64 * kz) * cell - f64::from(t) * omega;
        let (s, c) = phase.sin_cos();
        let q = 2. * (re * s + im * c);
        sum[0] += 2. * (re * c - im * s);
        // Orbital displacement converges at the crest.
        sum[1] -= q * chop * kx / k;
        sum[2] -= q * chop * kz / k;
        sum[3] += q * omega;
    }
    sum
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires Metal"]
fn ocean_fft_matches_direct_sum() -> Result<(), Box<dyn std::error::Error>> {
    const TIME: f32 = 3.125;
    const HEADING: f32 = -0.61;
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let ocean = Ocean::new(&device, HEADING);
    let field = ocean.field.texture();
    let readback = device.create_buffer(&BufferDescriptor {
        label: Some("Ocean FFT reference"),
        size: u64::from(SAMPLES) * 3 * 8,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let sample = |wind| -> Result<Vec<[f32; 4]>, Box<dyn std::error::Error>> {
        ocean.advance(&queue, TIME, wind, 1. / 60.);
        let mut encoder = device.create_command_encoder(&Default::default());
        ocean.simulate(&mut encoder, &mut Timings::begin(None, &device, &queue));
        encoder.copy_texture_to_buffer(
            field.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &readback,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(8 * N),
                    rows_per_image: Some(N),
                    ..Default::default()
                },
            },
            field.size(),
        );
        queue.submit([encoder.finish()]);
        let slice = readback.slice(..);
        slice.map_async(MapMode::Read, |r| r.unwrap());
        device.poll(PollType::Wait)?;
        let pixels = bytemuck::cast_slice::<u8, [u16; 4]>(&slice.get_mapped_range())
            .iter()
            .map(|p| p.map(|v| half::f16::from_bits(v).to_f32()))
            .collect::<Vec<_>>();
        readback.unmap();
        assert!(pixels.iter().flatten().all(|v| v.is_finite()));
        Ok(pixels)
    };
    let windy = sample(1.)?;
    let calm = sample(0.)?;
    // The displacement available for TAA after the wind changes is the
    // previous frame's full XYZ, even across the periodic boundary.
    for i in 0..SAMPLES as usize {
        assert_eq!(&windy[i][..3], &calm[2 * SAMPLES as usize + i][..3]);
    }
    let seeds = modes(HEADING);
    let mut foam = 0.;
    let mut crest = 0.;
    for (band, layer) in seeds.chunks_exact(AREA).enumerate() {
        let start = band * AREA;
        let mut worst = 0f64;
        for (x, z) in [(0, 0), (7, 71), (213, 53), (255, 253)] {
            let expected = direct(layer, band, x, z, TIME);
            let pixel = windy[start + x + z * N as usize];
            for (v, target) in pixel.into_iter().zip(expected) {
                let error = (f64::from(v) - target).abs();
                worst = worst.max(error);
                // One relative FP16 unit plus absolute phase / FFT roundoff.
                assert!(
                    error <= target.abs() / 1024. + 0.00003,
                    "{band} ({x},{z}) {v} vs {target}"
                );
            }
        }
        let mut energy = [0.; 2];
        let mut white = 0.;
        for i in start..start + AREA {
            let [x, z, square, coverage] = windy[i + SAMPLES as usize];
            assert!((0.0..=1.).contains(&coverage));
            assert!((x * x + z * z - square).abs() < 0.004 * square + 1e-6);
            energy[0] += windy[i][0].powi(2);
            energy[1] += calm[i][0].powi(2);
            white += coverage;
            crest += coverage * windy[i][0];
        }
        foam += white;
        let ratio = (energy[1] / energy[0]).sqrt();
        assert!(if band == 0 { ratio > 0.6 } else { ratio < 0.3 });
        println!(
            "Katman {band} · 4 noktada en büyük mutlak fark {worst:.7} · köpük alanı %{:.3} · rüzgârsız RMS oranı {ratio:.3}",
            white * 100. / AREA as f32
        );
    }
    assert!(foam > 0. && crest > 0.);
    Ok(())
}
