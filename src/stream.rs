//! Two levels over one shared height field. Upload only bounded batches of
//! per-region lighting/texture attributes and never cache raw page bytes.
mod grid;
mod io;
mod policy;
use crate::{mesh::Mesh, vertices::Streams};
use glam::Vec3;
pub(crate) use grid::decode;
use policy::{COUNT, Plan};
use std::ops::Range;
use wgpu::{
    Buffer, BufferUsages, Device, IndexFormat, RenderPass, RenderPipeline,
    util::{BufferInitDescriptor, DeviceExt},
};

pub(crate) const SOURCE: &str = "assets/nature/valley.glb";
pub(crate) const BASE: &str = "assets/nature/valley/base.lum";
const EDGE: usize = 64;
const SIDE: usize = EDGE + 1;
const SAMPLES: usize = SIDE * SIDE;
const VERTICES: usize = SAMPLES * COUNT;
const TILE: u32 = 32 * 32 * 6;
const PAGE_BYTES: u64 = SAMPLES as u64 * 40;
pub(crate) type Hashes = [u32; COUNT];

pub(crate) struct Regions {
    hashes: Hashes,
    plan: Plan,
    loader: io::Loader,
    ready: [Option<Buffer>; COUNT],
    pending: [bool; COUNT],
    retry: [u32; COUNT],
    frame: u32,
    stats: [u32; 12],
}

fn buffer(device: &Device, usage: BufferUsages, bytes: &[u8]) -> Buffer {
    device.create_buffer_init(&BufferInitDescriptor {
        label: Some("Valley terrain"),
        usage,
        contents: bytes,
    })
}

impl Regions {
    pub(crate) fn upload(
        device: &Device,
        mesh: &Mesh,
        hashes: Hashes,
    ) -> (Box<Self>, Streams, Buffer) {
        let strip = grid::strip();
        let index = buffer(device, BufferUsages::INDEX, bytemuck::cast_slice(&strip));
        let mut words = vec![0u32; VERTICES * 10];
        let (pos, other) = words.split_at_mut(VERTICES * 3);
        let (coverage, compact) = other.split_at_mut(VERTICES * 3);
        let compact: &mut [u16] = bytemuck::cast_slice_mut(compact);
        for i in 0..VERTICES {
            let v = mesh.vertices[grid::point(i / SAMPLES, i % SAMPLES)];
            pos[i * 3..][..3].copy_from_slice(&v.position.map(f32::to_bits));
            coverage[i * 3..][..3].copy_from_slice(&[
                v.uv[0].to_bits(),
                v.uv[1].to_bits(),
                u32::from_le_bytes(v.color),
            ]);
            // Float16x4 preserves component order in both Metal vertex pulling
            // and WebGPU. The Snorm16x4 trial swapped pairs on native Metal.
            let encode = |x: f32| half::f16::from_f32(x).to_bits();
            compact[i * 8..][..3].copy_from_slice(&v.normal.map(encode));
            compact[i * 8 + 4..][..4].copy_from_slice(&v.tangent.map(encode));
        }
        let storage = buffer(device, BufferUsages::VERTEX, bytemuck::cast_slice(&words));
        let regions = Self {
            hashes,
            plan: Plan::new(grid::bounds(mesh)),
            loader: io::Loader::new(),
            ready: std::array::from_fn(|_| None),
            pending: [false; COUNT],
            retry: [0; COUNT],
            frame: 0,
            stats: [0; 12],
        };
        (
            Box::new(regions),
            Streams::packed(storage, VERTICES as u64),
            index,
        )
    }

    // A late reply can never resurrect a discarded area. On failure retry
    // only after a cooldown. A corrupt or old generation never reaches wgpu.
    // Return whether a bound attribute buffer changed. Requests, retries
    // and discarded replies alone do not invalidate reflected materials.
    pub(crate) fn advance(&mut self, device: &Device, eye: Vec3, dt: f32) -> bool {
        let mut changed = false;
        self.frame = self.frame.saturating_add(1);
        self.plan.update(eye, dt);
        for (id, slot) in self.ready.iter_mut().enumerate() {
            if !self.plan.keep(id) && slot.take().is_some() {
                changed = true;
                self.stats[6] += 1;
            }
        }
        for _ in 0..2 {
            let Some((id, bytes)) = self.loader.poll() else {
                break;
            };
            self.pending[id] = false;
            self.stats[8] = self.stats[8].saturating_add(bytes.len() as u32);
            if !self.plan.keep(id) {
                continue;
            }
            if let Some(data) = grid::precise(&bytes, id, self.hashes[id]) {
                self.ready[id] = Some(buffer(
                    device,
                    BufferUsages::VERTEX,
                    bytemuck::cast_slice(&data),
                ));
                self.stats[5] += 1;
                changed = true;
            } else {
                self.retry[id] = self.frame.saturating_add(120);
                self.stats[7] += 1;
            }
        }
        for &id in self.plan.wanted() {
            if self.ready[id].is_none() && !self.pending[id] && self.frame >= self.retry[id] {
                if !self.loader.request(id) {
                    break;
                }
                self.pending[id] = true;
                self.stats[4] += 1;
            }
        }
        self.stats[0] = self.ready.iter().flatten().count() as u32;
        self.stats[1] = self.pending.iter().filter(|&&p| p).count() as u32;
        let near = (0..COUNT).filter(|&id| self.plan.near(id));
        self.stats[2] = near.clone().count() as u32;
        self.stats[3] = near.filter(|&id| self.ready[id].is_none()).count() as u32;
        self.stats[10] = self.plan.wanted().len() as u32;
        self.stats[11] = self.stats[11].max(self.stats[1]);
        changed
    }

    pub(crate) fn stats(&self) -> [u32; 12] {
        let mut values = self.stats;
        values[9] = values[0] * PAGE_BYTES as u32;
        values
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn next_region(&mut self) -> String {
        self.loader.next_region()
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn provide_region(&mut self, path: &str, bytes: Vec<u8>) {
        self.loader.provide_region(path, bytes)
    }

    // The source order is 16 tiles per row. Eight regions share one
    // Uint16 template covering two rows. Merge adjacent fallback tiles.
    fn runs(
        &self,
        indices: Range<u32>,
        shaded: bool,
    ) -> impl Iterator<Item = (Range<u32>, Option<usize>)> + '_ {
        let mut tile = indices.start / TILE;
        let end = indices.end / TILE;
        let detail = move |t: u32| {
            let id = (t / 32 * 8 + (t % 16) / 2) as usize;
            (shaded && self.ready[id].is_some()).then_some(id)
        };
        std::iter::from_fn(move || {
            if tile >= end {
                return None;
            }
            let first = tile;
            let page = detail(first);
            let stop = (first / 32 * 32 + 32).min(end);
            tile += 1;
            while tile < stop && detail(tile) == page {
                tile += 1;
            }
            Some((first..tile, page))
        })
    }

    pub(crate) fn draws(&self, indices: Range<u32>) -> u64 {
        self.runs(indices, true).count() as u64
    }

    pub(crate) fn draw(
        &self,
        rp: &mut RenderPass,
        mesh: &crate::assets::Geometry,
        range: Range<u32>,
        instances: Range<u32>,
        pipelines: Option<(&RenderPipeline, &RenderPipeline)>,
    ) {
        let base = &mesh.vertex.storage;
        let total = VERTICES as u64;
        let points = SAMPLES as u64;
        rp.set_index_buffer(mesh.index.slice(..), IndexFormat::Uint16);
        let mut packed_active = false;
        for (tiles, detail) in self.runs(range, pipelines.is_some()) {
            let first = tiles.start;
            if let Some((full, packed)) = pipelines
                && packed_active != detail.is_none()
            {
                packed_active = detail.is_none();
                rp.set_pipeline(if packed_active { packed } else { full });
            }
            let (offset, len, local) = if let Some(id) = detail {
                let page = self.ready[id].as_ref().unwrap();
                rp.set_vertex_buffer(1, page.slice(..points * 12));
                rp.set_vertex_buffer(2, page.slice(points * 12..));

                (
                    id as u64 * points,
                    points,
                    first % 32 - first % 16 + first % 2,
                )
            } else {
                let offset = (first / 32) as u64 * 8 * points;
                let n = points * 8;
                if pipelines.is_some() {
                    let a = (total + offset) * 12;
                    let b = total * 24 + offset * 16;
                    rp.set_vertex_buffer(1, base.slice(a..a + n * 12));
                    rp.set_vertex_buffer(2, base.slice(b..b + n * 16));
                }
                (offset, n, first % 32)
            };
            rp.set_vertex_buffer(0, base.slice(offset * 12..(offset + len) * 12));
            rp.draw_indexed(
                local * TILE..(local + tiles.end - first) * TILE,
                0,
                instances.clone(),
            );
        }
        if packed_active && let Some((full, _)) = pipelines {
            rp.set_pipeline(full);
        }
    }
}
