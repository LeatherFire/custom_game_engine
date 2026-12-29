//! Local content-browser thumbnails, scoped to the open project. Never read
//! sidecars, decode textures or run project code to draw a geometry swatch.
use super::*;
use egui::{Color32, ColorImage, Context, TextureHandle};
use glam::{Mat4, Vec2, Vec3};
use luma_engine::editor_scene::project_file;
use std::{
    io::Read,
    sync::mpsc::{Receiver, SyncSender, sync_channel},
};

const SIDE: usize = 160;
const MAX_BYTES: usize = 32 * 1024 * 1024;

struct Image {
    pixels: ColorImage,
    triangles: usize,
}
pub(super) struct Thumbnail {
    pub texture: TextureHandle,
    pub triangles: usize,
}

struct Worker {
    jobs: SyncSender<String>,
    ready: Receiver<(String, Option<Image>)>,
}

#[derive(Default)]
pub(super) struct Cache {
    worker: Option<Worker>,
    pending: HashSet<String>,
    entries: VecDeque<(String, Option<Thumbnail>)>,
}
impl Cache {
    pub fn update(&mut self, root: &Path, ctx: &Context) {
        if self.worker.is_none() {
            let (tx, rx) = sync_channel::<String>(32);
            let (send, ready) = sync_channel(32);
            let root = root.to_owned();
            let repaint = ctx.clone();
            let thread = std::thread::Builder::new()
                .name("luma-thumbnail".into())
                .spawn(move || {
                    while let Ok(file) = rx.recv() {
                        let image = load(&root, &file);
                        if send.send((file, image)).is_err() {
                            break;
                        }
                        repaint.request_repaint();
                    }
                });
            if thread.is_ok() {
                self.worker = Some(Worker { jobs: tx, ready });
            }
        }
        let Some(worker) = &self.worker else { return };
        while let Ok((file, image)) = worker.ready.try_recv() {
            self.pending.remove(&file);
            let thumb = image.map(|img| Thumbnail {
                texture: ctx.load_texture(&file, img.pixels, egui::TextureOptions::LINEAR),
                triangles: img.triangles,
            });
            self.entries.push_front((file, thumb));
            self.entries.truncate(128);
        }
    }
    pub fn visible(&mut self, file: &str) -> Option<&Thumbnail> {
        if let Some(index) = self.entries.iter().position(|(key, _)| key == file) {
            let hit = self.entries.remove(index)?;
            self.entries.push_front(hit);
            return self.entries.front()?.1.as_ref();
        }
        if !self.pending.contains(file)
            && let Some(worker) = &self.worker
            && worker.jobs.try_send(file.to_owned()).is_ok()
        {
            self.pending.insert(file.to_owned());
        }
        None
    }
}

fn load(root: &Path, file: &str) -> Option<Image> {
    let path = project_file(root, file).ok()?;
    let source = std::fs::File::open(path).ok()?;
    if source.metadata().ok()?.len() > MAX_BYTES as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    source
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > MAX_BYTES {
        return None;
    }
    swatch(&bytes)
}

struct Part {
    vertices: Vec<Vec3>,
    indices: Vec<u32>,
    tint: Vec3,
}

// The rest pose and material tint identify a part even when it is far
// from the model origin. Unsupported resources use the regular file icon.
fn swatch(bytes: &[u8]) -> Option<Image> {
    let glb = gltf::Gltf::from_slice(bytes).ok()?;
    let bin = glb.blob.as_deref()?;
    if glb.buffers().len() != 1
        || glb
            .views()
            .any(|v| v.offset().saturating_add(v.length()) > bin.len())
    {
        return None;
    }
    let scene = glb.default_scene().or_else(|| glb.scenes().next())?;
    let view = Mat4::look_at_rh(Vec3::ZERO, Vec3::new(-1., -0.62, 0.79), Vec3::Y);
    let mut stack: Vec<_> = scene.nodes().map(|n| (n, view)).collect();
    let mut seen = HashSet::new();
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let mut budget = 2_000_000_usize;
    let mut parts = vec![];
    while let Some((node, parent)) = stack.pop() {
        if !seen.insert(node.index()) || seen.len() > 4096 {
            return None;
        }
        let to_eye = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        stack.extend(node.children().map(|n| (n, to_eye)));
        let Some(mesh) = node.mesh() else { continue };
        for part in mesh.primitives() {
            if part.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let positions = part.get(&gltf::Semantic::Positions)?;
            let count = positions.count();
            if positions.sparse().is_some() || part.indices().is_some_and(|a| a.sparse().is_some())
            {
                return None;
            }
            budget = budget
                .checked_sub(count)?
                .checked_sub(part.indices().map_or(count, |a| a.count()))?;
            let reader = part.reader(|_| Some(bin));
            let vertices = reader
                .read_positions()?
                .map(|p| {
                    let v = to_eye.transform_point3(Vec3::from(p));
                    low = low.min(v);
                    high = high.max(v);
                    v
                })
                .collect::<Vec<_>>();
            if vertices.len() != count || vertices.iter().any(|v| !v.is_finite()) {
                return None;
            }
            let indices = if part.indices().is_some() {
                reader.read_indices()?.into_u32().collect()
            } else {
                (0..count as u32).collect()
            };
            let [r, g, b, _] = part.material().pbr_metallic_roughness().base_color_factor();
            let tint = Vec3::new(r, g, b).max(Vec3::splat(0.006)).powf(0.45);
            parts.push(Part {
                vertices,
                indices,
                tint,
            });
        }
    }
    let size = (high - low).truncate().max_element();
    if !size.is_finite() || size <= 1e-7 {
        return None;
    }
    let scale = SIDE as f32 * 0.91 / size;
    let mid = (low + high) * 0.5;
    let mut image = ColorImage::filled([SIDE; 2], Color32::TRANSPARENT);
    let mut depth = vec![f32::NEG_INFINITY; SIDE * SIDE];
    let mut triangles = 0;
    let mut pixels = 12_000_000_usize;
    for mut part in parts {
        for p in &mut part.vertices {
            *p = (*p - mid) * Vec3::new(scale, -scale, scale)
                + Vec3::new(SIDE as f32 / 2., SIDE as f32 / 2., 0.);
        }
        for tri in part.indices.chunks_exact(3) {
            let at = |i: u32| part.vertices.get(i as usize).copied();
            let (a, b, c) = (at(tri[0])?, at(tri[1])?, at(tri[2])?);
            triangles += 1;
            let ab = b - a;
            let ac = c - a;
            let normal = ab.cross(ac);
            if normal.z.abs() < 1e-7 {
                continue;
            }
            let n = normal.normalize() * normal.z.signum();
            let light = (n.dot(Vec3::new(-0.44, -0.79, 0.42))).max(0.);
            let col = (part.tint * (0.46 + 0.52 * light)
                + Vec3::new(0.095, 0.115, 0.14) * (1.55 - n.z))
                .min(Vec3::ONE)
                * 255.;
            let color = Color32::from_rgb(col.x as u8, col.y as u8, col.z as u8);
            let lo = a.min(b).min(c).floor().as_uvec3();
            let hi = a.max(b).max(c).ceil().as_uvec3();
            let (x1, y1) = (hi.x.min(SIDE as u32), hi.y.min(SIDE as u32));
            pixels =
                pixels.checked_sub((x1.saturating_sub(lo.x) * y1.saturating_sub(lo.y)) as usize)?;
            for y in lo.y..y1 {
                for x in lo.x..x1 {
                    let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                    let u = d.perp_dot(ac.truncate()) / normal.z;
                    let v = ab.truncate().perp_dot(d) / normal.z;
                    if u < 0. || v < 0. || u + v > 1. {
                        continue;
                    }
                    let z = a.z + u * ab.z + v * ac.z;
                    let index = y as usize * SIDE + x as usize;
                    if z > depth[index] {
                        image.pixels[index] = color;
                        depth[index] = z;
                    }
                }
            }
        }
    }
    image.pixels.iter().any(|c| c.a() != 0).then_some(Image {
        pixels: image,
        triangles,
    })
}

#[test]
fn swatches_fit_different_parts_and_reject_invalid_inputs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let body = load(root, "assets/vehicles/regent/shell.glb").unwrap();
    let door = load(root, "assets/vehicles/regent/front-left.glb").unwrap();
    assert!(body.triangles > 0 && door.triangles > 0);
    assert_ne!(body.pixels.pixels, door.pixels.pixels);
    assert!(load(root, "../assets/vehicles/regent/shell.glb").is_none());
    assert!(swatch(&[1, 2, 3]).is_none());
}
