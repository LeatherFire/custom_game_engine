//! Renderer-owned layouts. All formats and shader stages fit WebGPU core limits.
use crate::vertices::Inputs;
use wgpu::*;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;
/// Perspective views spend float precision at distance. Orthographic sun
/// and contact maps keep their original near-to-far linear comparisons.
#[derive(Clone, Copy)]
pub enum DepthMode {
    Perspective,
    Shadow,
}

impl DepthMode {
    fn clear(self) -> f32 {
        match self {
            Self::Perspective => 0.,
            Self::Shadow => 1.,
        }
    }

    fn compare(self) -> CompareFunction {
        match self {
            Self::Perspective => CompareFunction::Greater,
            Self::Shadow => CompareFunction::LessEqual,
        }
    }
}

pub const VELOCITY: TextureFormat = TextureFormat::Rg16Float;
pub const COAT: TextureFormat = TextureFormat::Rg8Unorm;
// sRGB stores more precision in shadows. Metalness in alpha stays linear.
pub const BASE: TextureFormat = TextureFormat::Rgba8UnormSrgb;
pub const MAP_SIZE: u32 = 2048;
pub const VIEW_COUNT: usize = 5; // camera, three sun cascades and the AO view

const COMMON: &str = concat!(
    include_str!("shaders/frame.wgsl"),
    include_str!("shaders/swell.wgsl"),
    include_str!("shaders/coast.wgsl")
);
pub(crate) const SURF: &str = concat!(
    include_str!("shaders/swell.wgsl"),
    include_str!("shaders/ocean_bands.wgsl"),
    include_str!("shaders/surf.wgsl")
);
const SEA: &str = concat!(
    include_str!("shaders/ocean_bands.wgsl"),
    include_str!("shaders/ocean.wgsl"),
    include_str!("shaders/sea.wgsl")
);
const GEOMETRY: &str = concat!(
    include_str!("shaders/dents.wgsl"),
    include_str!("shaders/fracture.wgsl"),
    include_str!("shaders/geometry.wgsl")
);
const TREES: &str = include_str!("shaders/impostor.wgsl");
pub const TREE_MAPS: [TextureFormat; 3] =
    [BASE, TextureFormat::Rgba8Unorm, TextureFormat::Rgba8Unorm];
const SKY: &str = include_str!("shaders/sky.wgsl");
// H12-B. On WebGPU the extra branches did not consistently pay for
// themselves. Keep this a build-time choice, independent of scene or camera.
macro_rules! light_source {
    ($skip:literal) => {
        concat!(
            "const SKIP_ZERO_FLOOR = ",
            $skip,
            ";\n",
            include_str!("shaders/probe_grid.wgsl"),
            "\n",
            include_str!("shaders/probe_sample.wgsl"),
            "\n",
            include_str!("shaders/cloud_sample.wgsl"),
            "\n",
            include_str!("shaders/local_shadow.wgsl"),
            "\n",
            include_str!("shaders/lighting.wgsl")
        )
    };
}
#[cfg(target_os = "macos")]
const LIGHT: &str = light_source!("true");
#[cfg(not(target_os = "macos"))]
const LIGHT: &str = light_source!("false");
const DEFERRED: &str = include_str!("shaders/deferred.wgsl");
const FORWARD: &str = include_str!("shaders/transparent.wgsl");
const REFLECTION: &str = concat!(
    include_str!("shaders/reflection_sample.wgsl"),
    "\n",
    include_str!("shaders/fog_depth.wgsl"),
    "\n",
    include_str!("shaders/fog_sample.wgsl")
);
const CAPTURE: &str = include_str!("shaders/reflection_capture.wgsl");
const REFLECTED_GEOMETRY: &str = include_str!("shaders/reflection_geometry.wgsl");
const RIVER: &str = include_str!("shaders/river.wgsl");
const LAKE: &str = include_str!("shaders/lake.wgsl");

pub struct Pipelines {
    pub shadow: RenderPipeline,
    pub intact_shadow: RenderPipeline,
    pub masked_shadow: RenderPipeline,
    pub opaque: RenderPipeline,
    pub intact_opaque: RenderPipeline,
    pub posed: RenderPipeline,
    pub posed_masked: RenderPipeline,
    pub terrain_opaque: RenderPipeline,
    pub masked: RenderPipeline,
    pub leaf: RenderPipeline,
    pub leaf_shadow: RenderPipeline,
    pub tree_bake: RenderPipeline,
    pub tree_mips: RenderPipeline,
    pub tree_fade: RenderPipeline,
    pub tree_draw: RenderPipeline,
    pub tree_layout: BindGroupLayout,
    pub transparent: RenderPipeline,
    pub intact_transparent: RenderPipeline,
    pub glass: RenderPipeline,
    pub intact_glass: RenderPipeline,
    pub exits: RenderPipeline,
    pub background: BindGroupLayout,
    pub capture: RenderPipeline,
    pub relight: RenderPipeline,
    pub reflected_geometry: RenderPipeline,
    pub reflected_single: RenderPipeline,
    pub intact_reflected_single: RenderPipeline,
    pub reflected_opaque: RenderPipeline,
    pub intact_reflected_opaque: RenderPipeline,
    pub reflected_leaf: RenderPipeline,
    pub lake_geometry: RenderPipeline,
    pub lake_surface: RenderPipeline,
    pub lake_single: RenderPipeline,
    pub terrain_reflected_geometry: RenderPipeline,
    pub terrain_lake_geometry: RenderPipeline,
    pub terrain_lake_surface: RenderPipeline,
    pub terrain_lake_single: RenderPipeline,
    pub lake_leaf: RenderPipeline,
    pub lake_light: RenderPipeline,
    pub lake: RenderPipeline,
    pub river: RenderPipeline,
    pub sea: RenderPipeline,
    pub spray: RenderPipeline,
    pub capture_env: BindGroupLayout,
    pub lighting: RenderPipeline,
    pub sky: RenderPipeline,
    pub frame: BindGroupLayout,
    pub materials: BindGroupLayout,
    pub shadow_material: BindGroupLayout,
    pub gbuffer: BindGroupLayout,
    pub env: BindGroupLayout,
}

// Specialize at creation time. The first crash and reset only change the
// selected pipeline. Keep layouts, vertex streams and all other options.
pub(crate) fn intact_pipeline(
    device: &Device,
    desc: &RenderPipelineDescriptor<'_>,
) -> RenderPipeline {
    let mut intact = desc.clone();
    let constants = &[("USE_DENTS", 0.)];
    intact.vertex.compilation_options.constants = constants;
    if let Some(fragment) = intact.fragment.as_mut() {
        fragment.compilation_options.constants = constants;
    }
    device.create_render_pipeline(&intact)
}

pub fn bind(device: &Device, layout: &BindGroupLayout, resources: &[BindingResource]) -> BindGroup {
    let entries = resources
        .iter()
        .enumerate()
        .map(|(index, r)| BindGroupEntry {
            binding: index as u32,
            resource: r.clone(),
        })
        .collect::<Vec<_>>();
    device.create_bind_group(&BindGroupDescriptor {
        layout,
        entries: &entries,
        label: None,
    })
}
pub(crate) fn layout(
    device: &Device,
    name: &str,
    types: &[(ShaderStages, BindingType)],
) -> BindGroupLayout {
    let entries = types
        .iter()
        .enumerate()
        .map(|(i, (visibility, ty))| BindGroupLayoutEntry {
            binding: i as u32,
            visibility: *visibility,
            ty: *ty,
            count: None,
        })
        .collect::<Vec<_>>();
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some(name),
        entries: &entries,
    })
}
impl Pipelines {
    pub fn new(device: &Device) -> Self {
        use BindingType as B;
        use ShaderStages as S;
        let uniform = B::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let texture = |sample_type, view_dimension| {
            (
                S::FRAGMENT,
                B::Texture {
                    sample_type,
                    view_dimension,
                    multisampled: false,
                },
            )
        };
        let float = texture(
            TextureSampleType::Float { filterable: true },
            TextureViewDimension::D2,
        );
        let sampler = (S::FRAGMENT, B::Sampler(SamplerBindingType::Filtering));
        let read_storage = (
            S::VERTEX_FRAGMENT,
            B::Buffer {
                ty: BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        );
        let frame = layout(
            device,
            "View and instance buffer",
            &[
                (S::VERTEX_FRAGMENT | S::COMPUTE, uniform),
                read_storage,
                read_storage,
                (S::FRAGMENT | S::COMPUTE, uniform),
            ],
        );
        let materials = layout(
            device,
            "PBR maps",
            &[
                (S::FRAGMENT, uniform),
                sampler,
                float,
                float,
                float,
                float,
                float,
                (S::VERTEX, read_storage.1),
            ],
        );
        // The atlas reuses bindings 0..4 from the geometry shader.
        let tree_layout = layout(
            device,
            "Tree impostor atlas",
            &[(S::VERTEX_FRAGMENT, uniform), sampler, float, float, float],
        );
        let shadow_material = layout(
            device,
            "Shadow alpha only",
            &[(S::FRAGMENT, uniform), sampler, float],
        );
        let background = layout(
            device,
            "Opaque light with linear depth and exit or mirror image",
            &[float, float],
        );
        let gbuffer = layout(
            device,
            "Deferred inputs",
            &[
                float,
                float,
                float,
                texture(TextureSampleType::Depth, TextureViewDimension::D2),
                float,
            ],
        );
        let mut inputs = vec![
            texture(TextureSampleType::Depth, TextureViewDimension::D2Array),
            (S::FRAGMENT, B::Sampler(SamplerBindingType::Comparison)),
            float,
            sampler,
            float,
            float,
            float,
            float,
            (
                S::FRAGMENT,
                B::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
        ];
        let capture_env = layout(device, "Reflection capture lighting", &inputs);
        let cube = texture(
            TextureSampleType::Float { filterable: true },
            TextureViewDimension::Cube,
        );
        inputs.extend([
            cube,
            cube,
            (S::FRAGMENT, B::Sampler(SamplerBindingType::NonFiltering)),
            texture(
                TextureSampleType::Float { filterable: true },
                TextureViewDimension::D3,
            ),
        ]);
        let env = layout(device, "Sun, atmosphere and reflections", &inputs);
        let build = |name: &str,
                     parts: &[&str],
                     bindings: &[&BindGroupLayout],
                     vs: &str,
                     fs: Option<&str>,
                     formats: &[TextureFormat],
                     depth: Option<DepthMode>,
                     blend: bool,
                     terrain: bool| {
            let module = device.create_shader_module(ShaderModuleDescriptor {
                label: Some(name),
                source: ShaderSource::Wgsl(parts.concat().into()),
            });
            let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some(name),
                bind_group_layouts: bindings,
                push_constant_ranges: &[],
            });
            let targets = formats
                .iter()
                .map(|f| {
                    Some(ColorTargetState {
                        format: *f,
                        blend: blend.then_some(BlendState::ALPHA_BLENDING),
                        write_mask: if vs == "spray_vertex" && *f == VELOCITY {
                            ColorWrites::empty()
                        } else if blend {
                            ColorWrites::COLOR
                        } else {
                            ColorWrites::ALL
                        },
                    })
                })
                .collect::<Vec<_>>();
            let vertices = match vs {
                "fullscreen" | "tree_vertex" | "lake_vertex" | "sea_vertex" | "spray_vertex" => {
                    &[][..]
                }
                "depth_vertex" => Inputs::Position.layouts(),
                "posed_vertex" => Inputs::Motion.layouts(),
                "shadow_vertex" | "leaf_shadow_vertex" | "river_vertex" => Inputs::Mask.layouts(),
                _ => Inputs::Surface.layouts(),
            };
            let mut desc = RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    buffers: vertices,
                    compilation_options: Default::default(),
                },
                primitive: PrimitiveState {
                    // Reflection reverses winding. Only single-sided meshes
                    // can reject their original back faces before shading.
                    // The volume exit pass explicitly rejects front faces.
                    cull_mode: matches!(
                        fs,
                        Some("lake_single" | "reflection_single" | "exit_surface")
                    )
                    .then_some(Face::Front),
                    ..Default::default()
                },
                depth_stencil: depth.map(|mode| DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: !blend,
                    depth_compare: mode.compare(),
                    stencil: Default::default(),
                    bias: if matches!(mode, DepthMode::Shadow) {
                        DepthBiasState {
                            constant: 1,
                            slope_scale: 1.4,
                            clamp: 0.,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: Default::default(),
                fragment: fs.map(|entry| FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                multiview: None,
                cache: None,
            };
            let standard = device.create_render_pipeline(&desc);
            let intact = matches!(
                (vs, fs),
                ("depth_vertex", None)
                    | ("vertex", Some("geometry" | "glass" | "transparent"))
                    | (
                        "cube_vertex",
                        Some("reflection_single" | "reflection_opaque")
                    )
            )
            .then(|| intact_pipeline(device, &desc));
            let packed = terrain.then(|| {
                desc.vertex.buffers = Inputs::terrain_layouts();
                device.create_render_pipeline(&desc)
            });
            (standard, packed, intact)
        };
        let make = |name: &str,
                    parts: &[&str],
                    bindings: &[&BindGroupLayout],
                    vs: &str,
                    fs: Option<&str>,
                    formats: &[TextureFormat],
                    depth,
                    blend| {
            build(name, parts, bindings, vs, fs, formats, depth, blend, false).0
        };
        let (shadow, _, intact_shadow) = build(
            "Opaque depth",
            &[COMMON, GEOMETRY],
            &[&frame],
            "depth_vertex",
            None,
            &[],
            Some(DepthMode::Shadow),
            false,
            false,
        );
        let cutout_depth = |name, layout: &BindGroupLayout, vs, fs| {
            make(
                name,
                &[COMMON, GEOMETRY],
                &[&frame, layout],
                vs,
                Some(fs),
                &[],
                Some(DepthMode::Shadow),
                false,
            )
        };
        let masked_shadow = cutout_depth(
            "Alpha-tested depth",
            &materials,
            "shadow_vertex",
            "shadow_mask",
        );
        let leaf_shadow = cutout_depth(
            "Leaf depth",
            &shadow_material,
            "leaf_shadow_vertex",
            "leaf_shadow_mask",
        );
        let surface = |name, vs, fs, terrain| {
            build(
                name,
                &[COMMON, GEOMETRY],
                &[&frame, &materials],
                vs,
                Some(fs),
                &[BASE, HDR, HDR, VELOCITY, COAT],
                Some(DepthMode::Perspective),
                false,
                terrain,
            )
        };
        let (opaque, terrain_opaque, intact_opaque) =
            surface("Material pass", "vertex", "geometry", true);
        let masked = surface(
            "Alpha-tested material pass",
            "vertex",
            "masked_geometry",
            false,
        )
        .0;
        let leaf = surface("Leaf material pass", "vertex", "leaf_geometry", false).0;
        let posed = surface("Skinned material", "posed_vertex", "geometry", false).0;
        let posed_masked = surface("Skinned cutout", "posed_vertex", "masked_geometry", false).0;
        let tree_pass =
            |label, group: &BindGroupLayout, vs, fs, formats: &[TextureFormat], depth| {
                make(
                    label,
                    &[COMMON, GEOMETRY, TREES],
                    &[&frame, group],
                    vs,
                    Some(fs),
                    formats,
                    depth,
                    false,
                )
            };
        let tree_bake = tree_pass(
            "Tree atlas capture",
            &materials,
            "bake_vertex",
            "bake_tree",
            &TREE_MAPS,
            Some(DepthMode::Perspective),
        );
        let tree_mips = tree_pass(
            "Tree atlas mips",
            &tree_layout,
            "fullscreen",
            "tree_mip",
            &TREE_MAPS,
            None,
        );
        let surface_formats = &[BASE, HDR, HDR, VELOCITY, COAT];
        let tree_draw = tree_pass(
            "Tree impostors",
            &tree_layout,
            "tree_vertex",
            "tree_surface",
            surface_formats,
            Some(DepthMode::Perspective),
        );
        let tree_fade = tree_pass(
            "Tree mesh transition",
            &materials,
            "vertex",
            "tree_transition",
            surface_formats,
            Some(DepthMode::Perspective),
        );
        let reflect = |label, vs, fs, terrain| {
            build(
                label,
                &[COMMON, GEOMETRY, REFLECTED_GEOMETRY],
                &[&frame, &materials],
                vs,
                Some(fs),
                &[BASE, HDR, HDR, COAT],
                Some(DepthMode::Perspective),
                false,
                terrain,
            )
        };
        let (reflected_geometry, terrain_reflected_geometry, _) = reflect(
            "Reflection geometry",
            "cube_vertex",
            "reflection_geometry",
            true,
        );
        let cube = |label, fs| reflect(label, "cube_vertex", fs, false);
        let (reflected_single, _, intact_reflected_single) =
            cube("Single-sided cube surfaces", "reflection_single");
        let (reflected_opaque, _, intact_reflected_opaque) =
            cube("Two-sided cube surfaces", "reflection_opaque");
        let reflected_leaf = cube("Cube foliage", "reflection_leaf").0;
        let (lake_geometry, terrain_lake_geometry, _) =
            reflect("Lake mirror geometry", "vertex", "lake_geometry", true);
        let (lake_surface, terrain_lake_surface, _) = reflect(
            "Lake mirror surfaces",
            "mirror_vertex",
            "lake_geometry",
            true,
        );
        let (lake_single, terrain_lake_single, _) = reflect(
            "Lake mirror single-sided",
            "mirror_vertex",
            "lake_single",
            true,
        );
        let lake_leaf = reflect("Lake mirror foliage", "mirror_vertex", "lake_leaf", false).0;
        let lake_light = make(
            "Lake mirror lighting",
            &[COMMON, LIGHT, DEFERRED, CAPTURE],
            &[&frame, &gbuffer, &capture_env],
            "fullscreen",
            Some("lake_light"),
            &[HDR],
            None,
            false,
        );
        let lake = make(
            "Lake optics",
            &[COMMON, LIGHT, REFLECTION, LAKE],
            &[&frame, &background, &env],
            "lake_vertex",
            Some("lake_surface"),
            &[HDR, VELOCITY],
            Some(DepthMode::Perspective),
            false,
        );
        let river = make(
            "River optics",
            &[COMMON, LIGHT, REFLECTION, LAKE, RIVER],
            &[&frame, &background, &env],
            "river_vertex",
            Some("river_surface"),
            &[HDR, VELOCITY],
            Some(DepthMode::Perspective),
            false,
        );
        let wave_layout = crate::renderer::ocean::layout(device);
        let ocean = |name, vs, fs, blend| {
            make(
                name,
                &[COMMON, LIGHT, REFLECTION, LAKE, RIVER, SEA],
                &[&frame, &background, &env, &wave_layout],
                vs,
                Some(fs),
                &[HDR, VELOCITY],
                Some(DepthMode::Perspective),
                blend,
            )
        };
        let sea = ocean("Sea optics", "sea_vertex", "sea_surface", false);
        let spray = ocean("Whitewater droplets", "spray_vertex", "spray_surface", true);
        let light_cube = |label, fs, targets: &[TextureFormat]| {
            make(
                label,
                &[COMMON, LIGHT, DEFERRED, CAPTURE],
                &[&frame, &gbuffer, &capture_env],
                "fullscreen",
                Some(fs),
                targets,
                None,
                false,
            )
        };
        let capture = light_cube(
            "Light the reflection face",
            "capture_reflection",
            &[HDR, HDR],
        );
        let relight = light_cube("Relight cached face", "relight_reflection", &[HDR]);
        let exits = make(
            "Glass exit surfaces",
            &[COMMON, GEOMETRY],
            &[&frame, &materials],
            "vertex",
            Some("exit_surface"),
            &[HDR],
            None,
            false,
        );
        let (glass, _, intact_glass) = build(
            "Transmissive surfaces",
            &[COMMON, GEOMETRY, LIGHT, REFLECTION, FORWARD],
            &[&frame, &materials, &env, &background],
            "vertex",
            Some("glass"),
            &[HDR, VELOCITY],
            Some(DepthMode::Perspective),
            false,
            false,
        );
        let (transparent, _, intact_transparent) = build(
            "Forward transparency",
            &[COMMON, GEOMETRY, LIGHT, REFLECTION, FORWARD],
            &[&frame, &materials, &env, &background],
            "vertex",
            Some("transparent"),
            &[HDR],
            Some(DepthMode::Perspective),
            true,
            false,
        );
        let lighting = make(
            "Deferred light",
            &[COMMON, LIGHT, REFLECTION, DEFERRED],
            &[&frame, &gbuffer, &env],
            "fullscreen",
            Some("light"),
            &[HDR, HDR],
            None,
            false,
        );
        let sky = make(
            "Atmosphere LUT",
            &[COMMON, SKY],
            &[&frame],
            "fullscreen",
            Some("atmosphere"),
            &[HDR],
            None,
            false,
        );
        Self {
            shadow,
            intact_shadow: intact_shadow.unwrap(),
            masked_shadow,
            opaque,
            intact_opaque: intact_opaque.unwrap(),
            posed,
            posed_masked,
            terrain_opaque: terrain_opaque.unwrap(),
            masked,
            leaf,
            leaf_shadow,
            tree_bake,
            tree_mips,
            tree_layout,
            tree_draw,
            tree_fade,
            transparent,
            intact_transparent: intact_transparent.unwrap(),
            glass,
            intact_glass: intact_glass.unwrap(),
            exits,
            background,
            capture,
            relight,
            reflected_geometry,
            reflected_single,
            intact_reflected_single: intact_reflected_single.unwrap(),
            reflected_opaque,
            intact_reflected_opaque: intact_reflected_opaque.unwrap(),
            reflected_leaf,
            lake_geometry,
            lake_surface,
            lake_single,
            terrain_reflected_geometry: terrain_reflected_geometry.unwrap(),
            terrain_lake_geometry: terrain_lake_geometry.unwrap(),
            terrain_lake_surface: terrain_lake_surface.unwrap(),
            terrain_lake_single: terrain_lake_single.unwrap(),
            lake_leaf,
            lake_light,
            lake,
            river,
            sea,
            spray,
            capture_env,
            lighting,
            sky,
            frame,
            materials,
            shadow_material,
            gbuffer,
            env,
        }
    }
}

pub fn target(
    device: &Device,
    label: &str,
    width: u32,
    height: u32,
    layers: u32,
    format: TextureFormat,
) -> Texture {
    copyable_target(
        device,
        label,
        width,
        height,
        layers,
        format,
        TextureUsages::empty(),
    )
}
pub fn copyable_target(
    device: &Device,
    label: &str,
    width: u32,
    height: u32,
    layers: u32,
    format: TextureFormat,
    copies: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: layers,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT | copies,
        view_formats: &[],
    })
}
pub fn pass<'a>(
    encoder: &'a mut CommandEncoder,
    name: &str,
    colors: &[&TextureView],
    depth: Option<(&TextureView, DepthMode)>,
    load: bool,
    timestamp_writes: Option<RenderPassTimestampWrites<'_>>,
) -> RenderPass<'a> {
    let colors = colors
        .iter()
        .map(|v| {
            Some(RenderPassColorAttachment {
                view: v,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: if load {
                        LoadOp::Load
                    } else {
                        LoadOp::Clear(Color::TRANSPARENT)
                    },
                    store: StoreOp::Store,
                },
            })
        })
        .collect::<Vec<_>>();
    encoder.begin_render_pass(&RenderPassDescriptor {
        label: Some(name),
        color_attachments: &colors,
        depth_stencil_attachment: depth.map(|(view, mode)| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations {
                load: if load {
                    LoadOp::Load
                } else {
                    LoadOp::Clear(mode.clear())
                },
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes,
        occlusion_query_set: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floor_fades_preserve_every_positive_contribution() {
        // The floor and shadow fades are independent. Dropping the latter
        // must keep the lit floor at the edge of the near cascade.
        fn fade(a: f32, b: f32, x: f32) -> f32 {
            let t = ((x - a) / (b - a)).clamp(0., 1.);
            1. - t * t * (3. - 2. * t)
        }
        let mix = |a: f32, b: f32, w: f32| a * (1. - w) + b * w;
        for d in [7., 14.99, 15., 15.01] {
            let weight = fade(7., 15., d);
            assert_eq!(weight > 0., d < 15.);
            for uv in [0.68, 0.989, 0.99, 0.991] {
                let influence = 0.78 * fade(0.68, 0.99, uv);
                assert_eq!(influence > 0., uv < 0.99);
                for hits in 0..=16 {
                    let shadow = mix(1., hits as f32 / 16., influence);
                    let floor = |s| 0.3 + 1.75 * s;
                    let original = mix(0.7, floor(shadow), weight);
                    let optimized = if weight == 0. {
                        0.7
                    } else {
                        mix(0.7, floor(if influence > 0. { shadow } else { 1. }), weight)
                    };
                    assert_eq!(original, optimized);
                }
            }
        }
    }
    #[test]
    fn validate_shaders() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        for shader in [
            include_str!("shaders/ambient_bounds.wgsl").to_owned(),
            include_str!("shaders/skin.wgsl").to_owned(),
            [COMMON, GEOMETRY].concat(),
            [COMMON, GEOMETRY, TREES].concat(),
            [COMMON, SKY].concat(),
            [COMMON, light_source!("true"), REFLECTION, DEFERRED].concat(),
            [COMMON, light_source!("false"), REFLECTION, DEFERRED].concat(),
            [COMMON, GEOMETRY, LIGHT, REFLECTION, FORWARD].concat(),
            [COMMON, GEOMETRY, REFLECTED_GEOMETRY].concat(),
            [COMMON, LIGHT, DEFERRED, CAPTURE].concat(),
            [COMMON, LIGHT, REFLECTION, LAKE].concat(),
            [COMMON, LIGHT, REFLECTION, LAKE, RIVER].concat(),
            [COMMON, LIGHT, REFLECTION, LAKE, RIVER, SEA].concat(),
            SURF.to_owned(),
            crate::renderer::ocean::FFT.to_owned(),
            crate::renderer::ocean::MAP.to_owned(),
            crate::renderer::ocean::MIP.to_owned(),
        ] {
            let m = naga::front::wgsl::parse_str(&shader)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&shader)));
            Validator::new(ValidationFlags::all(), Capabilities::empty())
                .validate(&m)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&shader)));
        }
    }
}
