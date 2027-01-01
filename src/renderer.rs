use crate::{
    assets::{Assets, Geometry},
    pipeline::*,
    profile::{Profiler, Stage, Timings},
    reflections::{self, FACES, Reflections},
    scene::{Camera, Object, Scene, Shape},
    screen::Screen,
    vertices::Inputs,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::{DVec3, Mat4, Vec3, Vec4};
use std::ops::Range;
use wgpu::{BindingResource as R, *};

mod alpha;
mod ambient;
#[cfg(all(test, target_os = "macos"))]
mod fracture_test;
mod gi_cache;
pub(crate) mod impostor;
mod lake;
pub(crate) mod lake_ranges;
pub(crate) mod lake_view;
mod local_shadow;
mod particles;
#[cfg(any(feature = "editor", feature = "diagnostics"))]
pub(crate) const SHADOW_FACES: usize = local_shadow::CAPACITY;

#[cfg(any(feature = "editor", feature = "diagnostics"))]
impl Renderer {
    pub(crate) fn shadow_usage(&self, id: u32) -> (u32, u32) {
        self.local_shadow
            .as_ref()
            .and_then(|atlas| atlas.records.iter().find(|record| record.id == id))
            .map_or((0, 0), |record| (record.faces, record.drawn))
    }
}
pub(crate) mod occlusion;
pub(crate) mod ocean;
pub(crate) mod poses;
mod receivers;
mod reflection_cache;
pub(crate) mod river;
pub(crate) mod sea;
#[cfg(test)]
mod sea_test;
pub(crate) mod shadow_maps;
mod surface_list;
mod terrain;
pub(crate) mod terrain_tiles;
mod tree_batches;
pub(crate) mod tree_ranges;
pub(crate) mod trunk;
mod woods;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Frame {
    clip: Mat4,
    previous_clip: Mat4,
    inverse: Mat4,
    shadows: [Mat4; 4],
    eye: Vec4,
    sunlight: Vec4,
    ground: Vec4,
    panorama: Vec4,
    viewport: Vec4,
    grid: Vec4,
    reflection: Vec4,
    weather: Vec4,
    lake: Vec4,
    lake_axes: Vec4,
    river: Vec4,
    river_extent: Vec4,
    river_banks: [Vec4; 8],
    sea: Vec4,
    phase: Vec4,
    shadow_shift: Vec4,
    ocean_phase: [Vec4; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct InstanceData {
    model: Mat4,
    previous: Mat4,
    tint: Vec4,
    params: Vec4,
    wind: Vec4,
    previous_wind: Vec4,
}

// The first two records stay inline. An entity with additional marks
// borrows one non-drawn slot at the head of the same storage buffer, shared
// by all its primitives and passes. No new binding or stride for intact draws.
type MarkBlock = [Vec4; crate::vehicle::MAX_BODY_MARKS];
impl InstanceData {
    fn set_marks(&mut self, marks: MarkBlock, first: bool, instances: &mut Vec<Self>) {
        self.wind = marks[0];
        self.previous_wind = marks[1];
        // Rigid transforms have an implicit last row. XYZ of the previous
        // world position remains unmodified. See mark_at in dents.wgsl.
        self.previous.w_axis.w = if marks[2].w < 0. {
            let count = marks.iter().take_while(|v| v.w < 0.).count();
            let key = instances.len() * 16 + count;
            // wgpu's storage binding byte limit bounds the prefix. Integers
            // through 2^24 are exactly representable in the affine W slot.
            assert!(key < 1 << 24);
            instances.push(bytemuck::cast(marks));
            if first { -(key as f32) } else { key as f32 }
        } else if first {
            0.
        } else {
            1.
        };
    }

    fn mark_block<'a>(&self, instances: &'a [Self]) -> Option<&'a MarkBlock> {
        let key = self.previous.w_axis.w.abs() as usize;
        (self.wind.w < -1. && key > 2).then(|| bytemuck::cast_ref(&instances[key >> 4]))
    }

    // On a rigid panel the shader reuses both wind vectors for permanent
    // presses. Keep its bounds conservative even on a scaled fallback mesh.
    fn dent_padding(&self) -> Vec3 {
        if self.wind.w >= 0. {
            return Vec3::ZERO;
        }
        let radius = |v: Vec4| {
            let word = (-v.w) as u32;
            if word & 4096 != 0 {
                0.1
            } else {
                ((word & 4095) >> 3) as f32 * 0.01
            }
        };
        let scale = Vec3::new(
            self.model.x_axis.length(),
            self.model.y_axis.length(),
            self.model.z_axis.length(),
        );
        if self.wind.w == -1. {
            return Vec3::splat(self.wind.z * 0.45) / scale.max(Vec3::splat(1e-5));
        }
        // Beyond two marks the shader bounds the combined displacement
        // to 42 cm before adding at most 22 cm of bumper travel.
        let reach = if self.previous.w_axis.w.abs() > 2. {
            0.42
        } else {
            (radius(self.wind) + radius(self.previous_wind)) * 0.42
        };
        Vec3::splat(reach + 0.22) / scale.max(Vec3::splat(1e-5))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct GpuLight {
    pos_inv_range: Vec4,
    color_kind: Vec4,
    dir_outer: Vec4,
    cone_pad: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct GpuLights {
    count: [u32; 4],
    items: [GpuLight; crate::scene::MAX_LIGHTS],
    shadow_clip: [local_shadow::Projection; local_shadow::CAPACITY],
}

fn active_lights(scene: &Scene, focus: Vec3) -> Vec<&crate::scene::LocalLight> {
    if scene.lights.is_empty() {
        return Vec::new();
    }
    let mut list: Vec<(f32, &crate::scene::LocalLight)> = scene
        .lights
        .iter()
        .filter(|l| l.intensity > 0. && l.range > 0.)
        .map(|l| {
            let local = (l.position - scene.origin).as_vec3();
            (local.distance_squared(focus), l)
        })
        .collect();
    if list.len() > crate::scene::MAX_LIGHTS {
        list.select_nth_unstable_by(crate::scene::MAX_LIGHTS, |a, b| {
            a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id))
        });
        list.truncate(crate::scene::MAX_LIGHTS);
        list.sort_unstable_by_key(|(_, light)| light.id);
    }
    list.into_iter().map(|(_, light)| light).collect()
}

fn pack_lights(scene: &Scene, list: &[&crate::scene::LocalLight]) -> GpuLights {
    let mut out = GpuLights::zeroed();
    out.count[0] = list.len() as u32;
    for (slot, l) in out.items.iter_mut().zip(list) {
        let local = (l.position - scene.origin).as_vec3();
        let is_spot = matches!(l.kind, crate::scene::LightKind::Spot);
        let (dir, cos_outer, inv_cone) = if is_spot {
            let outer = l
                .outer_angle
                .clamp(0.01, std::f32::consts::FRAC_PI_2 - 0.01);
            let inner = (outer * (1. - l.penumbra.clamp(0., 1.))).min(outer);
            let co = outer.cos();
            let ci = inner.cos();
            (
                l.direction.normalize_or(Vec3::NEG_Y),
                co,
                1. / (ci - co).max(1e-4),
            )
        } else {
            (Vec3::NEG_Y, -1., 1.)
        };
        *slot = GpuLight {
            pos_inv_range: local.extend(1. / l.range.max(1e-4)),
            color_kind: (l.color * l.intensity).extend(f32::from(is_spot)),
            dir_outer: dir.extend(cos_outer),
            cone_pad: Vec4::new(inv_cone, 0., 0., 0.),
        };
    }
    out
}

const MIRROR: usize = VIEW_COUNT + FACES;
struct Buffers {
    capacity: usize,
    instances: Buffer,
    lights: Buffer,
    views: [(Buffer, BindGroup); MIRROR + 1],
    shadow_views: Vec<(Buffer, BindGroup)>,
}
impl Buffers {
    fn new(device: &Device, pipes: &Pipelines, capacity: usize, sea: Option<&sea::Sea>) -> Self {
        let create = |size, usage| {
            device.create_buffer(&BufferDescriptor {
                label: None,
                size: size as u64,
                usage: BufferUsages::COPY_DST | usage,
                mapped_at_creation: false,
            })
        };
        let instances = create(size_of::<InstanceData>() * capacity, BufferUsages::STORAGE);
        let lights = create(size_of::<GpuLights>(), BufferUsages::UNIFORM);
        let views = std::array::from_fn(|_| Self::view(device, pipes, &instances, &lights, sea));
        Self {
            capacity,
            instances,
            lights,
            views,
            shadow_views: Vec::new(),
        }
    }

    fn view(
        device: &Device,
        pipes: &Pipelines,
        instances: &Buffer,
        lights: &Buffer,
        sea: Option<&sea::Sea>,
    ) -> (Buffer, BindGroup) {
        let uniform = device.create_buffer(&BufferDescriptor {
            label: Some("Frame uniforms"),
            size: size_of::<Frame>() as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });
        let group = bind(
            device,
            &pipes.frame,
            &[
                uniform.as_entire_binding(),
                instances.as_entire_binding(),
                // The depth-only shaders never sample the coast.
                sea.and_then(|s| s.coast.as_ref())
                    .map_or(instances, |c| &c.state)
                    .as_entire_binding(),
                lights.as_entire_binding(),
            ],
        );
        (uniform, group)
    }

    fn reserve_shadow_views(&mut self, device: &Device, pipes: &Pipelines, count: usize) {
        while self.shadow_views.len() < count {
            self.shadow_views.push(Self::view(
                device,
                pipes,
                &self.instances,
                &self.lights,
                None,
            ));
        }
    }
}

pub struct Renderer {
    pub profiler: Option<Profiler>,
    particles: Option<particles::Particles>,
    pub(crate) poses: poses::Poses,
    pipes: Pipelines,
    buffers: Buffers,
    width: u32,
    height: u32,
    hdr: TextureView,
    normals: TextureView,
    depth: TextureView,
    velocity: TextureView,
    sun_uv: [f32; 2],
    coat: TextureView,
    albedo: TextureView,
    emissive: TextureView,
    gbuffer: BindGroup,
    env: BindGroup,
    shadows: [TextureView; 4],
    maps: shadow_maps::Maps,
    local_shadow: Option<local_shadow::Atlas>,
    ambient: ambient::Bounds,
    sky: TextureView,
    pub clouds: crate::clouds::Clouds,
    pub fog: crate::fog::Fog,
    pub depth_of_field: bool,
    pub transmission: bool,
    pub water: bool,
    pub lake_culling: bool,
    pub plant_culling: bool,
    pub tree_batching: bool,
    pub plant_work: [u64; 4],
    pub terrain_work: [u64; 3],
    pub lake_work: [u64; 6],
    #[cfg(test)]
    mirror_rect: [u32; 4],
    lake_capture: Option<lake::Capture>,
    sea: Option<sea::Sea>,
    pub wind: bool,
    pub occlusion: bool,
    pub occlusion_counts: [u32; 2],
    pub tree_impostors: bool,
    pub impostor_counts: [u32; 2],
    pub vegetation_lod: bool,
    pub static_lod: bool,
    pub static_lod_work: [u64; 15],
    pub pick_work: [u64; 2],
    pub vegetation_triangles: [(u64, u64); 2],
    previous_weather: f64,
    windy_cascades: [bool; 3],
    view_limited: [bool; 3],
    background: BindGroup,
    pub(crate) screen: Screen,
    #[cfg(target_os = "macos")]
    format: TextureFormat,
    #[cfg(target_os = "macos")]
    pub frame_gen_supported: bool,
    #[cfg(target_os = "macos")]
    pub frame_gen: bool,
    #[cfg(target_os = "macos")]
    metalfx: Option<crate::metalfx::FrameGen>,
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) editor_origin: [u32; 2],
    prev: Camera,
    prev_origin: DVec3,
    last_sun: Vec4,
    pub(crate) last_lights: Vec<u32>,
    middle_incomplete: bool,
    captured_sun: Vec4,
    pub strict_assets: bool,
    pub probe_gi: bool,
    pub local_reflections: bool,
    reflection_env: BindGroup,
    reflections: Reflections,
    reflection_cache: reflection_cache::Cache,
    pub reflection_work: [u64; 12],
    gi_cache: gi_cache::Cache,
    pub gi_work: [u64; 8],
    #[cfg(feature = "live-check")]
    pub patch_work: [u32; 2],
    pub(crate) probes: crate::probes::Probes,
    frame: u32,
}

struct Batch<'a> {
    mesh: &'a Geometry,
    indices: Range<u32>,
    instances: Range<u32>,
}

// Walk in original triangle order, including for transparent surfaces. With
// one painted node, an otherwise contiguous batch usually needs at most
// three ranges, regardless of the number of unmodified nodes.
fn color_runs(
    spans: impl Iterator<Item = (Range<u32>, Vec4)>,
    mut emit: impl FnMut(Range<u32>, Vec4),
) {
    let mut run: Option<(Range<u32>, Vec4)> = None;
    for (span, tint) in spans {
        if let Some((current, color)) = &mut run
            && *color == tint
            && current.end == span.start
        {
            current.end = span.end;
        } else if let Some((previous, color)) = run.replace((span, tint)) {
            emit(previous, color);
        }
    }
    if let Some((span, tint)) = run {
        emit(span, tint);
    }
}

fn draw(render: &mut RenderPass, batches: &[Batch], projections: u32) {
    draw_inputs(render, batches, projections, Inputs::Surface);
}

fn draw_inputs(render: &mut RenderPass, batches: &[Batch], projections: u32, inputs: Inputs) {
    draw_batches(render, batches, projections, inputs, None);
}
fn draw_surface(
    render: &mut RenderPass,
    batches: &[Batch],
    projections: u32,
    pipelines: (&RenderPipeline, &RenderPipeline),
) {
    render.set_pipeline(pipelines.0);
    draw_batches(
        render,
        batches,
        projections,
        Inputs::Surface,
        Some(pipelines),
    );
}
// Preserve instance order on depth ties. Only the verified opaque variants
// omit the alpha test. Paged terrain keeps its original vertex layout.
fn draw_cube(render: &mut RenderPass, batches: &[Batch], pipes: &Pipelines, damaged: bool) {
    let kind = |b: &Batch| match b.mesh {
        m if m.regions.is_some() => &pipes.reflected_geometry,
        m if !m.masked && !m.double_sided => {
            if damaged {
                &pipes.reflected_single
            } else {
                &pipes.intact_reflected_single
            }
        }
        m if !m.masked => {
            if damaged {
                &pipes.reflected_opaque
            } else {
                &pipes.intact_reflected_opaque
            }
        }
        m if m.double_sided && m.leaf_mask.is_some() => &pipes.reflected_leaf,
        _ => &pipes.reflected_geometry,
    };
    for group in batches.chunk_by(|a, b| std::ptr::eq(kind(a), kind(b))) {
        draw_surface(
            render,
            group,
            1,
            (kind(&group[0]), &pipes.terrain_reflected_geometry),
        );
    }
}
fn draw_batches(
    render: &mut RenderPass,
    batches: &[Batch],
    projections: u32,
    inputs: Inputs,
    pipelines: Option<(&RenderPipeline, &RenderPipeline)>,
) {
    for group in batches.chunk_by(|a, b| std::ptr::eq(a.mesh, b.mesh)) {
        let mesh = group[0].mesh;
        if inputs != Inputs::Position {
            let group = if inputs == Inputs::Mask {
                mesh.leaf_mask.as_ref().unwrap_or(&mesh.material)
            } else {
                &mesh.material
            };
            render.set_bind_group(1, group, &[]);
        }
        if let Some(regions) = &mesh.regions {
            debug_assert!(pipelines.is_some() || inputs == Inputs::Position);
            for batch in group {
                let instances = &batch.instances;
                regions.draw(
                    render,
                    mesh,
                    batch.indices.clone(),
                    (instances.start * projections)..(instances.end * projections),
                    pipelines,
                );
            }
            continue;
        }
        mesh.vertex.bind(render, inputs);
        render.set_index_buffer(mesh.index.slice(..), mesh.index_format);
        // LOD may split an instance run. Bind the shared mesh only once.
        for batch in group {
            let instances = &batch.instances;
            render.draw_indexed(
                batch.indices.clone(),
                0,
                (instances.start * projections)..(instances.end * projections),
            );
        }
    }
}

// The first damaged car must not turn on the more expensive vertex path
// for a whole world. Keep mixed instanced draws intact and never reorder
// batches, even at equal depth. No per-batch checks in an intact scene.
fn damage_runs<'a, 'm>(
    batches: &'a [Batch<'m>],
    instances: Option<&[InstanceData]>,
    mut draw: impl FnMut(&'a [Batch<'m>], bool),
) {
    let Some(items) = instances else {
        draw(batches, false);
        return;
    };
    let mut start = 0;
    let mut previous = false;
    for (i, batch) in batches.iter().enumerate() {
        let changed = batch
            .instances
            .clone()
            .any(|k| items[k as usize].wind.w < 0.);
        if changed != previous {
            if i > start {
                draw(&batches[start..i], previous);
            }
            start = i;
            previous = changed;
        }
    }
    if start < batches.len() {
        draw(&batches[start..], previous);
    }
}

// Only moving surfaces need the extra previous-position stream. Keep the
// original depth-tie order and the original layouts for all static draws.
fn draw_camera(
    render: &mut RenderPass,
    batches: &[Batch],
    pipes: &Pipelines,
    masked: bool,
    marked: Option<&[InstanceData]>,
) {
    let posed = |b: &Batch| b.mesh.vertex.pose.is_some();
    for group in batches.chunk_by(|a, b| posed(a) == posed(b)) {
        if posed(&group[0]) {
            render.set_pipeline(if masked {
                &pipes.posed_masked
            } else {
                &pipes.posed
            });
            draw_inputs(render, group, 1, Inputs::Motion);
        } else if masked {
            draw_cutouts(render, group, Inputs::Surface, &pipes.masked, &pipes.leaf);
        } else {
            damage_runs(group, marked, |run, damaged| {
                let opaque = if damaged {
                    &pipes.opaque
                } else {
                    &pipes.intact_opaque
                };
                draw_surface(render, run, 1, (opaque, &pipes.terrain_opaque));
            });
        }
    }
}

// Batch only adjacent materials, preserving the existing order at equal depths.
fn draw_cutouts(
    render: &mut RenderPass,
    batches: &[Batch],
    inputs: Inputs,
    general: &RenderPipeline,
    leaf: &RenderPipeline,
) {
    let simple = |b: &Batch| b.mesh.leaf_mask.is_some();
    for group in batches.chunk_by(|a, b| simple(a) == simple(b)) {
        render.set_pipeline(if simple(&group[0]) { leaf } else { general });
        draw_inputs(render, group, 1, inputs);
    }
}

fn halton(mut n: u32, base: u32) -> f32 {
    let mut sum = 0.;
    let mut weight = 1.;
    while n > 0 {
        weight /= base as f32;
        sum += (n % base) as f32 * weight;
        n /= base;
    }
    sum - 0.5
}

pub(crate) fn up(v: Vec3) -> Vec3 {
    if v.y.abs() > 0.999 { Vec3::Z } else { Vec3::Y }
}

// Approximate the fraction of the upper hemisphere occupied by a crown.
// Project the XZ footprint towards the eye and soften the near limit so
// walking through a small frond cannot switch the whole atmosphere.
fn crown_cover(model: Mat4, min: Vec3, max: Vec3, eye: Vec3) -> f32 {
    let offset = model.transform_point3((min + max) * 0.5) - eye;
    if offset.y <= 0. {
        return 0.;
    }
    let extent = max - min;
    let area = extent.x * extent.z * model.x_axis.length() * model.z_axis.length();
    let d2 = offset.length_squared() + 4.;
    area * offset.y / (d2.sqrt() * (std::f32::consts::TAU * d2 + area))
}

pub(crate) fn perspective(fov: f32, aspect: f32) -> Mat4 {
    // Reverse the physical planes directly in the projection. Subtracting
    // a conventional depth from 1 afterwards would already have lost bits.
    Mat4::perspective_rh(fov, aspect, 500., 0.05)
}

fn jittered_clip(camera: Camera, width: f32, height: f32, sample: u32) -> Mat4 {
    let mut projection = perspective(camera.fov.to_radians(), width / height);
    projection.z_axis.x += 2. * halton(sample, 2) / width;
    projection.z_axis.y += 2. * halton(sample, 3) / height;
    let dir = (camera.focus - camera.eye).normalize();
    projection * Mat4::look_to_rh(camera.eye, dir, camera.up(dir))
}

// Inverse projection maps the opposite Halton offset to a world ray
// delta per metre of view depth. Only for a translating/rotating camera.
fn receiver_shift(clip: Mat4, previous: Mat4, width: f32, height: f32, sample: u32) -> Vec4 {
    if clip == previous {
        return Vec4::ZERO;
    }
    let inverse = clip.inverse();
    let shift = inverse.x_axis * (-2. * halton(sample, 2) / width)
        + inverse.y_axis * (-2. * halton(sample, 3) / height);
    shift.with_w(1.)
}
fn camera_cut(previous: Camera, camera: Camera) -> bool {
    let before = previous.focus - previous.eye;
    let now = camera.focus - camera.eye;
    let travel = previous.eye.distance(camera.eye);
    let shift = match (previous.mount, camera.mount) {
        (Some(a), Some(b)) if a.root == b.root => {
            // Normal forward driving easily moves a metre between frames.
            // Compare camera offsets in the chassis frame. Keep true cuts,
            // large rolls and teleports out of temporal history.
            if a.up.dot(b.up) < 0.94 || travel > 6. {
                return true;
            }
            a.eye.distance(b.eye) as f32
        }
        (None, None) => travel,
        _ => return true,
    };
    // The color history cannot follow a cut. Keep exposure adaptation
    // independent so one large orbit input doesn't cause a flash.
    before.normalize().dot(now.normalize()) < 0.94
        || shift > 0.35 * before.length().min(now.length()).max(0.5)
        || (camera.fov / previous.fov - 1.).abs() > 0.2
}

const SUN_RADII: [f32; 3] = [5., 20., 90.];

#[cfg(test)]
fn cascades(sun: Vec3, focus: Vec3) -> [Mat4; 3] {
    anchored_cascades(sun, focus, DVec3::ZERO)
}

// A shift by an integer number of metres isn't generally an integer number
// of shadow texels after rotation into light space. Preserve that fraction.
#[cfg(test)]
fn anchored_cascades(sun: Vec3, focus: Vec3, offset: DVec3) -> [Mat4; 3] {
    focused_cascades(sun, focus, offset, None)
}

fn focused_cascades(sun: Vec3, focus: Vec3, offset: DVec3, carrier: Option<Vec3>) -> [Mat4; 3] {
    let rotation = Mat4::look_to_rh(Vec3::ZERO, -sun, up(sun));
    let center = rotation.transform_point3(focus);
    let rotated = rotation.as_dmat4().transform_vector3(offset);
    SUN_RADII.map(|r| {
        // On a moving mount, align only the nearest footprint in carrier
        // space. The other two cascades remain locked to the world grid.
        let rotated = if r == SUN_RADII[0]
            && let Some(p) = carrier
        {
            rotation.as_dmat4().transform_vector3(-p.as_dvec3())
        } else {
            rotated
        };
        let texel = 2. * r / MAP_SIZE as f32;
        let align = |v: f32, delta: f64| {
            let sub = (delta % f64::from(texel)) as f32;
            ((v + sub) / texel).round() * texel - sub
        };
        let x = align(center.x, rotated.x);
        let y = align(center.y, rotated.y);
        Mat4::orthographic_rh(
            x - r,
            x + r,
            y - r,
            y + r,
            -center.z - 160.,
            -center.z + 160.,
        ) * rotation
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShadowUpdate {
    Reuse,
    Full,
    Outer,
    FillCenter,
}

// Geometry includes changes to the shadow focus. Keep overhead AO, which
// also affects local light and reflections. A zero-power sun contributes
// nothing after filtering. Rebuild all its cascades before it returns.
fn shadow_updates(
    geometry_changed: bool,
    previous: Vec4,
    sunlight: Vec4,
    needs_center: bool,
    middle_incomplete: bool,
) -> [ShadowUpdate; 4] {
    use ShadowUpdate::*;
    if sunlight.w == 0. {
        return [
            Reuse,
            Reuse,
            Reuse,
            if geometry_changed { Full } else { Reuse },
        ];
    }
    if geometry_changed || previous.w == 0. || previous.truncate() != sunlight.truncate() {
        return [
            Full,
            if needs_center { Full } else { Outer },
            Outer,
            if geometry_changed { Full } else { Reuse },
        ];
    }
    // A reflection can be scheduled just after the sun stops. Add the
    // omitted casters to the retained depth without redrawing the rest.
    if needs_center && middle_incomplete {
        return [Reuse, FillCenter, Reuse, Reuse];
    }
    [Reuse; 4]
}

// The next cascade is sampled from 0.96 of the inner map onwards.
// All projections share the same sun direction. Leave 15 cm (near)
// and 60 cm (middle) for normal offsets, the PCF disk and bilinear taps.
const SHADOW_CORE: f32 = 0.93;

fn inside_shadow_core(m: Mat4, min: Vec3, max: Vec3) -> bool {
    let center = ((min + max) * 0.5).extend(1.);
    let extent = (max - min) * 0.5;
    [m.row(0), m.row(1)]
        .into_iter()
        .all(|row| row.dot(center).abs() + row.truncate().abs().dot(extent) < SHADOW_CORE)
}

// Keep the underside map fixed to the world grid when the focus moves.
// A few centimetres of slack keep the base of a slightly embedded prop.
fn floor_view(focus: Vec3, height: f32) -> Mat4 {
    const TEXEL: f32 = 16. / MAP_SIZE as f32;
    let snapped = (focus / TEXEL).round() * TEXEL;
    let eye = Vec3::new(snapped.x, height - 0.025, snapped.z);
    Mat4::orthographic_rh(-8., 8., -8., 8., 0., 4.) * Mat4::look_to_rh(eye, Vec3::Y, Vec3::Z)
}

fn reaches_above(model: Mat4, min: Vec3, max: Vec3, height: f32) -> bool {
    let y = model.row(1);
    let extent = y.truncate();
    y.w + (extent * min).max(extent * max).element_sum() > height
}

// Homogeneous AABB test: also valid for meshes that cross the near plane.
fn visible(m: Mat4, min: Vec3, max: Vec3) -> bool {
    let center = ((min + max) * 0.5).extend(1.);
    let extent = (max - min) * 0.5;
    let [x, y, z, w] = m.transpose().to_cols_array_2d().map(Vec4::from_array);
    // Combine the rows before taking absolute values. In a perspective
    // projection the correlated z and w terms mostly cancel on the far plane.
    [w + x, w - x, w + y, w - y, z, w - z]
        .into_iter()
        .all(|plane| plane.dot(center) + plane.truncate().abs().dot(extent) >= 0.)
}

// A probe inside a small vehicle or prop would see its cabin or chassis
// instead of the space around it. Larger architectural meshes stay visible.
fn encloses_capture(model: Mat4, meshes: &[Geometry], center: Vec3) -> bool {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for mesh in meshes {
        min = min.min(mesh.min);
        max = max.max(mesh.max);
    }
    let extent = max - min;
    let scale = Vec3::new(
        model.x_axis.length(),
        model.y_axis.length(),
        model.z_axis.length(),
    );
    if (extent * scale).length_squared() > 36. || scale.min_element() <= 0. {
        return false;
    }
    let local = model.inverse().transform_point3(center);
    local.cmpge(min).all() && local.cmple(max).all()
}
impl Renderer {
    pub fn new(
        device: &Device,
        width: u32,
        height: u32,
        format: TextureFormat,
        environment: &crate::environment::Environment,
        previous: Option<&mut Self>,
    ) -> Self {
        #[cfg(all(target_os = "macos", feature = "editor"))]
        let editor_origin = previous.as_ref().map_or([0, 0], |r| r.editor_origin);
        // The shore is world-space state, independent of the drawable size.
        let sea = previous.and_then(|r| r.sea.take());
        let pipes = Pipelines::new(device);
        let buffers = Buffers::new(device, &pipes, 64, sea.as_ref());
        let view = |label, format| {
            target(device, label, width, height, 1, format).create_view(&Default::default())
        };
        let hdr = copyable_target(
            device,
            "Scene radiance",
            width,
            height,
            1,
            HDR,
            TextureUsages::COPY_DST,
        )
        .create_view(&Default::default());
        #[cfg(test)]
        let depth = copyable_target(
            device,
            "Scene depth",
            width,
            height,
            1,
            DEPTH,
            TextureUsages::COPY_SRC,
        )
        .create_view(&Default::default());
        #[cfg(not(test))]
        let depth = view("Scene depth", DEPTH);
        #[cfg(test)]
        let albedo = copyable_target(
            device,
            "Base and metalness",
            width,
            height,
            1,
            BASE,
            TextureUsages::COPY_SRC,
        )
        .create_view(&Default::default());
        #[cfg(not(test))]
        let albedo = view("Base and metalness", BASE);
        let normals = view("Normals and roughness", HDR);
        let background = bind(
            device,
            &pipes.background,
            &[R::TextureView(&hdr), R::TextureView(&normals)],
        );
        let emissive = view("Emission and occlusion", HDR);
        let coat = view("Clear coat and roughness", COAT);
        let velocity = view("UV velocity", VELOCITY);
        let gbuffer = bind(
            device,
            &pipes.gbuffer,
            &[
                R::TextureView(&albedo),
                R::TextureView(&normals),
                R::TextureView(&emissive),
                R::TextureView(&depth),
                R::TextureView(&coat),
            ],
        );
        let (atlas_view, shadows) = shadow_maps::depth(device, false);
        let sky = target(device, "Atmosphere", 512, 256, 1, HDR).create_view(&Default::default());
        let linear = SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        };
        let compare = device.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            ..linear.clone()
        });
        let env_sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            mipmap_filter: FilterMode::Linear,
            ..linear
        });
        let clouds = crate::clouds::Clouds::new(device, &environment.cloud_noise, &env_sampler);
        let source = shadow_maps::DepthSource {
            atlas: &atlas_view,
            compare: &compare,
            linear: &env_sampler,
            panorama: &environment.view,
            clouds: &clouds.view,
        };
        let fog = crate::fog::Fog::new(device, [width, height], source);
        let probes = crate::probes::Probes::new(device, &pipes, source);
        let reflections = Reflections::new(device, &env_sampler, &pipes.gbuffer);
        let ambient = ambient::Bounds::new(device, &shadows[3]);
        let maps = shadow_maps::Maps {
            compare,
            linear: env_sampler,
            panorama: environment.view.clone(),
            sky: sky.clone(),
            clouds: clouds.view.clone(),
            fog: fog.volume.clone(),
        };
        let (env, reflection_env) =
            maps.lighting(device, &pipes, &atlas_view, &ambient, &probes, &reflections);
        Self {
            pipes,
            buffers,
            width,
            height,
            hdr,
            normals,
            depth,
            velocity,
            albedo,
            coat,
            sun_uv: environment.sun_uv,
            emissive,
            gbuffer,
            env,
            shadows,
            maps,
            local_shadow: None,
            particles: None,
            ambient,
            sky,
            clouds,
            fog,
            depth_of_field: false,
            transmission: true,
            water: true,
            lake_culling: true,
            plant_culling: true,
            tree_batching: true,
            plant_work: [0; 4],
            terrain_work: [0; 3],
            lake_work: [0; 6],
            #[cfg(test)]
            mirror_rect: [0; 4],
            lake_capture: None,
            sea,
            wind: true,
            profiler: None,
            poses: poses::Poses::default(),
            occlusion: true,
            occlusion_counts: [0; 2],
            tree_impostors: true,
            impostor_counts: [0; 2],
            vegetation_lod: true,
            static_lod: true,
            static_lod_work: [0; 15],
            pick_work: [0; 2],
            vegetation_triangles: [(0, 0); 2],
            previous_weather: 0.,
            windy_cascades: [false; 3],
            view_limited: [false; 3],
            background,
            screen: Screen::new(device, width, height, format),
            #[cfg(target_os = "macos")]
            format,
            #[cfg(target_os = "macos")]
            frame_gen_supported: crate::metalfx::is_supported(device),
            #[cfg(target_os = "macos")]
            frame_gen: false,
            #[cfg(target_os = "macos")]
            metalfx: None,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            editor_origin,
            prev: Camera::default(),
            prev_origin: DVec3::ZERO,
            last_sun: Vec4::ZERO,
            last_lights: Vec::new(),
            middle_incomplete: false,
            captured_sun: Vec4::ZERO,
            strict_assets: false,
            probe_gi: true,
            local_reflections: true,
            reflection_env,
            reflections,
            reflection_cache: Default::default(),
            reflection_work: [0; 12],
            gi_cache: Default::default(),
            gi_work: [0; 8],
            #[cfg(feature = "live-check")]
            patch_work: [0; 2],
            probes,
            frame: 0,
        }
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn clear_frame_gen(&mut self) {
        self.metalfx = None;
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn reset_frame_gen(&mut self) {
        if let Some(fg) = self.metalfx.as_mut() {
            fg.reset_history();
        }
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn has_pending_generated_frame(&self) -> bool {
        self.frame_gen
            && self
                .metalfx
                .as_ref()
                .is_some_and(crate::metalfx::FrameGen::has_pending_real)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn present_pending_frame(
        &mut self,
        device: &Device,
        queue: &Queue,
        output: &TextureView,
    ) -> bool {
        if !self.frame_gen {
            return false;
        }
        let Some(fg) = self.metalfx.as_mut() else {
            return false;
        };
        #[cfg(feature = "editor")]
        let origin = self.editor_origin;
        #[cfg(not(feature = "editor"))]
        let origin = [0, 0];
        fg.present_pending(device, queue, output, origin)
    }

    #[cfg(target_os = "macos")]
    fn prepare_frame_gen(
        metalfx: &mut Option<crate::metalfx::FrameGen>,
        enabled: bool,
        device: &Device,
        queue: &Queue,
        width: u32,
        height: u32,
        format: TextureFormat,
    ) -> bool {
        if !enabled {
            *metalfx = None;
            return false;
        }
        let matches = metalfx
            .as_ref()
            .is_some_and(|fg| fg.matches(width, height, format));
        if !matches {
            *metalfx = crate::metalfx::FrameGen::new(device, queue, width, height, format);
        }
        if let Some(fg) = metalfx.as_mut() {
            fg.cancel_pending();
            true
        } else {
            false
        }
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn pipes(&self) -> &Pipelines {
        &self.pipes
    }

    // The editor needs the actual model components before restoring saved
    // transforms. Keep the normal render path's cache invalidation intact.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) fn editor_prepare(
        &self,
        device: &Device,
        queue: &Queue,
        scene: &mut Scene,
        assets: &mut Assets,
    ) -> Result<(), String> {
        if scene.reset {
            assets.retry_failed();
        }
        for (_, object) in scene.world.query::<&Object>().iter() {
            if matches!(object.shape, Shape::Model(_) | Shape::Lantern) {
                scene.reset |= assets.prepare(
                    &object.shape,
                    device,
                    queue,
                    &self.pipes,
                    self.strict_assets,
                )?;
            }
        }
        Ok(())
    }

    pub fn render(
        &mut self,
        device: &Device,
        queue: &Queue,
        output: &TextureView,
        scene: &mut Scene,
        assets: &mut Assets,
        dt: f32,
    ) -> Result<(), String> {
        let mut reset = scene.reset;
        if reset {
            assets.retry_failed();
        }
        // A polished convex object is an ideal capture centre. Prefer a
        // large, smooth metal sphere near the focus, otherwise use the focus.
        let mut center = scene.camera.focus;
        let mounted = scene.camera.mount.and_then(|m| {
            let body = scene.world.get::<&Object>(m.root).ok()?;
            #[cfg(feature = "editor")]
            if scene.editor_hidden.contains(&body.id) {
                return None;
            }
            Some((m.root, body.transform.w_axis.truncate()))
        });
        let mut score = 0.;
        let mut glossy = false;
        let mut lake = None;
        let mut lake_object = None;
        let mut river_object = None;
        let mut seabed = None;
        let mut sea_position = Vec3::ZERO;
        let mut ocean_phase = [Vec4::ZERO; 3];
        let mut surface_phase = Vec3::ZERO;
        let phase = scene.phase();
        let mut valley = None;
        self.poses.begin(scene);
        let avatar = scene.controlled_avatar();
        for sound in &mut scene.sounds {
            sound.sample = None;
        }
        for (entity, (o, playback)) in scene
            .world
            .query_mut::<(&Object, Option<&mut crate::scene::Playback>)>()
        {
            if matches!(&o.shape,Shape::Model(p) if p==crate::stream::SOURCE) {
                valley = Some((&o.shape, o.transform));
            }
            reset |= assets.prepare(&o.shape, device, queue, &self.pipes, self.strict_assets)?;
            if matches!(o.shape, Shape::Model(_) | Shape::Lantern)
                && let Some(meshes) = assets.meshes.get(&o.shape)
            {
                let mut clip = playback.filter(|p| !p.invalid);
                let footing = scene
                    .physics
                    .as_deref()
                    .filter(|_| avatar == Some(entity))
                    .map(|world| poses::Footing(world, o));
                let requested = clip.as_ref().is_some_and(|p| p.has_request());
                scene.dirty |= match self.poses.prepare(
                    device,
                    queue,
                    entity,
                    meshes,
                    clip.as_deref_mut(),
                    footing,
                ) {
                    Ok(changed) => changed,
                    Err(e) if !self.strict_assets && clip.is_some() => {
                        // A misspelled clip must not close the editor or prevent hot reload.
                        let playback = clip.as_deref_mut().unwrap();
                        // A bad target has already been discarded. A bad initial clip
                        // can still have a valid play() waiting for the GLB to load.
                        let mut retry = None;
                        if requested {
                            if playback.has_request() {
                                playback.reset_to_rest();
                            }
                            retry = self
                                .poses
                                .prepare(device, queue, entity, meshes, Some(playback), None)
                                .ok();
                        }
                        let fallback = if retry.is_some() {
                            "Continuing playback"
                        } else {
                            "Using the rest pose"
                        };
                        let warning = format!("{:?}: {e}. {fallback}.", o.shape);
                        #[cfg(any(
                            feature = "diagnostics",
                            all(feature = "editor", target_os = "macos")
                        ))]
                        playback.diagnostic_error.get_or_insert(e);
                        #[cfg(target_arch = "wasm32")]
                        web_sys::console::warn_1(&warning.into());
                        #[cfg(not(target_arch = "wasm32"))]
                        eprintln!("{warning}");
                        if let Some(changed) = retry {
                            changed
                        } else {
                            playback.invalid = true;
                            self.poses
                                .prepare(device, queue, entity, meshes, None, None)?
                        }
                    }
                    Err(e) => return Err(format!("{:?}: {e}", o.shape)),
                };
                if let Some(p) = clip.filter(|p| !p.invalid) {
                    crate::audio::sample(&mut scene.sounds, entity, p);
                    p.advance(dt);
                }
            }
            #[cfg(feature = "editor")]
            if scene.editor_hidden.contains(&o.id) {
                continue;
            }
            if let Some(mesh) = assets.meshes.get(&o.shape).and_then(|g| g.first()) {
                if (mesh.lake.is_some() || mesh.river.is_some() || mesh.sea.is_some())
                    && (lake.is_some() || river_object.is_some() || seabed.is_some())
                {
                    return Err("Only one water surface per scene is supported".into());
                }
                if mesh.lake.is_some() || mesh.river.is_some() || mesh.sea.is_some() {
                    // A remote basin can be visited after starting at zero.
                    // Keep small waves and shoreline noise local to its asset.
                    surface_phase = (scene.origin - o.position).as_vec3();
                }
                if let Some(marker) = mesh.lake.as_deref() {
                    lake = Some(lake::Lake::new(o.transform * *marker)?);
                    lake_object = Some((&o.shape, o.transform));
                }
                if let Some(bed) = mesh.sea.as_ref() {
                    sea_position = o.transform.w_axis.truncate();
                    if o.transform != Mat4::from_translation(sea_position) {
                        return Err(
                            "Sea and ocean surfaces require unit scale and no rotation".into()
                        );
                    }
                    if matches!(bed.as_ref(), sea::Domain::Open { .. }) {
                        // Open water follows the eye. Reduce the phase on the
                        // CPU before sampling any of the three FFT bands.
                        let d = scene.origin - o.position;
                        ocean_phase = ocean::WIDTH.map(|period| {
                            let w = f64::from(period);
                            Vec4::new((d.x % w) as f32, (d.z % w) as f32, 0., 0.)
                        });
                        // Each analytic chop frequency is a multiple of .01.
                        let period = 100. * std::f64::consts::TAU;
                        ocean_phase[0].z = (d.x % period) as f32;
                        ocean_phase[0].w = (d.z % period) as f32;
                        sea_position.x = 0.;
                        sea_position.z = 0.;
                    }
                    seabed = Some(bed.clone());
                }
                if mesh.river.is_some() {
                    river_object = Some((&o.shape, o.transform));
                }
            }
            if self.local_reflections
                && o.shape == Shape::Sphere
                && o.roughness < 0.46
                && o.metallic > 0.35
            {
                let pos = o.transform.w_axis.truncate();
                let dist = pos.distance_squared(scene.camera.focus);
                let size = o
                    .transform
                    .x_axis
                    .length()
                    .min(o.transform.y_axis.length())
                    .min(o.transform.z_axis.length());
                let value = size * o.metallic * (1. - o.roughness) / (1. + dist);
                if dist < 9. && value > score {
                    score = value;
                    center = pos;
                }
            }
        }
        // A probe inside a moving assembly would see the inside of its own
        // doors, gauges and tyres. Exclude the owner as a unit, not by model
        // name, while keeping the other instances, SSR, GI and shadows intact.
        let capture_owner = mounted.filter(|_| score == 0.).map(|(owner, pos)| {
            center = pos;
            owner
        });
        assets.end_batch();
        let leaving_valley = valley.is_none() && assets.valley_active;
        let mut page_changed = false;
        if let Some((shape, model)) = valley {
            assets.valley_active = true;
            if let Some(regions) = assets
                .meshes
                .get_mut(shape)
                .and_then(|m| m.first_mut())
                .and_then(|m| m.regions.as_mut())
            {
                page_changed = regions.advance(
                    device,
                    model.inverse().transform_point3(scene.camera.eye),
                    dt,
                );
            }
        }
        let river = river_object.and_then(|(shape, model)| {
            Some((assets.meshes.get(shape)?.first()?.river.as_deref()?, model))
        });
        if let Some((surface, model)) = river {
            lake = surface.pool(model)?;
            scene.camera.eye.y = scene
                .camera
                .eye
                .y
                .max(surface.eye_floor(model, scene.camera.eye));
        } else if let Some(lake) = lake {
            // Above-water orbit only. Apply even in dry comparison captures.
            scene.camera.eye.y = scene.camera.eye.y.max(lake.center.y + 0.18);
        } else {
            self.lake_capture = None;
        }
        if let Some(domain) = seabed.as_deref() {
            let min_height = match domain {
                sea::Domain::Cove(_) => 0.55,
                sea::Domain::Open { .. } => 1.8,
            };
            scene.camera.eye.y = scene.camera.eye.y.max(sea_position.y + min_height);
        }
        let active_bed = seabed.as_ref().filter(|_| self.water);
        let coast_changed = match (active_bed, self.sea.as_ref()) {
            (Some(bed), Some(s)) => !std::sync::Arc::ptr_eq(&s.bed, bed),
            (None, None) => false,
            _ => true,
        };
        if coast_changed {
            self.sea = active_bed.map(|bed| sea::Sea::new(device, bed, self.wind));
        }
        // The dry A/B run keeps marine air and distant visibility unchanged.
        let dry_domain = if matches!(seabed.as_deref(), Some(sea::Domain::Open { .. })) {
            -2. * Vec4::Z
        } else {
            Vec4::ZERO
        };
        let sea_params = self
            .sea
            .as_mut()
            .map_or(dry_domain, |s| s.advance(queue, dt, self.wind));
        let camera = scene.camera;
        #[cfg(target_os = "macos")]
        crate::load::flush_assets(device, queue)?;
        if reset {
            if let Some(p) = &mut self.profiler {
                p.reset();
            }
            self.frame = 0;
        }

        let (width, height) = (self.width as f32, self.height as f32);
        let sample = self.frame % 16 + 1;
        let clip = jittered_clip(camera, width, height, sample);
        let sea_visible = self.sea.as_ref().is_some_and(|sea| {
            sea.visible(
                clip * Mat4::from_translation(sea_position),
                camera.eye.y - sea_position.y,
            )
        });
        let river_visible =
            self.water && river.is_some_and(|(surface, model)| surface.visible(clip * model));
        let mirrored = lake
            .filter(|s| self.water && (river.is_none() || river_visible) && s.visible(clip))
            .map(|s| s.mirror());
        let mirror_view = if let Some(surface) = lake
            && mirrored.is_some()
            && self.lake_culling
        {
            let basin = lake_object.and_then(|(shape, model)| {
                let mesh = assets.meshes.get(shape)?.first()?;
                Some((mesh.basin.as_deref()?, model))
            });
            lake_view::View::new(
                surface,
                basin,
                camera,
                clip,
                [self.width, self.height],
                self.wind || river.is_some(),
            )
        } else {
            lake_view::View::full(self.width, self.height)
        };
        let [sx, sy, sw, sh] = mirror_view.rect;
        self.lake_work = [0; 6];
        #[cfg(test)]
        {
            self.mirror_rect = if mirrored.is_some() {
                mirror_view.rect
            } else {
                [0; 4]
            };
        }
        if (mirrored.is_some() || river_visible) && self.lake_capture.is_none() {
            self.lake_capture = Some(lake::Capture::new(device, &self.pipes, &self.hdr));
        }
        // Both projections use this frame's sample. Their difference records
        // real motion only, leaving the temporal resolve on a fixed pixel grid.
        let mut previous = if self.frame == 0 { camera } else { self.prev };
        if self.frame != 0 && self.prev_origin != scene.origin {
            // Models, water and the sky all project into this same space.
            let shift = (self.prev_origin - scene.origin).as_vec3();
            previous.eye += shift;
            previous.focus += shift;
        }
        let previous_clip = jittered_clip(previous, width, height, sample);
        let sunlight = scene.sun.extend(scene.power);
        // A new paint factor affects GI and reflections but cannot change
        // the caster's alpha coverage, position or silhouette.
        // Even with fixed lamps, moving the camera can change the closest 64.
        // Invalidate probes and reflection captures when that subset changes.
        let mut dented = false;
        if let Some(physics) = &mut scene.physics {
            scene.repainted |= physics.lamps_changed();
            let (any, changed) = physics.prepare_dents(&scene.world);
            dented = any;
            scene.dirty |= changed;
        }
        let lights = active_lights(scene, camera.focus);
        // Expanding the sampled array invalidates the four original layers once.
        let expand = self.local_shadow.is_none() && lights.iter().any(|l| l.shadow);
        if expand {
            self.add_local_layer(device);
        }
        let casters_changed = self.frame == 0 || scene.dirty || expand;
        let geometry_changed = casters_changed || scene.repainted;
        let lights_changed = scene.lights_dirty
            || self
                .last_lights
                .iter()
                .copied()
                .ne(lights.iter().map(|l| l.id));
        let mut gpu_lights =
            (!lights.is_empty() || lights_changed).then(|| pack_lights(scene, &lights));
        let local_plan = match (&mut self.local_shadow, &mut gpu_lights) {
            (Some(atlas), Some(gpu)) => atlas.assign(&lights, gpu),
            _ => local_shadow::Plan::default(),
        };
        self.last_lights.clear();
        self.last_lights.extend(lights.iter().map(|l| l.id));
        let lighting_changed = geometry_changed || sunlight != self.last_sun || lights_changed;
        // Refresh a slowly moving sun once per complete probe cycle. Keep
        // the actual sun shadows current every frame. Catch the last small
        // change immediately when motion stops, even between cycles.
        let cloud_light = self.clouds.relight(self.frame == 0);
        let relight = cloud_light
            || lights_changed
            || self.captured_sun != sunlight
                && (sunlight == self.last_sun
                    || self.probes.start_of_cycle()
                    || self.captured_sun.distance(sunlight) > 0.018);
        let second_bounce = self.probe_gi && !lighting_changed && self.probes.second_bounce();
        let grid = crate::probes::origin(camera.focus, self.probe_gi);
        // A camera-only crossing must not trace cells from the old volume.
        let rebased = scene.origin != self.prev_origin;
        let grid_changed = rebased || self.probes.needs_grid(grid);
        let capture_gi =
            self.probe_gi && (geometry_changed || relight || second_bounce || grid_changed);
        // Reuse the previous field during small sun movements. Geometry
        // changes and lighting cuts must rebuild from the current surfaces.
        // The previous irradiance atlas has no translation. Never index it
        // with the new grid, even when only the camera moved.
        let reuse = !geometry_changed
            && !grid_changed
            && !lights_changed
            && sunlight.distance(self.captured_sun) < 0.1;
        if self.frame == 0 {
            self.reflection_cache = Default::default();
            self.gi_cache = Default::default();
            self.probes.reset_samples();
        }
        // A page arriving at a stationary eye can replace the UVs and
        // normals without changing the positions or shadow maps.
        let refresh_surfaces =
            geometry_changed || page_changed || self.reflection_cache.moved(center, scene.origin);
        let update_requested = self.local_reflections
            && self.reflections.schedule.needs_update(
                refresh_surfaces || cloud_light || lights_changed,
                sunlight,
                sunlight != self.last_sun || lights_changed,
                second_bounce,
            );
        let cube_views = reflections::views(center);
        let scene_fog = scene.documents.fog_enabled();
        let mut frame = Frame {
            clip,
            previous_clip,
            inverse: clip.inverse(),
            shadow_shift: receiver_shift(clip, previous_clip, width, height, sample),
            shadows: {
                let [near, mid, far] =
                    focused_cascades(scene.sun, camera.focus, phase, mounted.map(|(_, p)| p));
                // Without a built-in floor, use the same AO layer to estimate
                // how much of the sky is blocked by a canopy or a roof.
                let top = camera.focus + Vec3::Y * 50.;
                let overhead = Mat4::orthographic_rh(-24., 24., -24., 24., 0., 100.)
                    * Mat4::look_to_rh(top, -Vec3::Y, Vec3::Z);
                [near, mid, far, overhead]
            },
            eye: camera.eye.extend(0.),
            sunlight,
            ground: Vec4::new(0.16, 0.14, 0.12, -10000.),
            grid,
            reflection: Vec4::ZERO,
            sea: sea_params,
            phase: surface_phase.extend(phase.y as f32),
            ocean_phase,
            river: river.map_or(Vec4::ZERO, |(s, m)| {
                s.profile(m, mirrored.is_some() && sw > 0)
            }),
            river_extent: river.map_or(Vec4::ZERO, |(s, _)| s.extent),
            river_banks: river.map_or([Vec4::ZERO; 8], |(s, _)| s.banks),
            lake: if self.sea.is_some() {
                sea_position.extend(sea_params.x)
            } else if let Some((_, model)) = river {
                // The river current continues when foliage wind is disabled.
                model.w_axis.truncate().extend(if self.water {
                    self.clouds.seconds as f32
                } else {
                    -2.
                })
            } else {
                lake.map_or(Vec4::ZERO, |s| {
                    s.center.extend(if !self.water {
                        -2.
                    } else if !self.wind {
                        -1.
                    } else {
                        self.clouds.seconds as f32
                    })
                })
            },
            lake_axes: if let Some((_, m)) = river {
                Vec4::new(m.x_axis.x, m.x_axis.z, m.z_axis.x, m.z_axis.z)
            } else {
                lake.map_or(Vec4::ZERO, |s| s.axes)
            },
            weather: Vec4::new(
                camera.focus.x,
                camera.focus.z,
                if scene_fog {
                    f32::from(self.fog.active)
                } else {
                    -1.
                },
                f32::from(self.clouds.active),
            ),
            viewport: Vec4::new(1. / width, 1. / height, width, height),
            panorama: Vec4::new(
                self.sun_uv[0] - scene.sun.x.atan2(scene.sun.z) / std::f32::consts::TAU,
                self.sun_uv[1] - (0.5 - scene.sun.y.asin() / std::f32::consts::PI),
                (self.frame % 32) as f32,
                f32::from(reuse),
            ),
        };
        let weather = self.clouds.seconds;
        let focal = crate::lod::pixel_scale(width, height, camera.fov);
        let mut culling = if self.occlusion {
            occlusion::Culling::gather(scene, assets, clip, width, height, dented)
        } else {
            None
        };
        let mut trees = std::collections::BTreeMap::new();
        let mut objects = Vec::with_capacity(scene.world.len() as usize);
        self.plant_work = [0; 4];
        self.terrain_work = [0; 3];
        let mut woods = woods::Woods::new(width, height);
        let use_trunks = self.plant_culling && self.occlusion;
        let mut canopy = 0.;
        // A free camera may also focus inside a vehicle. Apply the existing
        // small-object exclusion to its attached meshes together, even when
        // artists export the doors and glass as separate files. Loose debris
        // and other copies of the mesh continue to reflect in the bodywork.
        let capture_rig = scene
            .physics
            .as_ref()
            .filter(|_| update_requested && refresh_surfaces && score == 0.)
            .and_then(|physics| {
                physics.reflection_rig(|root| {
                    if let Some(owner) = capture_owner {
                        return root == owner;
                    }
                    let Ok(body) = scene.world.get::<&Object>(root) else {
                        return false;
                    };
                    #[cfg(feature = "editor")]
                    if scene.editor_hidden.contains(&body.id) {
                        return false;
                    }
                    matches!(body.shape, Shape::Model(_))
                        && assets
                            .meshes
                            .get(&body.shape)
                            .is_some_and(|parts| encloses_capture(body.transform, parts, center))
                })
            });
        let mut instances = Vec::new();
        for (entity, (o, assembly)) in scene
            .world
            .query_mut::<(&mut Object, Option<&crate::scene::Assembly>)>()
        {
            // Yalıtımı ortak liste kurulurken uygula. Gölge, GI ve yansıma
            // geçişleri de kamera ile aynı geometriden başlamalı.
            #[cfg(feature = "editor")]
            if scene.editor_hidden.contains(&o.id) {
                continue;
            }
            if o.shape == Shape::Ground {
                frame.ground = o.color.extend(o.transform.w_axis.y);
                frame.shadows[3] = floor_view(camera.focus, frame.ground.w);
            }
            let posed = self.poses.meshes(entity);
            if let Some(meshes) = posed.or_else(|| assets.meshes.get(&o.shape)) {
                // Keep a moving instance separate even when it shares geometry
                // with a static wall. Check before advancing motion history.
                let live_gi = capture_gi
                    && (posed.is_some()
                        || o.previous != o.transform
                        || scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity)));
                let skip_capture = update_requested
                    && refresh_surfaces
                    && (assembly.is_some_and(|a| {
                        capture_rig
                            .as_ref()
                            .is_some_and(|(owner, loose)| a.0 == *owner && !loose.contains(&entity))
                    }) || (matches!(o.shape, Shape::Model(_) | Shape::Lantern)
                        && encloses_capture(o.transform, meshes, center)));
                let mut item = InstanceData {
                    model: o.transform,
                    previous: o.previous,
                    tint: o.color.extend(0.),
                    params: Vec4::new(
                        o.metallic,
                        o.roughness,
                        if o.shape == Shape::Ground { 1. } else { 0. },
                        f32::from(self.transmission),
                    ),
                    wind: Vec4::ZERO,
                    previous_wind: Vec4::ZERO,
                };
                let mut proxy = None;
                let plant = meshes.first().and_then(|m| m.plant);
                // Keep the whole plant on one step. Evaluate its closest
                // wind-padded extent even when the weather is paused.
                if self.vegetation_lod
                    && let Some(plant) = plant
                {
                    let depth = (clip * o.transform).row(3);
                    let density = meshes
                        .iter()
                        .map(|m| {
                            crate::lod::camera_density(
                                depth,
                                m.min - m.wind_padding,
                                m.max + m.wind_padding,
                                focal,
                            )
                        })
                        .fold(0., f32::max);
                    let density = density * crate::lod::scale(o.transform);
                    if self.tree_impostors
                        && let Some(tree) = meshes[0].impostor.as_deref()
                    {
                        let fade = tree.fraction(density * plant.1, camera.eye, o.transform, o.id);
                        if fade > 0. {
                            proxy = Some((tree, fade));
                        }
                    }
                    o.lod = crate::lod::select(plant, density, o.id, if reset { 0 } else { o.lod });
                } else if self.static_lod
                    && assembly.is_none()
                    && o.previous == o.transform
                    && let Some(extent) = meshes.first().and_then(|m| m.rigid_extent)
                {
                    let depth = (clip * o.transform).row(3);
                    let density = meshes
                        .iter()
                        .map(|m| crate::lod::camera_density(depth, m.min, m.max, focal))
                        .fold(0., f32::max);
                    o.lod = crate::lod::rigid::select(
                        extent,
                        density * crate::lod::scale(o.transform),
                        if reset { 0 } else { o.lod },
                    );
                } else {
                    o.lod = 0;
                }
                if self.wind
                    && let Some((plant, height)) = plant
                {
                    // Sign distinguishes flexible stems from woody trunks.
                    item.tint.w = if plant == crate::wind::Plant::Tree {
                        height
                    } else {
                        -height
                    };
                    let root = o.position - scene.origin + phase;
                    item.wind = plant.bend_at(o.transform, weather, root);
                    item.previous_wind = if self.frame == 0 {
                        item.wind
                    } else {
                        let previous_root = if o.previous.w_axis == o.transform.w_axis {
                            root
                        } else {
                            o.previous.w_axis.truncate().as_dvec3() + phase
                        };
                        plant.bend_at(o.previous, self.previous_weather, previous_root)
                    };
                } else if dented
                    && let Some(owner) = assembly
                    && let Some((marks, first, motion)) = scene
                        .physics
                        .as_ref()
                        .and_then(|p| p.dents(owner.1, entity))
                {
                    item.set_marks(marks, first, &mut instances);
                    // Rigid motion uses only XYZ of old_world. Keep the current
                    // and last lip flex, or the prior local contact vector for wheels.
                    item.previous.y_axis.w = motion[0];
                    item.previous.z_axis.w = motion[1];
                }
                let dent_pad = item.dent_padding();
                // Check each part against the frustum once. Upon the first
                // potential hit, test the entire object for occlusion. LOD,
                // motion history, canopy and non-camera passes stay live.
                let local_clip = clip * o.transform;
                let mut camera_visible = None;
                // The procedural stone finish can lower floor roughness by 0.07.
                let cutoff = if o.shape == Shape::Ground { 0.69 } else { 0.62 };
                for (part, mesh) in meshes.iter().enumerate() {
                    if scene_fog
                        && self.fog.active
                        && canopy < 1.
                        && mesh.thin_foliage
                        && !mesh.transmissive
                    {
                        canopy += crown_cover(o.transform, mesh.min, mesh.max, camera.eye);
                    }
                    glossy |= mesh.glossy_coat
                        || (mesh.min_roughness * o.roughness < cutoff
                            && (!mesh.thin_foliage || mesh.diffuse_layer));
                    let pad = if item.tint.w != 0. || proxy.is_some() {
                        mesh.wind_padding
                    } else {
                        dent_pad
                    };
                    let seen = visible(local_clip, mesh.min - pad, mesh.max + pad)
                        && *camera_visible.get_or_insert_with(|| {
                            item.wind.w < 0.
                                || !culling.as_mut().is_some_and(|c| {
                                    c.hidden(o.transform, meshes, proxy.map(|(tree, _)| tree))
                                })
                        });
                    if use_trunks && seen && proxy.is_none() && mesh.trunk.is_some() {
                        woods.add(mesh, local_clip, o.lod);
                    }
                    let mut instance = item;
                    if item.wind.w < -1. {
                        instance.previous.x_axis.w = mesh.vehicle_surface as u8 as f32;
                    }
                    // Per-instance emission shares the existing object buffer.
                    // Ground uses positive z, complementary tree coverage [-1,0].
                    if o.lamp_owner != 0
                        && let Some(name) = mesh.emissive_name.as_deref()
                        && let Some(factor) = scene
                            .physics
                            .as_ref()
                            .and_then(|p| p.lamp_factor(o.lamp_owner, name))
                    {
                        instance.params.z = -2. - factor;
                    }
                    // Only the exact placement used in the bake can consume
                    // a chart. A moved copy immediately falls back to DDGI.
                    if mesh
                        .chart
                        .as_ref()
                        .is_some_and(|c| c.applies(item.model, scene.origin))
                    {
                        instance.params.w = 2.;
                    }
                    if let Some(surface) = &mesh.pick {
                        // Pickable glTF stores its linear base factor here so even
                        // a zero channel can be replaced without copying a texture.
                        instance.tint *= surface.base.extend(1.);
                    }
                    objects.push((
                        mesh,
                        instance,
                        (
                            seen && proxy.is_none() && scene.hidden_avatar != Some(entity),
                            skip_capture,
                            live_gi
                                || mesh.live_material
                                || mesh.regions.is_some()
                                || mesh.vertex.pose.is_some(),
                        ),
                        (&o.shape, part, o.id, o.lod),
                    ));
                }
                if camera_visible == Some(true)
                    && let Some((tree, fade)) = proxy
                {
                    // Only this camera copy gets complementary coverage.
                    item.params.z = -fade;
                    item.params.w = (o.id.wrapping_mul(0x85ebca6b) as f32) / u32::MAX as f32;
                    trees
                        .entry(&o.shape)
                        .or_insert_with(|| impostor::Group {
                            tree,
                            meshes,
                            items: Vec::new(),
                        })
                        .items
                        .push((o.id, item));
                }
                o.previous = o.transform;
            }
        }
        woods.finish();
        self.occlusion_counts = culling.map_or([0; 2], |c| c.counts);
        frame.eye.w = canopy.min(1.);
        let enabled = self.local_reflections && glossy;
        frame.reflection = center.extend(f32::from(enabled));
        let capture_reflections = enabled && update_requested;
        if !enabled && geometry_changed {
            self.reflection_cache = Default::default();
        }
        self.reflection_work = [0; 12];
        // Simple air starts at the middle cascade, including in cubemap
        // captures. The volumetric view and probe lighting both try near first.
        let needs_center = !self.fog.active || capture_reflections || mirrored.is_some();
        let mut updates = shadow_updates(
            casters_changed,
            self.last_sun,
            sunlight,
            needs_center,
            self.middle_incomplete,
        );
        // Only refresh sun maps containing moving casters. Keep indirect
        // lighting, overhead AO and local reflection geometry at rest.
        let advancing = self.wind && weather != self.previous_weather;
        let mut limit_to_view = [false; 3];
        for (i, &moving) in self.windy_cascades.iter().enumerate() {
            // Never carry a partial map over to another camera, light
            // consumer or paused tick. Restore it once if the wind stops.
            if sunlight.w != 0. && (self.view_limited[i] || (advancing && moving)) {
                updates[i] = if i == 0 || (i == 1 && needs_center) {
                    ShadowUpdate::Full
                } else {
                    ShadowUpdate::Outer
                };
                // Reflection faces look in every direction. Simple fog can
                // clamp samples to the map edge. Probes use near and middle,
                // and the analytic floor reflection reads near off screen.
                limit_to_view[i] = advancing
                    && moving
                    && !geometry_changed
                    && !capture_reflections
                    && (mirrored.is_none() || self.plant_culling)
                    && self.fog.active
                    && (i == 2 || !capture_gi)
                    && (i != 0 || frame.ground.w <= -9000.);
            }
        }
        let receivers = limit_to_view.contains(&true).then(|| {
            receivers::Receivers::new(frame.inverse, camera.eye, scene.sun, self.plant_culling)
        });
        // A lake is a second receiver volume. The crop includes every
        // reflected tap, and the air integral stays on the same view ray.
        let reflected_receivers =
            mirrored
                .filter(|_| sw > 0 && receivers.is_some())
                .map(|mirror| {
                    receivers::Receivers::new(
                        mirror * frame.inverse * mirror_view.crop.inverse(),
                        mirror.transform_point3(camera.eye),
                        scene.sun,
                        true,
                    )
                });
        self.view_limited = [false; 3];
        self.previous_weather = weather;
        if updates[1] != ShadowUpdate::Reuse {
            self.middle_incomplete = false;
        }
        // Strict depth comparison keeps the first fragment on an exact tie.
        // Order opaque batches by asset, part and persistent game ID. Neither
        // allocator addresses nor a moving camera should decide such ties.
        let forward = |m: &Geometry| m.transmissive || m.blend;
        objects.sort_unstable_by(|(a, x, _, left), (b, y, _, right)| {
            if a.blend && b.blend {
                let center = |m: &Geometry, i: &InstanceData| {
                    i.model
                        .transform_point3((m.min + m.max) * 0.5)
                        .distance_squared(camera.eye)
                };
                center(b, y)
                    .total_cmp(&center(a, x))
                    .then_with(|| left.cmp(right))
            } else {
                (forward(a), a.blend)
                    .cmp(&(forward(b), b.blend))
                    .then(a.masked.cmp(&b.masked))
                    .then_with(|| left.cmp(right))
            }
        });
        let mut skipped_tree_triangles = [0_u64; 2];
        let mut sun_trees = Vec::new();
        let mut reduced: [Vec<(InstanceData, Range<u32>)>; crate::lod::STEPS] =
            std::array::from_fn(|_| Vec::new());
        const LAKE: usize = VIEW_COUNT + 1;
        const FIRST_FACE: usize = LAKE + 1;
        let mut lists: [Vec<Batch>; FIRST_FACE + FACES] = std::array::from_fn(|_| Vec::new());
        let mut gi_live = Vec::new();
        for (i, list) in lists.iter_mut().enumerate() {
            let vp = match i {
                0 => clip,
                VIEW_COUNT if !capture_gi => continue,
                VIEW_COUNT => crate::probes::bounds(frame.grid),
                LAKE => match mirrored {
                    Some(m) if sw > 0 => mirror_view.crop * (clip * m),
                    _ => continue,
                },
                FIRST_FACE.. if !capture_reflections || !refresh_surfaces => break,
                FIRST_FACE.. => cube_views[i - FIRST_FACE],
                _ if updates[i - 1] == ShadowUpdate::Reuse => continue,
                _ => frame.shadows[i - 1],
            };
            // A deferred center keeps all previously drawn outer casters.
            if (1..=3).contains(&i) && updates[i - 1] != ShadowUpdate::FillCenter {
                self.windy_cascades[i - 1] = false;
            }
            // Stable bucketing only within one material part. Keep the
            // original order across tint/finish changes and blended draws.
            let grouped = self.vegetation_lod && matches!(i, 0 | 2 | 3 | LAKE);
            // A camera-hidden object can be in plain sight in a reflection.
            // Only use blockers guaranteed to be submitted to this face in
            // their original, complete index order. Never cull a blocker.
            let mut covers = if i >= FIRST_FACE && self.occlusion {
                let candidates =
                    objects
                        .iter()
                        .filter_map(|&(mesh, item, (_, skip, _), (_, _, id, _))| {
                            (!skip
                                && mesh.occluder.is_some()
                                && item.wind.w >= 0.
                                && item.model == item.previous
                                && !scene.paint.contains_key(&id))
                            .then_some((item.model, mesh))
                        });
                occlusion::Culling::reflection(center, vp, reflections::SIZE, candidates)
            } else {
                None
            };
            for group in objects.chunk_by(|a, b| {
                std::ptr::eq(a.0, b.0)
                    && (i != VIEW_COUNT || a.2.2 == b.2.2)
                    && (!grouped
                        || a.0.plant.is_none()
                        || a.0.lod.is_none()
                        || (i != 0 && i != LAKE)
                        || (a.1.tint == b.1.tint
                            && a.1.params.x == b.1.params.x
                            && a.1.params.y == b.1.params.y))
            }) {
                let mesh = group[0].0;
                let list = if i == VIEW_COUNT && group[0].2.2 {
                    &mut gi_live
                } else {
                    &mut *list
                };
                // The layer cache, GI and probe faces always receive the
                // original mesh. Only trim the eye, sun and mirror views.
                let tiles = mesh
                    .terrain
                    .as_deref()
                    .filter(|_| i <= 3 || (i == LAKE && self.lake_culling));
                if i == 0 && tiles.is_some() {
                    self.terrain_work[1] += u64::from(mesh.count / 3) * group.len() as u64;
                }
                // Each instance can expose a different range. Merge adjacent
                // equal ranges without reordering depth ties.
                let mut start = instances.len() as u32;
                let mut indices = 0..mesh.count;
                let mut flush = |items: &[InstanceData], indices| {
                    let end = items.len() as u32;
                    if start == end {
                        return;
                    }
                    if let Some(tiles) = tiles {
                        let water = (i == LAKE).then_some(frame.lake.y);
                        // All runs of one terrain reference the very same
                        // transform. Keep the original index and instance order.
                        for id in start..end {
                            let model = items[id as usize].model;
                            for indices in tiles.ranges(vp * model, model, water) {
                                if i == 0 {
                                    self.terrain_work[0] += (indices.len() / 3) as u64;
                                    self.terrain_work[2] += mesh
                                        .regions
                                        .as_ref()
                                        .map_or(1, |s| s.draws(indices.clone()));
                                }
                                list.push(Batch {
                                    mesh,
                                    indices,
                                    instances: id..id + 1,
                                });
                            }
                        }
                    } else {
                        list.push(Batch {
                            mesh,
                            indices,
                            instances: start..end,
                        });
                    }
                    start = end;
                };
                for &(_, mut item, (draw_camera, skip_capture, _), (_, part, id, level)) in group {
                    if i == 0 && !draw_camera {
                        continue;
                    }
                    let dent_pad = item.dent_padding();
                    if i == 4
                        && frame.ground.w > -9000.
                        && (item.params.z > 0.
                            || !reaches_above(
                                item.model,
                                mesh.min - dent_pad,
                                mesh.max + dent_pad,
                                frame.ground.w,
                            ))
                    {
                        continue;
                    }
                    if i >= FIRST_FACE && skip_capture {
                        continue;
                    }
                    if i >= 4 && i != LAKE {
                        item.tint.w = 0.;
                    }
                    let pad = if item.tint.w != 0. {
                        mesh.wind_padding
                    } else {
                        dent_pad
                    };
                    let (min, max) = (mesh.min - pad, mesh.max + pad);
                    if i == LAKE && !reaches_above(item.model, min, max, frame.lake.y) {
                        continue;
                    }
                    let clip_from_local = vp * item.model;
                    if i > 0 && (forward(mesh) || !visible(clip_from_local, min, max)) {
                        continue;
                    }
                    if i >= FIRST_FACE {
                        self.reflection_work[8] += u64::from(mesh.count / 3);
                        if mesh.count >= 1024 * 3
                            && mesh.occluder.is_none()
                            && mesh.vertex.pose.is_none()
                            && mesh.regions.is_none()
                            && covers
                                .as_mut()
                                .is_some_and(|c| c.hidden_bounds(item.model, min, max))
                        {
                            continue;
                        }
                    }
                    if ((i == LAKE && self.lake_culling) || (i >= FIRST_FACE && self.plant_culling))
                        && let Some(bounds) = mesh.tree_bounds.as_deref()
                    {
                        let [x, y, _, w] = clip_from_local
                            .transpose()
                            .to_cols_array_2d()
                            .map(Vec4::from_array);
                        if [w + x, w - x, w + y, w - y]
                            .iter()
                            .any(|&plane| bounds.span(plane).1 < -0.001)
                        {
                            continue;
                        }
                    }
                    // Test the union on each light axis, never discard individual
                    // bands. A long branch can cross from one band into another.
                    let tree = if (1..=3).contains(&i) && item.tint.w > 0. {
                        mesh.tree_bounds.as_deref()
                    } else {
                        None
                    };
                    if let Some(bounds) = tree
                        && (0..2).any(|axis| {
                            let (lo, hi) = bounds.span(clip_from_local.row(axis));
                            lo > 1. || hi < -1.
                        })
                    {
                        continue;
                    }
                    if i == 2 || i == 3 {
                        let update = updates[i - 1];
                        if update != ShadowUpdate::Full {
                            let inner = frame.shadows[i - 2] * item.model;
                            let inside = inside_shadow_core(inner, min, max)
                                || tree.is_some_and(|bounds| {
                                    (0..2).all(|axis| {
                                        let (lo, hi) = bounds.span(inner.row(axis));
                                        lo > -SHADOW_CORE && hi < SHADOW_CORE
                                    })
                                });
                            if update == ShadowUpdate::Outer && inside {
                                self.middle_incomplete |= i == 2;
                                continue;
                            }
                            if update == ShadowUpdate::FillCenter && !inside {
                                continue;
                            }
                        }
                    }
                    if (1..=3).contains(&i) {
                        // Count moving casters before rejecting them. They may
                        // cast into the view on a later frame.
                        self.windy_cascades[i - 1] |= item.tint.w != 0.;
                        // Evaluate the current pose only after all cache
                        // decisions. A moving plant can re-enter next frame.
                        let (min, max) = if self.plant_culling && item.tint.w != 0. {
                            let pad = crate::wind::pose_padding(mesh.min, mesh.max, item.wind);
                            let (lo, hi) = (mesh.min - pad, mesh.max + pad);
                            if !visible(clip_from_local, lo, hi) {
                                continue;
                            }
                            (lo, hi)
                        } else {
                            (min, max)
                        };
                        if limit_to_view[i - 1]
                            && let Some(area) = &receivers
                            && !area.overlaps(i - 1, item.model, min, max, tree)
                        {
                            // Mirror fog can clamp out-of-bounds samples to
                            // the last cascade edge. Retain that entire rim.
                            let reflected = reflected_receivers.as_ref().is_some_and(|mirror| {
                                (i == 3 && !inside_shadow_core(clip_from_local, min, max))
                                    || mirror.overlaps(i - 1, item.model, min, max, tree)
                            });
                            if !reflected {
                                self.view_limited[i - 1] = true;
                                continue;
                            }
                        }
                    }
                    // Never feed eye-dependent choices into cached lighting.
                    // The outer maps have a fixed texel footprint in world space.
                    let level = match (i, mesh.plant) {
                        // Static mirror spans refer to the original indices.
                        // Keep the full silhouette in mirrors and shadow caches.
                        (0, _) | (LAKE, Some(_)) => level,
                        (2 | 3, Some(plant)) if self.vegetation_lod && mesh.lod.is_some() => {
                            let density = crate::lod::scale(item.model) * MAP_SIZE as f32
                                / (2. * SUN_RADII[i - 1]);
                            crate::lod::shadow(plant, density)
                        }
                        _ => 0,
                    };
                    // Original node spans only address the source index stream.
                    // Keep full detail only for the affected material on this
                    // instance. A depth-only draw never needs to split for paint.
                    let paint = if (i == 0 || i >= VIEW_COUNT) && !scene.paint.is_empty() {
                        mesh.pick
                            .as_ref()
                            .zip(scene.paint.get(&id))
                            .filter(|(s, colors)| {
                                s.parts.iter().any(|p| colors.contains_key(&p.node))
                            })
                    } else {
                        None
                    };
                    let lod_range = mesh
                        .lod
                        .as_ref()
                        .filter(|_| paint.is_none())
                        .and_then(|ranges| level.checked_sub(1).map(|k| ranges[k].clone()))
                        .filter(|r| r.start != 0);
                    let mut range = lod_range.clone().unwrap_or(0..mesh.count);
                    if i >= FIRST_FACE
                        && self.occlusion
                        && mesh.occluder.is_none()
                        && item.wind.w >= 0.
                        && let Some(ranges) = &mesh.lake_ranges
                    {
                        let Some(visible) =
                            ranges.cube(clip_from_local, item.model, covers.as_mut())
                        else {
                            continue;
                        };
                        range = visible;
                    } else if i == LAKE
                        && self.lake_culling
                        && item.wind.w >= 0.
                        && let Some(ranges) = &mesh.lake_ranges
                    {
                        let Some(visible) =
                            ranges.visible(clip_from_local, item.model, frame.lake.y)
                        else {
                            continue;
                        };
                        range = visible;
                    } else if (i == 0 || i == LAKE)
                        && lod_range.is_none()
                        && let Some(ranges) = &mesh.tree_ranges
                    {
                        range.end = ranges.visible_end(clip_from_local);
                    }
                    if self.plant_culling {
                        if i == 0 && mesh.plant.is_some() && !forward(mesh) && !range.is_empty() {
                            range = woods.camera_range(
                                mesh,
                                clip_from_local,
                                level,
                                range,
                                item.wind,
                                &mut self.plant_work,
                            );
                        } else if ((1..=3).contains(&i) || i >= FIRST_FACE)
                            && let Some(ranges) = &mesh.tree_ranges
                        {
                            let inner = (i == 3 && updates[2] == ShadowUpdate::Outer)
                                .then(|| frame.shadows[1] * item.model);
                            // Keep instancing when the saved work would only
                            // amount to a small fraction of one tree.
                            let shortened = ranges.visible_range(level, clip_from_local, inner);
                            if shortened.is_empty()
                                || shortened.len() + tree_ranges::MIN_CUT_INDICES < range.len()
                            {
                                range = shortened;
                            }
                        }
                    }
                    if range.is_empty() {
                        if i <= 3 && mesh.plant.is_some() {
                            skipped_tree_triangles[usize::from(i > 0)] += u64::from(mesh.count / 3);
                        }
                        continue;
                    }
                    if let Some((surface, colors)) = paint {
                        let base = item.tint;
                        let spans = surface.parts.iter().filter_map(|part| {
                            let span = part.indices.start.max(range.start)
                                ..part.indices.end.min(range.end);
                            (!span.is_empty()).then(|| {
                                let tint = colors.get(&part.node).map_or(base, |c| c.extend(0.));
                                (span, tint)
                            })
                        });
                        color_runs(spans, |span, tint| {
                            if span != indices {
                                flush(&instances, indices.clone());
                                indices = span;
                            }
                            instances.push(InstanceData { tint, ..item });
                        });
                    } else if self.plant_culling
                        && (1..=3).contains(&i)
                        && mesh.tree_ranges.is_some()
                        && range != lod_range.clone().unwrap_or(0..mesh.count)
                    {
                        // Only the shortened spans need the extra sort.
                        sun_trees.push((range, item));
                    } else if lod_range.is_some() && mesh.plant.is_some() {
                        reduced[level - 1].push((item, range));
                    } else {
                        if range != indices {
                            flush(&instances, indices);
                            indices = range;
                        }
                        instances.push(item);
                    }
                    if i == LAKE
                        && part == 0
                        && matches!(mesh.plant, Some((crate::wind::Plant::Tree, _)))
                    {
                        self.lake_work[2] += 1;
                    }
                }
                flush(&instances, indices);
                if !sun_trees.is_empty() {
                    // Depth-only rendering has no color ties to preserve.
                    // Coalesce identical ranges across full detail and LOD.
                    sun_trees.sort_unstable_by_key(|(r, _)| (r.start, r.end));
                    for run in sun_trees.chunk_by(|a, b| a.0 == b.0) {
                        let start = instances.len() as u32;
                        instances.extend(run.iter().map(|(_, item)| *item));
                        list.push(Batch {
                            mesh,
                            indices: run[0].0.clone(),
                            instances: start..instances.len() as u32,
                        });
                    }
                    sun_trees.clear();
                }
                if grouped && mesh.plant.is_some() && mesh.lod.is_some() {
                    for bucket in &mut reduced {
                        for run in bucket.chunk_by(|a, b| a.1 == b.1) {
                            let start = instances.len() as u32;
                            instances.extend(run.iter().map(|(item, _)| *item));
                            list.push(Batch {
                                mesh,
                                indices: run[0].1.clone(),
                                instances: start..instances.len() as u32,
                            });
                        }
                        bucket.clear();
                    }
                }
            }
        }
        if self.tree_batching && self.plant_culling {
            tree_batches::compact(&mut lists[0], &mut instances);
            tree_batches::compact(&mut lists[LAKE], &mut instances);
        }
        alpha::order(&mut lists[0], &instances, camera.eye);
        if mirrored.is_some() {
            self.lake_work[3] = u64::from(sw) * u64::from(sh);
            for b in &lists[LAKE] {
                let n = b.instances.len() as u64;
                let count = (b.indices.len() / 3) as u64 * n;
                self.lake_work[0] += count;
                if b.mesh.plant.is_some() {
                    self.lake_work[1] += count;
                }
                let draws = b
                    .mesh
                    .regions
                    .as_deref()
                    .map_or(1, |r| r.draws(b.indices.clone()));
                self.lake_work[4] += draws;
                self.lake_work[5] += n * draws;
            }
        }
        // Count after batching. Mirror culling can trim the original
        // range even in reference mode, so compare like-for-like spans.
        self.static_lod_work.fill(0);
        self.pick_work = [0; 2];
        for (view, base) in [(0, 0), (1, 5), (2, 5), (3, 5), (LAKE, 10)] {
            for b in &lists[view] {
                if view == 0 && b.mesh.pick.as_ref().is_some_and(|s| !s.parts.is_empty()) {
                    self.pick_work[0] += 1;
                    self.pick_work[1] += (b.indices.len() / 3) as u64 * b.instances.len() as u64;
                }
                if b.mesh.plant.is_some() || b.mesh.lod.is_none() {
                    continue;
                }
                let n = b.instances.len() as u64;
                let drawn = (b.indices.len() / 3) as u64 * n;
                let original = if view == 0 && b.indices.start >= b.mesh.count {
                    u64::from(b.mesh.count / 3) * n
                } else {
                    drawn
                };
                for (total, value) in self.static_lod_work[base..base + 5].iter_mut().zip([
                    drawn,
                    original,
                    1,
                    n,
                    if drawn < original { n } else { 0 },
                ]) {
                    *total += value;
                }
            }
        }
        self.vegetation_triangles = [(0, 0); 2];
        // Keep the full-detail baseline after object culling, before trimming
        // any ranges, even when the last visible index was zero.
        self.vegetation_triangles[0].1 = skipped_tree_triangles[0];
        self.vegetation_triangles[1].1 = skipped_tree_triangles[1];
        for (view, batches) in lists[..4].iter().enumerate() {
            let (submitted, original) = &mut self.vegetation_triangles[usize::from(view > 0)];
            for b in batches.iter().filter(|b| b.mesh.plant.is_some()) {
                self.plant_work[2 + usize::from(view > 0)] += 1;
                *submitted += (b.indices.len() / 3) as u64 * b.instances.len() as u64;
                *original += u64::from(b.mesh.count / 3) * b.instances.len() as u64;
            }
        }
        self.impostor_counts = [0; 2];
        let tree_draws: Vec<_> = trees
            .into_values()
            .map(|group| {
                let draw = group.prepare(device, queue, &self.pipes, &mut instances);
                draw.count(&mut self.impostor_counts, &mut self.vegetation_triangles[0]);
                draw
            })
            .collect();
        #[cfg(target_os = "macos")]
        crate::load::finish_atlases(device)?;
        let local_work = if let Some(atlas) = self.local_shadow.as_mut() {
            atlas.prepare(
                local_plan,
                objects
                    .iter()
                    .take_while(|(mesh, ..)| !forward(mesh))
                    .map(|&(mesh, item, _, _)| (mesh, item)),
                &mut instances,
                casters_changed || reset || rebased,
                self.wind,
            )
        } else {
            local_shadow::Work::default()
        };
        if coast_changed || instances.len() > self.buffers.capacity {
            self.buffers = Buffers::new(
                device,
                &self.pipes,
                instances.len().max(64).next_power_of_two(),
                self.sea.as_ref(),
            );
        }
        self.buffers
            .reserve_shadow_views(device, &self.pipes, local_work.view_count());
        local_work.upload(queue, &self.buffers.shadow_views, &frame);
        let marked = dented.then_some(instances.as_slice());
        if !instances.is_empty() {
            queue.write_buffer(&self.buffers.instances, 0, cast_slice(&instances));
        }
        if let Some(gpu_lights) = gpu_lights {
            queue.write_buffer(&self.buffers.lights, 0, bytes_of(&gpu_lights));
        }
        #[cfg(target_os = "macos")]
        let fg_active = Self::prepare_frame_gen(
            &mut self.metalfx,
            self.frame_gen && self.frame_gen_supported,
            device,
            queue,
            self.width,
            self.height,
            self.format,
        );
        let mut timings = Timings::begin(self.profiler.as_mut(), device, queue);
        let mut encoder = device.create_command_encoder(&Default::default());
        self.poses.dispatch(&mut encoder, &mut timings);
        if let Some(s) = &self.sea {
            s.simulate(&mut encoder, &mut timings);
        }
        let views = &self.buffers.views;
        queue.write_buffer(&views[0].0, 0, bytes_of(&frame));
        self.clouds.draw(
            &mut encoder,
            &mut timings,
            queue,
            camera.focus + phase.as_vec3(),
            sunlight,
            dt,
        );
        if self.frame == 0 || frame.sunlight != self.last_sun {
            let mut rp = pass(
                &mut encoder,
                "Atmosphere",
                &[&self.sky],
                None,
                false,
                timings.render(Stage::Atmosphere),
            );
            rp.set_pipeline(&self.pipes.sky);
            rp.set_bind_group(0, &views[0].1, &[]);
            rp.draw(0..3, 0..1);
            self.last_sun = frame.sunlight;
        }
        for (i, shadow) in self.shadows.iter().enumerate() {
            if updates[i] == ShadowUpdate::Reuse {
                continue;
            }
            let batches = &lists[i + 1];
            let view = &views[i + 1];
            let light_frame = Frame {
                clip: frame.shadows[i],
                ..frame
            };
            queue.write_buffer(&view.0, 0, bytes_of(&light_frame));
            let mut rp = pass(
                &mut encoder,
                "Sun cascade",
                &[],
                Some((shadow, DepthMode::Shadow)),
                updates[i] == ShadowUpdate::FillCenter,
                timings.render_if(
                    [
                        Stage::NearShadow,
                        Stage::MidShadow,
                        Stage::FarShadow,
                        Stage::Overhead,
                    ][i],
                    !batches.is_empty(),
                ),
            );
            rp.set_bind_group(0, &view.1, &[]);
            // As in the G-buffer, only cutouts need to fetch alpha.
            let split = batches.partition_point(|b| !b.mesh.masked);
            damage_runs(&batches[..split], marked, |run, damaged| {
                rp.set_pipeline(if damaged {
                    &self.pipes.shadow
                } else {
                    &self.pipes.intact_shadow
                });
                draw_inputs(&mut rp, run, 1, Inputs::Position);
            });
            draw_cutouts(
                &mut rp,
                &batches[split..],
                Inputs::Mask,
                &self.pipes.masked_shadow,
                &self.pipes.leaf_shadow,
            );
        }
        if let Some(atlas) = &self.local_shadow {
            atlas.draw(
                &mut encoder,
                &mut timings,
                &self.pipes,
                &self.buffers.shadow_views,
                &local_work,
            );
        }
        self.ambient.update(
            &mut encoder,
            &mut timings,
            updates[3] == ShadowUpdate::Reuse,
        );
        if scene_fog {
            self.fog.draw(queue, &mut encoder, &mut timings, &frame);
        }
        let mut receipt = None;
        self.gi_work = [0; 8];
        #[cfg(feature = "live-check")]
        {
            self.patch_work = [0; 2];
        }
        if self.probe_gi {
            let mixed = !gi_live.is_empty();
            let batches = &mut lists[VIEW_COUNT];
            if mixed {
                gi_cache::prioritize(batches, &mut gi_live);
            }
            let (moved, changed, proposed) = if capture_gi {
                self.gi_cache.update(
                    gi_cache::Region {
                        grid: frame.grid,
                        origin: scene.origin,
                    },
                    batches,
                    &instances,
                )
            } else {
                (false, false, None)
            };
            receipt = self.probes.prepare(device, changed, proposed);
            if capture_gi {
                self.captured_sun = sunlight;
                let triangles = |items: &[Batch]| {
                    items
                        .iter()
                        .map(|b| (b.indices.len() / 3) as u64 * b.instances.len() as u64)
                        .sum::<u64>()
                };
                let fixed = triangles(batches);
                let reuse = self.probes.can_relight();
                let patch = self.probes.patch();
                let strip =
                    patch.map(|area| gi_cache::entering(area, frame.grid, batches, &instances));
                let draws = strip.as_deref().unwrap_or(batches);
                if !reuse {
                    receipt = self.probes.record(device, fixed, mixed);
                }
                self.probes.clear_surfaces(&mut encoder);
                if let Some(list) = &receipt {
                    list.reset_header(&mut encoder);
                }
                if reuse || receipt.is_some() {
                    self.probes.set_renewal(queue, patch, receipt.is_some());
                }
                if reuse {
                    self.probes.relight(&mut encoder, &mut timings, &views[0].1);
                }
                #[cfg(feature = "live-check")]
                if patch.is_some() {
                    self.patch_work = [
                        if receipt.is_some() { 1 } else { 2 },
                        triangles(draws) as u32,
                    ];
                }
                self.gi_work = [
                    u64::from(moved),
                    u64::from(changed),
                    fixed,
                    triangles(&gi_live),
                    u64::from(receipt.is_some()),
                    u64::from(reuse),
                    self.probes.sample_count(),
                    self.probes.sample_bytes(),
                ];
                // Both groups compete in the same freshly cleared cells. Live
                // draws always use current vertices and never append to the list.
                if !reuse || patch.is_some() || !gi_live.is_empty() {
                    let mut rp = self.probes.capture(
                        &mut encoder,
                        timings.render_if(
                            Stage::GiCapture,
                            !batches.is_empty() || !gi_live.is_empty(),
                        ),
                        &views[0].1,
                        receipt.as_ref(),
                    );
                    if !reuse || patch.is_some() {
                        let pipelines = if patch.is_some() && receipt.is_none() {
                            self.probes.fill_pipelines()
                        } else {
                            self.probes.capture_pipelines(receipt.is_some())
                        };
                        draw_surface(&mut rp, draws, 3, pipelines);
                    }
                    if !gi_live.is_empty() {
                        damage_runs(&gi_live, marked, |run, damaged| {
                            draw_surface(&mut rp, run, 3, self.probes.live_pipelines(damaged));
                        });
                    }
                }
                if let Some(readback) = &receipt {
                    readback.copy(&mut encoder);
                }
            }
            self.probes.update(
                &mut encoder,
                &mut timings,
                queue,
                frame.grid,
                self.frame == 0 || rebased,
                geometry_changed || relight,
            );
        }
        if capture_reflections {
            let work = if refresh_surfaces {
                self.reflection_cache.update(
                    center,
                    scene.origin,
                    // Even a river without a mirror pool can wet nearby stones.
                    // Streamed tiles and paint can also change material inputs.
                    lake.is_some()
                        || river.is_some()
                        || seabed.is_some()
                        || assets.valley_active
                        || scene.repainted,
                    &lists[FIRST_FACE..],
                    &instances,
                )
            } else {
                reflection_cache::Work {
                    relit: (1 << FACES) - 1,
                    ..Default::default()
                }
            };
            self.reflection_work[..8].copy_from_slice(
                &[
                    work.relit,
                    work.drawn,
                    work.cold,
                    work.moved,
                    work.posed,
                    work.previous_pose,
                    work.changed,
                    work.fallback,
                ]
                .map(u64::from),
            );
            self.reflection_work[11] = u64::from(refresh_surfaces);
            for (i, vp) in cube_views.into_iter().enumerate() {
                let view = &views[VIEW_COUNT + i];
                let cube = Frame {
                    clip: vp,
                    previous_clip: vp,
                    inverse: vp.inverse(),
                    eye: center.extend(0.),
                    // A stored cube face has no temporal resolve of its own.
                    panorama: frame.panorama.with_z(0.),
                    shadow_shift: Vec4::ZERO,
                    ..frame
                };
                queue.write_buffer(&view.0, 0, bytes_of(&cube));
                let surface = &self.reflections.surfaces[i];
                let redraw = work.drawn & (1 << i) != 0;
                for b in &lists[FIRST_FACE + i] {
                    let triangles = (b.indices.len() / 3) as u64 * b.instances.len() as u64;
                    self.reflection_work[9] += triangles;
                    if redraw {
                        self.reflection_work[10] += triangles;
                    }
                }
                if redraw {
                    let mut rp = pass(
                        &mut encoder,
                        "Cache reflected surfaces",
                        &surface.colors.each_ref(),
                        Some((&surface.depth, DepthMode::Perspective)),
                        false,
                        timings
                            .render_if(Stage::ReflectionCache, !lists[FIRST_FACE + i].is_empty()),
                    );

                    rp.set_bind_group(0, &view.1, &[]);
                    damage_runs(&lists[FIRST_FACE + i], marked, |run, damaged| {
                        draw_cube(&mut rp, run, &self.pipes, damaged)
                    });
                }
            }
            // Finish the independent surface writes first. Interleaving each
            // face with its lighting would immediately sample the previous
            // pass's outputs six times. Lighting still sees all current faces.
            for (i, targets) in self.reflections.faces.iter().enumerate() {
                let view = &views[VIEW_COUNT + i];
                let surface = &self.reflections.surfaces[i];
                let redraw = work.drawn & (1 << i) != 0;
                let empty = self.reflection_cache.empty & (1 << i) != 0;
                if empty && !redraw {
                    continue;
                }
                let outputs = targets.each_ref();
                let mut rp = pass(
                    &mut encoder,
                    "Capture reflection face",
                    if redraw { &outputs } else { &outputs[..1] },
                    None,
                    false,
                    timings.render(Stage::ReflectionFaces),
                );
                if empty {
                    // Clear both outputs on an empty or vacated face.
                    continue;
                }
                rp.set_pipeline(if redraw {
                    &self.pipes.capture
                } else {
                    &self.pipes.relight
                });
                rp.set_bind_group(0, &view.1, &[]);
                rp.set_bind_group(1, &surface.gbuffer, &[]);
                rp.set_bind_group(2, &self.reflection_env, &[]);
                rp.draw(0..3, 0..1);
            }
            self.reflections.filter(&mut encoder, &mut timings);
        }
        let water = self
            .lake_capture
            .as_ref()
            .filter(|_| river_visible || (mirrored.is_some() && sw > 0));
        if let Some((lake, mirror)) = water.zip(mirrored).filter(|_| sw > 0) {
            // World reflection preserves projection jitter and reverses winding.
            // Its own frustum may include trees hidden from the main camera.
            let reflected = Frame {
                clip: clip * mirror,
                previous_clip: previous_clip * mirror,
                inverse: mirror * frame.inverse,
                shadow_shift: Vec4::ZERO,
                eye: mirror.transform_point3(camera.eye).extend(-1.),
                ..frame
            };
            let view = &views[MIRROR];
            queue.write_buffer(&view.0, 0, bytes_of(&reflected));
            let mut rp = pass(
                &mut encoder,
                "Lake reflected shore",
                &[&self.albedo, &self.normals, &self.emissive, &self.coat],
                Some((&self.depth, DepthMode::Perspective)),
                false,
                timings.render_if(Stage::LakeGeometry, !lists[LAKE].is_empty()),
            );
            rp.set_scissor_rect(sx, sy, sw, sh);
            rp.set_bind_group(0, &view.1, &[]);
            if self.lake_culling {
                // Keep draw order across program changes for exact depth ties.
                let kind = |b: &Batch| (b.mesh.double_sided, b.mesh.leaf_mask.is_some());
                for group in lists[LAKE].chunk_by(|a, b| kind(a) == kind(b)) {
                    let pipes = match kind(&group[0]) {
                        (false, _) => (&self.pipes.lake_single, &self.pipes.terrain_lake_single),
                        (true, true) => (&self.pipes.lake_leaf, &self.pipes.terrain_lake_surface),
                        (true, false) => {
                            (&self.pipes.lake_surface, &self.pipes.terrain_lake_surface)
                        }
                    };
                    draw_surface(&mut rp, group, 1, pipes);
                }
            } else {
                draw_surface(
                    &mut rp,
                    &lists[LAKE],
                    1,
                    (&self.pipes.lake_geometry, &self.pipes.terrain_lake_geometry),
                );
            }
            drop(rp);
            let mut rp = pass(
                &mut encoder,
                "Lake reflected light",
                &[&lake.radiance],
                None,
                false,
                timings.render(Stage::LakeLight),
            );
            rp.set_scissor_rect(sx, sy, sw, sh);
            rp.set_pipeline(&self.pipes.lake_light);
            rp.set_bind_group(0, &view.1, &[]);
            rp.set_bind_group(1, &self.gbuffer, &[]);
            rp.set_bind_group(2, &self.reflection_env, &[]);
            rp.draw(0..3, 0..1);
        }
        let (opaque, translucent) =
            lists[0].split_at(lists[0].partition_point(|b| !forward(b.mesh)));
        let (glass, blend) = translucent.split_at(translucent.partition_point(|b| !b.mesh.blend));
        {
            // Keep the shipping G-buffer in one pass. Only an explicit
            // detail run adds stores/loads to time cutouts and far trees.
            let detail = timings.detail;
            let solids = opaque.partition_point(|b| !b.mesh.masked);
            let targets = [
                &self.albedo,
                &self.normals,
                &self.emissive,
                &self.velocity,
                &self.coat,
            ];
            let depth = Some((&self.depth, DepthMode::Perspective));
            let mut rp = pass(
                &mut encoder,
                "G-buffer",
                &targets,
                depth,
                false,
                if detail {
                    timings.render_if(Stage::Opaque, solids > 0)
                } else {
                    timings.render_if(
                        Stage::Geometry,
                        !opaque.is_empty() || !tree_draws.is_empty(),
                    )
                },
            );

            rp.set_bind_group(0, &views[0].1, &[]);
            draw_camera(&mut rp, &opaque[..solids], &self.pipes, false, marked);
            if detail && solids < opaque.len() {
                drop(rp);
                rp = pass(
                    &mut encoder,
                    "G-buffer cutouts",
                    &targets,
                    depth,
                    true,
                    timings.render(Stage::Cutouts),
                );
                rp.set_bind_group(0, &views[0].1, &[]);
            }
            draw_camera(&mut rp, &opaque[solids..], &self.pipes, true, marked);
            if detail && !tree_draws.is_empty() {
                drop(rp);
                rp = pass(
                    &mut encoder,
                    "G-buffer impostors",
                    &targets,
                    depth,
                    true,
                    timings.render(Stage::Trees),
                );
                rp.set_bind_group(0, &views[0].1, &[]);
            }
            for draw in &tree_draws {
                draw.record(&mut rp, &self.pipes);
            }
        }
        {
            let targets = [&self.hdr, self.screen.ambient_target(self.frame)];
            let mut rp = pass(
                &mut encoder,
                "Lighting",
                &targets,
                None,
                false,
                timings.render(Stage::Lighting),
            );
            rp.set_pipeline(&self.pipes.lighting);
            rp.set_bind_group(0, &views[0].1, &[]);
            rp.set_bind_group(1, &self.gbuffer, &[]);
            rp.set_bind_group(2, &self.env, &[]);
            rp.draw(0..3, 0..1);
        }
        // Build the optional pipeline while loading the vehicle. Normal
        // driving does not encode a particle pass or touch the GPU buffer.
        let impacts = if let Some(physics) = &scene.physics
            && physics.telemetry().any(|(_, t)| t.damage.is_some())
        {
            let fx = self
                .particles
                .get_or_insert_with(|| particles::Particles::new(device, &self.depth));
            fx.update(queue, physics.debris_effects(), &frame, scene.origin);
            Some(fx)
        } else {
            None
        };
        let sky_to_previous =
            previous_clip * Mat4::from_translation(previous.eye - camera.eye) * frame.inverse;
        let cut = camera_cut(previous, camera);
        #[cfg(target_os = "macos")]
        let screen_output = if fg_active {
            self.metalfx.as_ref().unwrap().current_target_view()
        } else {
            output
        };
        #[cfg(not(target_os = "macos"))]
        let screen_output = output;
        self.screen.draw(
            device,
            queue,
            &mut encoder,
            &mut timings,
            &self.hdr,
            &self.albedo,
            &self.coat,
            &self.normals,
            &self.depth,
            &self.velocity,
            screen_output,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            self.editor_origin,
            clip,
            sky_to_previous,
            cut,
            camera.eye,
            scene
                .camera_settings
                .focus(camera.eye.distance(camera.focus), self.depth_of_field),
            scene.camera_settings,
            self.frame,
            dt,
            |encoder, timings, lit| {
                // The sea uses the shared opaque snapshot directly. There
                // is no planar image to allocate or render for this surface.
                let images = water
                    .map(|w| &w.images)
                    .or_else(|| sea_visible.then_some(&self.background));
                if let Some(images) = images {
                    encoder.copy_texture_to_texture(
                        lit.texture().as_image_copy(),
                        self.hdr.texture().as_image_copy(),
                        self.hdr.texture().size(),
                    );
                    let mut rp = pass(
                        encoder,
                        "Water surface",
                        &[lit, &self.velocity],
                        Some((&self.depth, DepthMode::Perspective)),
                        true,
                        timings.render(Stage::LakeSurface),
                    );
                    rp.set_pipeline(if sea_visible {
                        &self.pipes.sea
                    } else if river_visible {
                        &self.pipes.river
                    } else {
                        &self.pipes.lake
                    });
                    rp.set_bind_group(0, &views[0].1, &[]);
                    rp.set_bind_group(1, images, &[]);
                    rp.set_bind_group(2, &self.env, &[]);
                    if let Some(sea) = &self.sea {
                        sea.draw(&mut rp, &self.pipes.spray);
                    } else if let Some((surface, _)) = river {
                        surface.draw(&mut rp);
                    } else {
                        rp.draw(0..6, 0..1);
                    }
                }
                // Screen lighting has consumed HDR. Reuse it as a read-only
                // snapshot, with linear view depth in alpha, including water.
                if self.transmission && translucent.iter().any(|b| b.mesh.transmissive) {
                    encoder.copy_texture_to_texture(
                        lit.texture().as_image_copy(),
                        self.hdr.texture().as_image_copy(),
                        self.hdr.texture().size(),
                    );
                }
                // Thin glass reads the full HDR snapshot but never traces an
                // exit. Only true volumes can write or read the exit texture.
                if self.transmission && translucent.iter().any(|b| b.mesh.volume_exit) {
                    // The opaque normals are also dead after SSR. Reuse the
                    // target for the outward normals and depth of back faces.
                    let mut rp = pass(
                        encoder,
                        "Glass back faces",
                        &[&self.normals],
                        None,
                        false,
                        timings.render(Stage::Transparency),
                    );
                    rp.set_pipeline(&self.pipes.exits);
                    rp.set_bind_group(0, &views[0].1, &[]);
                    for run in translucent.chunk_by(|a, b| a.mesh.volume_exit == b.mesh.volume_exit)
                    {
                        if run[0].mesh.volume_exit {
                            draw(&mut rp, run, 1);
                        }
                    }
                }
                for (batches, pipeline, intact, label) in [
                    (glass, &self.pipes.glass, &self.pipes.intact_glass, "Glass"),
                    (
                        blend,
                        &self.pipes.transparent,
                        &self.pipes.intact_transparent,
                        "Alpha blend",
                    ),
                ] {
                    if batches.is_empty() {
                        continue;
                    }
                    let colors = [lit, &self.velocity];
                    let count = if batches[0].mesh.blend { 1 } else { 2 };
                    let mut rp = pass(
                        encoder,
                        label,
                        &colors[..count],
                        Some((&self.depth, DepthMode::Perspective)),
                        true,
                        timings.render(Stage::Transparency),
                    );
                    rp.set_bind_group(0, &views[0].1, &[]);
                    rp.set_bind_group(2, &self.env, &[]);
                    rp.set_bind_group(3, &self.background, &[]);
                    damage_runs(batches, marked, |run, damaged| {
                        rp.set_pipeline(if damaged { pipeline } else { intact });
                        draw(&mut rp, run, 1);
                    });
                }
                if let Some(fx) = impacts {
                    fx.draw(encoder, timings, lit);
                }
            },
        );
        #[cfg(target_os = "macos")]
        if fg_active {
            self.metalfx.as_mut().unwrap().encode_motion(
                device,
                queue,
                &mut encoder,
                &self.depth,
                &self.velocity,
                sky_to_previous,
            );
        }
        queue.submit([encoder.finish()]);
        #[cfg(target_os = "macos")]
        if fg_active {
            #[cfg(feature = "editor")]
            let origin = self.editor_origin;
            #[cfg(not(feature = "editor"))]
            let origin = [0, 0];
            self.metalfx.as_mut().unwrap().finish_real_frame(
                device,
                queue,
                self.depth.texture(),
                output,
                origin,
                camera.fov,
                dt,
                reset || self.frame == 0 || cut,
            );
        }
        timings.after_submit(queue);
        if let Some(readback) = receipt {
            readback.after_submit();
        }
        self.frame = self.frame.wrapping_add(1);
        self.prev = camera;
        self.prev_origin = scene.origin;
        if leaving_valley {
            assets.unload_valley();
        }
        if leaving_valley || scene.models_changed {
            scene.models_changed = false;
            // Keep shared plant and rock meshes only if the new scene still needs them.
            let used: std::collections::HashSet<_> = scene
                .world
                .query_mut::<&Object>()
                .into_iter()
                .map(|(_, o)| &o.shape)
                .collect();
            assets.meshes.retain(|shape, _| {
                !matches!(shape, Shape::Model(path) if path.starts_with("assets/nature/"))
                    || used.contains(shape)
            });
            #[cfg(target_arch = "wasm32")]
            assets.files.retain(|path, _| {
                !path.starts_with("assets/nature/")
                    || !path.ends_with(".glb")
                    || used.contains(&Shape::Model(path.clone()))
            });
        }
        scene.reset = false;
        scene.dirty = false;
        scene.repainted = false;
        scene.lights_dirty = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capped_local_light_set_is_deterministic_and_follows_camera_focus() {
        use crate::scene::{LightKind, LocalLight};
        let mut scene = Scene::default();
        scene.origin = glam::DVec3::new(100000., 0., 0.);
        for id in (1..=66).rev() {
            scene.lights.push(LocalLight {
                id,
                kind: LightKind::Point,
                position: scene.origin
                    + glam::DVec3::new(if id == 66 { 100. } else { 0.0005 }, 0., 0.),
                direction: Vec3::NEG_Y,
                color: Vec3::ONE,
                intensity: 1.,
                range: 1.,
                outer_angle: 0.,
                penumbra: 0.,
                shadow: false,
            });
        }
        let selected = active_lights(&scene, Vec3::ZERO);
        assert_eq!(
            selected.iter().map(|l| l.id).collect::<Vec<_>>(),
            (1..=64).collect::<Vec<_>>()
        );
        let gpu = pack_lights(&scene, &selected);
        assert_eq!(gpu.count[0], 64);
        assert!((gpu.items[0].pos_inv_range.x - 0.0005).abs() < 1e-8);
        let moved = active_lights(&scene, Vec3::X * 100.);
        assert_eq!(moved.len(), 64);
        assert_eq!(moved.last().unwrap().id, 66);
        assert!(!moved.iter().any(|l| l.id == 64));
        scene.lights.iter_mut().for_each(|l| l.intensity = 0.);
        assert!(active_lights(&scene, Vec3::ZERO).is_empty());
    }

    #[test]
    fn paint_merges_equal_neighbors_without_filling_gaps_or_duplicating_triangles() {
        let red = Vec4::X;
        let blue = Vec4::Z;
        let mut out = vec![];
        color_runs(
            [
                (0..3, red),
                (3..9, red),
                (9..12, blue),
                (12..15, red),
                (15..21, red),
                (24..30, red),
            ]
            .into_iter(),
            |span, tint| out.push((span, tint)),
        );
        assert_eq!(
            out,
            [(0..9, red), (9..12, blue), (12..21, red), (24..30, red)]
        );
    }

    #[test]
    fn submillimeter_tracking_keeps_projected_motion_at_distance() {
        // Fix the Halton sample to isolate point projection from AA jitter.
        let pixel = |camera, point| {
            let p = jittered_clip(camera, 1920., 1080., 1).project_point3(point);
            (p.x + 1.) * 960.
        };
        let local = |x| Camera {
            mount: None,
            eye: Vec3::new(x, 1., 4.),
            focus: Vec3::new(x, 1., 0.),
            fov: 52.,
        };
        for d in [0., 1000., 10000., 100000.] {
            let mut scene = Scene::default();
            let mut worst = [0_f32; 2];
            let mut stopped = [0; 2];
            let mut last = [f32::NAN; 2];
            for i in 0..=200 {
                let offset = i as f64 * 0.0005;
                let x = d + offset;
                let high = x as f32;
                let low = (x - f64::from(high)) as f32;
                let mut pose = [0.; 22];
                pose[0] = 22.;
                pose[2..8].copy_from_slice(&[high, 1., 4., high, 1., 0.]);
                pose[14] = 52.;
                pose[16] = low;
                pose[19] = low;
                scene.apply(&pose).unwrap();
                let point = DVec3::new(d, 1., 0.);
                let ideal = pixel(local(offset as f32), Vec3::Y);
                let actual = [
                    pixel(local(high), point.as_vec3()),
                    pixel(scene.camera, (point - scene.origin).as_vec3()),
                ];
                for j in 0..2 {
                    worst[j] = worst[j].max((actual[j] - ideal).abs());
                    stopped[j] += u32::from(actual[j] == last[j]);
                }
                last = actual;
            }
            println!(
                "projection_m {d} steps 200 stalled_before {} stalled_after {} max_px_before {:.7} max_px_after {:.7}",
                stopped[0], stopped[1], worst[0], worst[1]
            );
            assert_eq!(stopped[1], 0);
            assert!(worst[1] < 0.001);
            if d == 100000. {
                assert!(stopped[0] > 150 && worst[0] > 0.5);
            }
        }
    }

    #[test]
    fn mounted_shadow_grid_tracks_translation_but_not_the_outer_cascades() {
        let sun = Vec3::new(-2.8, 3.3, 3.6).normalize();
        let root = Vec3::new(-2.33, 0.62, 4.1);
        let aim = root - Vec3::Z * 2.14;
        let before = focused_cascades(sun, aim, DVec3::ZERO, Some(root));
        for delta in [
            Vec3::Z * 0.0917,
            Vec3::new(1.1, 0.1, -0.3),
            Vec3::new(-48., 48., 48.),
        ] {
            let after = focused_cascades(sun, aim + delta, DVec3::ZERO, Some(root + delta));
            let base = cascades(sun, aim + delta);
            assert_eq!(base[1..], after[1..]);
            let p = root + Vec3::new(0.8, 0.2, 1.1);
            assert!(
                before[0]
                    .transform_point3(p)
                    .abs_diff_eq(after[0].transform_point3(p + delta), 0.000004)
            );
        }
    }
    #[test]
    fn centred_receiver_cancels_jitter_without_altering_the_camera() {
        let w = 1280.;
        let h = 720.;
        let c = Camera {
            eye: Vec3::new(-1., 2., 6.),
            focus: Vec3::new(0., 0.5, -1.),
            fov: 41.,
            ..Default::default()
        };
        for k in 1..=16 {
            let jitter = jittered_clip(c, w, h, k);
            assert_eq!(receiver_shift(jitter, jitter, w, h, k), Vec4::ZERO);
            let d = receiver_shift(jitter, Mat4::IDENTITY, w, h, k);
            let v = c.focus;
            let depth = (jitter * v.extend(1.)).w;
            let on_ray = jitter.project_point3(v);
            let centered = jitter.project_point3(v + d.truncate() * depth);
            assert!((centered.x - on_ray.x + 2. * halton(k, 2) / w).abs() < 0.000001);
            assert!((centered.y - on_ray.y + 2. * halton(k, 3) / h).abs() < 0.000001);
        }
    }
    #[test]
    fn moving_origin_keeps_the_solar_texel_grid() {
        let sun = Vec3::new(-2.8, 3.3, 3.6).normalize();
        let focus = Vec3::new(-3., 5., 28.);
        let original = cascades(sun, focus);
        for delta in [Vec3::Z * 48., Vec3::new(-48., 48., 48.)] {
            let shifted = anchored_cascades(sun, focus - delta, delta.as_dvec3());
            for (a, b) in original.iter().zip(shifted) {
                let error = a.project_point3(focus) - b.project_point3(focus - delta);
                assert!(error.abs().max_element() < 0.00001, "{error:?}");
            }
        }
    }

    #[test]
    fn canopy_tracks_overhead_area_and_ignores_low_plants() {
        let bounds = Vec3::new(3., 2., 2.);
        let crown = Mat4::from_translation(Vec3::Y * 6.);
        let cover = |model, eye| crown_cover(model, -bounds, bounds, eye);
        let above = cover(crown, Vec3::ZERO);
        assert!((0.05..0.15).contains(&above));
        assert_eq!(cover(crown, Vec3::Y * 8.), 0.);
        assert!(cover(crown, Vec3::X * 30.) < above * 0.01);
        let rotated = crown * Mat4::from_rotation_y(1.2);
        assert!((cover(rotated, Vec3::ZERO) - above).abs() < 1e-6);
        assert!(cover(crown * Mat4::from_scale(Vec3::splat(0.2)), Vec3::ZERO) < above * 0.05);
    }

    #[test]
    fn perspective_separates_close_layers_even_at_a_distance() {
        let clip = perspective(1., 16. / 9.);
        let depth = |distance: f32| clip.project_point3(-Vec3::Z * distance).z;
        assert!((depth(0.05) - 1.).abs() < 1e-6);
        assert!(depth(500.).abs() < 1e-8);
        for distance in [1., 56., 100., 300., 499.] {
            let z = depth(distance);
            assert!(z > depth(distance + 0.0005));
            let p = clip.inverse().project_point3(Vec3::new(0., 0., z));
            assert!((p.z + distance).abs() < 0.0002);
        }
    }

    #[test]
    fn jitter_cancels_from_motion_and_sky_ignores_translation() {
        let old = Camera::default();
        let mut new = old;
        let shift = Vec3::new(0.3, 0., 0.);
        new.eye += shift;
        new.focus += shift;
        let project = |cam, sample| jittered_clip(cam, 1920., 1080., sample);
        let motion = |i: u32| {
            project(new, i).project_point3(old.focus) - project(old, i).project_point3(old.focus)
        };
        assert!((motion(3) - motion(9)).length() < 1e-6);
        let reprojection =
            project(old, 3) * Mat4::from_translation(-shift) * project(new, 3).inverse();
        let sky = Vec3::new(-0.3, 0.2, 0.);
        assert!((reprojection.project_point3(sky) - sky).length() < 1e-5);
        assert!(!camera_cut(old, new));
        new.eye = old.focus * 2. - old.eye;
        assert!(camera_cut(old, new));
        assert!(camera_cut(old, Camera { fov: 90., ..old }));
    }

    #[test]
    fn vehicle_camera_motion_is_continuous_until_an_actual_cut() {
        use crate::game::{Commands, Vehicle};
        let mut s = Scene::default();
        let mut c = Commands::default();
        let a = c.vehicle(Vehicle::default()).unwrap();
        let b = c.vehicle(Vehicle::default().at([5., 1., 0.])).unwrap();
        c.vehicle_camera(a, [0.; 3], [0., 0., -1.], 65., Default::default());
        s.apply_commands(&mut c).unwrap();
        let before = s.camera;
        let mut now = before;
        now.eye.z -= 1.;
        now.focus.z -= 1.;
        assert!(!camera_cut(before, now));
        now.mount.as_mut().unwrap().up = Vec3::X;
        assert!(camera_cut(before, now));
        now = before;
        now.eye.z -= 10.;
        now.focus.z -= 10.;
        assert!(camera_cut(before, now));
        c.vehicle_camera(b, [0.; 3], [0., 0., -1.], 65., Default::default());
        s.apply_commands(&mut c).unwrap();
        now = before;
        now.mount = s.camera.mount;
        assert!(camera_cut(before, now));
        now.mount = None;
        assert!(camera_cut(before, now));
        assert!(camera_cut(now, before));
    }

    #[test]
    fn floor_map_is_world_aligned_and_rejects_buried_bounds() {
        let y = 2.;
        let floor = floor_view(Vec3::ZERO, y);
        let texel = 16. / MAP_SIZE as f32;
        assert_eq!(
            floor,
            floor_view(Vec3::new(0.3 * texel, 5., -0.4 * texel), y)
        );
        let depth = |offset| floor.transform_point3(Vec3::Y * (y + offset)).z;
        assert!(depth(-0.012) > 0. && depth(-0.012) < depth(0.));
        assert!((4. * (depth(0.12) - depth(0.)) - 0.12).abs() < 1e-6);
        let min = Vec3::splat(-0.5);
        let max = Vec3::splat(0.5);
        let model = Mat4::from_translation(Vec3::Y * (y - 0.51));
        assert!(!reaches_above(model, min, max, y));
        assert!(reaches_above(
            model * Mat4::from_rotation_z(0.6),
            min,
            max,
            y
        ));
    }

    #[test]
    fn clip_culling_keeps_near_plane_intersections() {
        let clip = perspective(1., 1.);
        let inside = |x, z| {
            visible(
                clip * Mat4::from_translation(Vec3::new(x, 0., z)),
                Vec3::splat(-0.5),
                Vec3::splat(0.5),
            )
        };
        assert!(inside(0., -0.08));
        assert!(inside(0., -30.));
        assert!(!inside(20., -2.));
        assert!(!inside(0., 2.));
        assert!(!inside(0., -505.));
    }

    #[test]
    fn zero_sun_keeps_ao_and_refreshes_the_cascades_on_return() {
        use ShadowUpdate::*;
        let on = Vec3::Y.extend(1.);
        let off = on.with_w(0.);
        assert_eq!(
            shadow_updates(true, on, off, true, false),
            [Reuse, Reuse, Reuse, Full]
        );
        assert_eq!(shadow_updates(false, off, off, true, true), [Reuse; 4]);
        assert_eq!(
            shadow_updates(false, off, on, true, true),
            [Full, Full, Outer, Reuse]
        );
        assert_eq!(
            shadow_updates(false, off, on, false, false),
            [Full, Outer, Outer, Reuse]
        );
    }

    #[test]
    fn shadows_follow_direction_and_geometry_but_not_nonzero_power() {
        use ShadowUpdate::*;
        let sun = Vec3::Y.extend(1.);
        let moved = Vec3::Z.extend(1.);
        assert_eq!(
            shadow_updates(false, sun, sun.with_w(2.), true, false),
            [Reuse; 4]
        );
        assert_eq!(
            shadow_updates(false, sun, moved, false, false),
            [Full, Outer, Outer, Reuse]
        );
        assert_eq!(
            shadow_updates(true, sun, sun, true, true),
            [Full, Full, Outer, Full]
        );
        assert_eq!(
            shadow_updates(false, sun, moved, true, true),
            [Full, Full, Outer, Reuse]
        );
    }

    #[test]
    fn deferred_reflection_only_completes_the_missing_center() {
        use ShadowUpdate::*;
        let sun = Vec3::Y.extend(1.);
        assert_eq!(shadow_updates(false, sun, sun, false, true), [Reuse; 4]);
        assert_eq!(
            shadow_updates(false, sun, sun, true, true),
            [Reuse, FillCenter, Reuse, Reuse]
        );
        assert_eq!(shadow_updates(false, sun, sun, true, false), [Reuse; 4]);
    }

    #[test]
    fn shadow_culling_leaves_room_for_filtering_and_normal_offsets() {
        for (cascade, offsets) in [(1, 0.003 + 0.011), (2, 0.011 + 0.04)] {
            let margin = (0.96 - SHADOW_CORE) * SUN_RADII[cascade - 1];
            let texel = 2. * SUN_RADII[cascade] / MAP_SIZE as f32;
            assert!(margin > (1.6 + 1.) * texel + offsets);
        }
        let mid = cascades(Vec3::Z, Vec3::ZERO)[1];
        let half = Vec3::splat(0.5);
        let inside = |x, y, angle| {
            let model = Mat4::from_translation(Vec3::new(x, y, 0.)) * Mat4::from_rotation_z(angle);
            inside_shadow_core(mid * model, -half, half)
        };
        assert!(inside(18., 0., 0.));
        assert!(!inside(18., 0., std::f32::consts::FRAC_PI_4));
        assert!(!inside(0., -18.2, 0.));
        assert!(!inside(-18.7, 0., 0.));
        assert!(!inside_shadow_core(
            mid,
            -Vec3::splat(30.),
            Vec3::splat(30.)
        ));
    }

    #[test]
    fn overhead_sun_centers_all_shadow_maps() {
        let p = Vec3::new(5., 1., -3.);
        for shadow in cascades(Vec3::Y, p) {
            let q = shadow.transform_point3(p);
            assert!(q.is_finite());
            assert!(q.x.abs() <= 1. / MAP_SIZE as f32 && q.y.abs() <= 1. / MAP_SIZE as f32);
            assert!((q.z - 0.5).abs() < 1e-6);
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod relight_test;
#[cfg(all(test, target_os = "macos"))]
mod shadow_test;
