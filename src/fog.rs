//! A view-aligned, integrated scattering field shared by opaque and
//! translucent surfaces. Each GPU invocation owns one column of air.
use crate::pipeline::{HDR, bind};
use crate::profile::{Stage, Timings};
use wgpu::{BindingResource as R, *};

const CODE: &str = concat!(
    include_str!("shaders/frame.wgsl"),
    "\n",
    include_str!("shaders/cloud_sample.wgsl"),
    "\n",
    include_str!("shaders/fog_depth.wgsl"),
    "\n",
    include_str!("shaders/fog.wgsl")
);

fn extent(width: u32, height: u32) -> Extent3d {
    // Bound the volume allocation on Retina displays. The scene and its
    // depth buffer always stay at the original pixel dimensions.
    let scale = 6.max(width.div_ceil(384)).max(height.div_ceil(256));
    Extent3d {
        width: width.div_ceil(scale),
        height: height.div_ceil(scale),
        depth_or_array_layers: 64,
    }
}

pub struct Fog {
    pub volume: TextureView,
    pub active: bool,
    integrate: ComputePipeline,
    inputs: BindGroup,
    camera: Buffer,
    size: Extent3d,
}

use crate::renderer::shadow_maps::DepthSource;
fn bindings(
    device: &Device,
    integrate: &ComputePipeline,
    camera: &Buffer,
    volume: &TextureView,
    source: DepthSource<'_>,
) -> BindGroup {
    let DepthSource {
        atlas,
        compare,
        clouds,
        linear,
        ..
    } = source;
    bind(
        device,
        &integrate.get_bind_group_layout(0),
        &[
            camera.as_entire_binding(),
            R::TextureView(atlas),
            R::Sampler(compare),
            R::TextureView(clouds),
            R::Sampler(linear),
            R::TextureView(volume),
        ],
    )
}
impl Fog {
    pub(crate) fn bind_atlas(&mut self, device: &Device, source: DepthSource<'_>) {
        self.inputs = bindings(device, &self.integrate, &self.camera, &self.volume, source);
    }

    pub fn new(device: &Device, viewport: [u32; 2], source: DepthSource<'_>) -> Self {
        let size = extent(viewport[0], viewport[1]);
        let volume = device
            .create_texture(&TextureDescriptor {
                label: Some("Air radiance and transmittance"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D3,
                format: HDR,
                usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let integrate = device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("View-aligned fog"),
            layout: None,
            module: &device.create_shader_module(ShaderModuleDescriptor {
                label: Some("Light shafts"),
                source: ShaderSource::Wgsl(CODE.into()),
            }),
            entry_point: Some("integrate_air"),
            compilation_options: Default::default(),
            cache: None,
        });
        // Keep this binding independent of instance buffer reallocations.
        let camera = device.create_buffer(&BufferDescriptor {
            label: Some("Fog camera"),
            size: size_of::<crate::renderer::Frame>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let inputs = bindings(device, &integrate, &camera, &volume, source);
        Self {
            volume,
            active: true,
            integrate,
            inputs,
            camera,
            size,
        }
    }

    pub fn draw(
        &self,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        timings: &mut Timings<'_>,
        camera: &crate::renderer::Frame,
    ) {
        if !self.active {
            return;
        }
        queue.write_buffer(&self.camera, 0, bytemuck::bytes_of(camera));
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("Integrate view-aligned fog"),
            timestamp_writes: timings.compute(Stage::Fog),
        });
        pass.set_pipeline(&self.integrate);
        pass.set_bind_group(0, &self.inputs, &[]);
        pass.dispatch_workgroups(self.size.width.div_ceil(8), self.size.height.div_ceil(8), 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn air_grid_tracks_odd_viewports_and_caps_memory() {
        for (w, h) in [
            (1, 1),
            (1281, 723),
            (1920, 1080),
            (4096, 2160),
            (2048, 8192),
        ] {
            let e = extent(w, h);
            assert!((1..=384).contains(&e.width) && (1..=256).contains(&e.height));
            assert!(e.width * e.height * e.depth_or_array_layers * 8 <= 48 * 1024 * 1024);
        }
        let e = extent(1920, 1080);
        assert_eq!((e.width, e.height, e.depth_or_array_layers), (320, 180, 64));
    }

    #[test]
    fn fog_fits_webgpu_baseline() {
        let shader = naga::front::wgsl::parse_str(CODE)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(CODE)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&shader)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(CODE)));
    }
}
