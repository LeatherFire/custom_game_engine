//! One precomputed river ribbon per model. Use the actual triangles for
//! visibility and reserve the lake mirror for the level lower reach.
use super::{lake::Lake, visible};
use crate::{
    mesh::RiverMesh,
    vertices::{Inputs, Streams},
};
use glam::{Mat4, Vec3, Vec4};
use wgpu::{
    Buffer, BufferUsages, Device, IndexFormat, RenderPass,
    util::{BufferInitDescriptor, DeviceExt},
};

pub(crate) struct River {
    vertex: Streams,
    index: Buffer,
    count: u32,
    rise: f32,
    run: f32,
    // Conservative spans of consecutive triangles, including bends.
    spans: Vec<(Vec3, Vec3)>,
    pool: Option<Mat4>,
    pub extent: Vec4,
    pub banks: [Vec4; 8],
}

impl River {
    pub(crate) fn upload(device: &Device, surface: RiverMesh) -> Result<Box<Self>, String> {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        let mut pool_min = lo;
        let mut pool_max = hi;
        let mut spans = Vec::new();
        for indices in surface.indices.chunks(3 * 512) {
            let mut a = Vec3::splat(f32::INFINITY);
            let mut b = -a;
            for &i in indices {
                let p = Vec3::from(surface.vertices[i as usize].position);
                a = a.min(p);
                b = b.max(p);
            }
            lo = lo.min(a);
            hi = hi.max(b);
            if b.z > 0. {
                pool_min = pool_min.min(a);
                pool_max = pool_max.max(b);
            }
            spans.push((a - 0.002, b + 0.002));
        }
        if hi.z - lo.z < 0.001 || hi.x - lo.x < 0.001 {
            return Err("Degenerate river ribbon".into());
        }
        // Two pairs of X limits per vector. Include triangles that straddle
        // a slice so wet banks stay attached to a meandering bed.
        let mut banks = [Vec4::new(hi.x, lo.x, hi.x, lo.x); 8];
        let slice = |z: f32| ((16. * (z - lo.z) / (hi.z - lo.z)) as usize).min(15);
        for tri in surface.indices.chunks_exact(3) {
            let point = |i: u32| Vec3::from(surface.vertices[i as usize].position);
            let (a, b, c) = (point(tri[0]), point(tri[1]), point(tri[2]));
            let min = a.min(b).min(c);
            let max = a.max(b).max(c);
            for i in slice(min.z)..=slice(max.z) {
                let pair = &mut banks[i / 2];
                let k = (i % 2) * 2;
                pair[k] = pair[k].min(min.x);
                pair[k + 1] = pair[k + 1].max(max.x);
            }
        }
        let pool = (pool_max.z > 0.).then(|| {
            let center = Vec3::new((pool_min.x + pool_max.x) * 0.5, 0., pool_max.z * 0.5);
            let half = Vec3::new(
                (pool_max.x - pool_min.x) * 0.5 + 0.01,
                1.,
                pool_max.z * 0.5 + 0.01,
            );
            Mat4::from_translation(center) * Mat4::from_scale(half)
        });
        let index = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("River ribbon indices"),
            contents: bytemuck::cast_slice(&surface.indices),
            usage: BufferUsages::INDEX,
        });
        Ok(Box::new(Self {
            vertex: Streams::upload(device, &surface.vertices),
            index,
            count: surface.indices.len() as u32,
            rise: surface.rise,
            run: surface.run,
            spans,
            pool,
            extent: Vec4::new(lo.x, lo.z, hi.x, hi.z),
            banks,
        }))
    }

    pub(super) fn pool(&self, model: Mat4) -> Result<Option<Lake>, String> {
        if !model.is_finite()
            || model.y_axis.y <= 0.
            || model.y_axis.x != 0.
            || model.y_axis.z != 0.
            || model.x_axis.y != 0.
            || model.z_axis.y != 0.
            || model.determinant() <= 1e-7
        {
            return Err("A river requires an upright transform with positive scale".into());
        }
        self.pool.map(|p| Lake::new(model * p)).transpose()
    }

    pub(super) fn profile(&self, model: Mat4, mirror: bool) -> Vec4 {
        Vec4::new(self.rise, self.run, model.y_axis.y, f32::from(mirror))
    }

    pub(super) fn eye_floor(&self, model: Mat4, eye: Vec3) -> f32 {
        let p = model.inverse().transform_point3(eye);
        if p.z < self.extent.y || p.z > self.extent.w || p.x < self.extent.x || p.x > self.extent.z
        {
            return f32::NEG_INFINITY;
        }
        let t = (-p.z / self.run).clamp(0., 1.);
        model.w_axis.y + model.y_axis.y * self.rise * t * t * (3. - 2. * t) + 0.18
    }

    pub(super) fn visible(&self, clip: Mat4) -> bool {
        self.spans.iter().any(|&(min, max)| visible(clip, min, max))
    }

    pub(super) fn draw(&self, pass: &mut RenderPass) {
        self.vertex.bind(pass, Inputs::Mask);
        pass.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}
