//! A radiance panorama is decoded once, then convolved on the GPU.
//! Keep the filtered texture alive across window resizes.
use crate::pipeline::{HDR, bind, pass};
use half::f16;
use wgpu::*;

const SHADER: &str = include_str!("shaders/prefilter.wgsl");
const SOURCE: &[u8] = include_bytes!("../assets/sky/day.hdr");

pub struct Environment {
    pub view: TextureView,
    pub cloud_noise: TextureView,
    pub sun_uv: [f32; 2],
}

impl Environment {
    pub fn new(device: &Device, queue: &Queue) -> Result<Self, String> {
        let (width, height, pixels, sun_uv) = decode(SOURCE)?;
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let spec = TextureDescriptor {
            label: Some("Prefiltered radiance"),
            size,
            mip_level_count: 8,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: HDR,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        };
        let raw = device.create_texture(&TextureDescriptor {
            label: Some("Linear panorama"),
            mip_level_count: 1,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            ..spec.clone()
        });
        queue.write_texture(
            raw.as_image_copy(),
            bytemuck::cast_slice(&pixels),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 8),
                rows_per_image: None,
            },
            size,
        );
        let filtered = device.create_texture(&spec);
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("GGX environment prefilter"),
            source: ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("GGX environment prefilter"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("filter_env"),
                compilation_options: Default::default(),
                targets: &[Some(HDR.into())],
            }),
            multiview: None,
            cache: None,
        });
        let sample = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let group = bind(
            device,
            &pipeline.get_bind_group_layout(0),
            &[
                BindingResource::TextureView(&raw.create_view(&Default::default())),
                BindingResource::Sampler(&sample),
            ],
        );
        let mut encoder = device.create_command_encoder(&Default::default());
        for mip in 0..spec.mip_level_count {
            let slice = filtered.create_view(&TextureViewDescriptor {
                base_mip_level: mip,
                mip_level_count: Some(1),
                ..Default::default()
            });
            let mut rp = pass(
                &mut encoder,
                "Environment convolution",
                &[&slice],
                None,
                false,
                None,
            );
            rp.set_pipeline(&pipeline);
            rp.set_bind_group(0, &group, &[]);
            rp.draw(0..3, mip..mip + 1);
        }
        queue.submit([encoder.finish()]);
        Ok(Self {
            view: filtered.create_view(&Default::default()),
            cloud_noise: crate::clouds::noise(device, queue),
            sun_uv,
        })
    }
}

type Radiance = (u32, u32, Vec<[u16; 4]>, [f32; 2]);
fn decode(bytes: &[u8]) -> Result<Radiance, String> {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Hdr)
        .map_err(|e| format!("HDR panorama: {e}"))?
        .into_rgb32f();
    let (w, h) = image.dimensions();
    if w != h * 2 || w < 128 {
        return Err("Use a 2:1 lat-long Radiance panorama at least 128 pixels wide".into());
    }
    let mut peak = 0.;
    let mut sun_uv = [0.5, 0.25];
    let mut sum = 0.;
    let mut count = 0;
    for (x, y, p) in image.enumerate_pixels() {
        if y >= h / 2 {
            break;
        }
        let luminance = p[0] * 0.2126 + p[1] * 0.7152 + p[2] * 0.0722;
        if luminance > peak {
            peak = luminance;
            sun_uv = [(x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32];
        }
        if y > h / 8 {
            sum += luminance.max(0.0001).ln() as f64;
            count += 1;
        }
    }
    let scale = 0.39 / (sum / count as f64).exp() as f32;
    // Direct light is integrated by the directional light. Limit the solar
    // disc here so a single sample cannot inject a second sun into the IBL.
    let pixels = image
        .pixels()
        .map(|p| {
            let [r, g, b] =
                p.0.map(|v| f16::from_f32((v * scale).clamp(0., 6.)).to_bits());
            [r, g, b, f16::ONE.to_bits()]
        })
        .collect();
    Ok((w, h, pixels, sun_uv))
}

#[cfg(test)]
mod tests {
    #[test]
    fn panorama_has_valid_filter() {
        let shader = naga::front::wgsl::parse_str(super::SHADER)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(super::SHADER)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&shader)
        .unwrap();
        assert!(super::decode(b"not an hdr").is_err());
    }
}
