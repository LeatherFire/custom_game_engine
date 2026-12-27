//! Share the existing sampled depth array. Glass already occupies all 16
//! fragment textures on baseline WebGPU. Never shrink the sun or AO layers.
use super::{Renderer, ambient, local_shadow};
use crate::{pipeline::*, probes::Probes, reflections::Reflections};
use wgpu::{BindingResource as R, *};

pub(super) fn depth(device: &Device, local: bool) -> (TextureView, [TextureView; 4]) {
    let atlas = copyable_target(
        device,
        "Sun, ambient and optional local depth",
        MAP_SIZE,
        MAP_SIZE,
        4 + u32::from(local),
        DEPTH,
        if cfg!(test) {
            TextureUsages::COPY_SRC
        } else {
            TextureUsages::empty()
        },
    );
    let layers = std::array::from_fn(|i| layer(&atlas, i as u32));
    (atlas.create_view(&Default::default()), layers)
}

fn layer(texture: &Texture, index: u32) -> TextureView {
    texture.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2),
        base_array_layer: index,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

// Handles only. The sky, clouds, probe field and reflection contents stay
// intact when the extra layer is first requested.
#[derive(Clone, Copy)]
pub(crate) struct DepthSource<'a> {
    pub atlas: &'a TextureView,
    pub compare: &'a Sampler,
    pub linear: &'a Sampler,
    pub panorama: &'a TextureView,
    pub clouds: &'a TextureView,
}

pub(super) struct Maps {
    pub compare: Sampler,
    pub linear: Sampler,
    pub panorama: TextureView,
    pub sky: TextureView,
    pub clouds: TextureView,
    pub fog: TextureView,
}

impl Maps {
    pub fn lighting(
        &self,
        device: &Device,
        pipes: &Pipelines,
        atlas: &TextureView,
        bounds: &ambient::Bounds,
        probes: &Probes,
        reflections: &Reflections,
    ) -> (BindGroup, BindGroup) {
        let mut lighting = vec![
            R::TextureView(atlas),
            R::Sampler(&self.compare),
            R::TextureView(&self.sky),
            R::Sampler(&self.linear),
            R::TextureView(&self.panorama),
            R::TextureView(&probes.irradiance),
            R::TextureView(&probes.distances),
            R::TextureView(&self.clouds),
            bounds.ranges.as_entire_binding(),
        ];
        let capture = bind(device, &pipes.capture_env, &lighting);
        lighting.extend([
            R::TextureView(&reflections.color),
            R::TextureView(&reflections.planes),
            R::Sampler(&reflections.nearest),
            R::TextureView(&self.fog),
        ]);
        (bind(device, &pipes.env, &lighting), capture)
    }
}

impl Renderer {
    // Only performed on demand, before the first drawing decision. The new
    // depth texture has no retained data. Force ordinary cascade regeneration.
    pub(super) fn add_local_layer(&mut self, device: &Device) {
        let (atlas, layers) = depth(device, true);
        let m = &self.maps;
        let source = DepthSource {
            atlas: &atlas,
            compare: &m.compare,
            linear: &m.linear,
            panorama: &m.panorama,
            clouds: &m.clouds,
        };
        self.fog.bind_atlas(device, source);
        self.probes.bind_atlas(device, source);
        self.shadows = layers;
        self.ambient = ambient::Bounds::new(device, &self.shadows[3]);
        (self.env, self.reflection_env) = m.lighting(
            device,
            &self.pipes,
            &atlas,
            &self.ambient,
            &self.probes,
            &self.reflections,
        );
        self.local_shadow = Some(local_shadow::Atlas::new(device, layer(atlas.texture(), 4)));
    }
}
