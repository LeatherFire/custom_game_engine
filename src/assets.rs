//! File IO and GPU uploads happen only on first use, never per drawn instance.
use crate::{
    mesh::{self, Mesh},
    pipeline::{Pipelines, bind},
    scene::Shape,
};
use image::{Rgba, RgbaImage};
mod charts;
mod document;
#[cfg(all(target_os = "macos", feature = "editor"))]
pub use document::project_inputs;
mod uploads;
#[cfg(not(target_arch = "wasm32"))]
pub use document::check_model;
use std::{
    collections::HashMap,
    path::{Component, Path},
};
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};

#[derive(Default)]
pub struct Assets {
    #[cfg(all(feature = "editor", target_os = "macos"))]
    pub(crate) project_root: Option<std::path::PathBuf>,
    uploads: uploads::Uploads,
    #[cfg(any(feature = "diagnostics", all(feature = "editor", target_os = "macos")))]
    pub model_inputs: HashMap<String, Vec<String>>,
    pub reports: HashMap<String, gltf::json::Value>,
    #[cfg(target_arch = "wasm32")]
    waiting: HashMap<String, document::Document>,
    #[cfg(target_arch = "wasm32")]
    pub missing: std::collections::HashSet<String>,
    pub full_valley: bool,
    pub valley_active: bool,
    valley_bytes: u32,
    pub skip_static_lod: bool,
    pub meshes: HashMap<Shape, Vec<Geometry>>,
    failures: std::collections::HashSet<Shape>,
    #[cfg(target_arch = "wasm32")]
    pub requests: Vec<String>,
    #[cfg(target_arch = "wasm32")]
    pub files: HashMap<String, Vec<u8>>,
}

pub struct Geometry {
    pub(crate) chart: Option<Box<charts::Chart>>,
    pub(crate) pick: Option<Box<crate::picking::Surface>>,
    // Sadece oyunun boyanabilir üçgen önbelleğinde bulunmayan sabit yüzeyler.
    #[cfg(all(target_os = "macos", feature = "editor"))]
    pub(crate) editor_pick: Option<Box<crate::picking::Surface>>,
    pub skin: Option<Box<crate::renderer::poses::Source>>,
    pub regions: Option<Box<crate::stream::Regions>>,
    pub lake: Option<Box<glam::Mat4>>,
    pub sea: Option<std::sync::Arc<crate::renderer::sea::Domain>>,
    pub river: Option<Box<crate::renderer::river::River>>,
    pub basin: Option<Box<crate::renderer::lake_view::Basin>>,
    pub lake_ranges: Option<Box<crate::renderer::lake_ranges::LakeRanges>>,
    pub terrain: Option<Box<crate::renderer::terrain_tiles::Tiles>>,
    pub double_sided: bool,
    map_bytes: u64,
    shared_bytes: u64,
    pub vertex: crate::vertices::Streams,
    pub index: Buffer,
    pub index_format: IndexFormat,
    pub count: u32,
    pub lod: Option<crate::lod::Levels>,
    /// Only the first batch carries the model-wide selection scale.
    pub rigid_extent: Option<f32>,
    pub material: BindGroup,
    pub blend: bool,
    pub transmissive: bool,
    pub volume_exit: bool,
    pub masked: bool,
    pub leaf_mask: Option<BindGroup>,
    pub min_roughness: f32,
    pub glossy_coat: bool,
    pub live_material: bool,
    pub(crate) vehicle_surface: crate::mesh::VehicleSurface,
    pub(crate) emissive_name: Option<std::sync::Arc<str>>,
    pub thin_foliage: bool,
    pub diffuse_layer: bool,
    pub occluder: Option<Box<crate::renderer::occlusion::Occluder>>,
    pub impostor: Option<Box<crate::renderer::impostor::Tree>>,
    pub plant: Option<(crate::wind::Plant, f32)>,
    pub wind_padding: glam::Vec3,
    pub trunk: Option<Box<crate::renderer::trunk::Trunk>>,
    pub tree_ranges: Option<Box<crate::renderer::tree_ranges::TreeRanges>>,
    pub tree_bounds: Option<Box<crate::wind::TreeBounds>>,
    pub min: glam::Vec3,
    pub max: glam::Vec3,
}

impl Geometry {
    /// Shallow GPU handles for a posed instance. Rigid attachments keep their
    /// existing streams. Baked scenery visibility data has no place here.
    pub fn instance_part(&self) -> Self {
        Self {
            chart: None,
            pick: None,
            #[cfg(all(target_os = "macos", feature = "editor"))]
            editor_pick: None,
            skin: None,
            regions: None,
            lake: None,
            sea: None,
            river: None,
            basin: None,
            lake_ranges: None,
            terrain: None,
            double_sided: self.double_sided,
            map_bytes: self.map_bytes,
            shared_bytes: self.shared_bytes,
            vertex: self.vertex.clone(),
            index: self.index.clone(),
            index_format: self.index_format,
            count: self.count,
            lod: None,
            rigid_extent: None,
            material: self.material.clone(),
            blend: self.blend,
            transmissive: self.transmissive,
            volume_exit: self.volume_exit,
            masked: self.masked,
            leaf_mask: self.leaf_mask.clone(),
            min_roughness: self.min_roughness,
            glossy_coat: self.glossy_coat,
            live_material: self.live_material,
            vehicle_surface: self.vehicle_surface,
            emissive_name: self.emissive_name.clone(),
            thin_foliage: self.thin_foliage,
            diffuse_layer: self.diffuse_layer,
            occluder: None,
            impostor: None,
            plant: None,
            wind_padding: glam::Vec3::ZERO,
            trunk: None,
            tree_ranges: None,
            tree_bounds: None,
            min: self.min,
            max: self.max,
        }
    }
}

fn model_path(shape: &Shape) -> Option<&str> {
    match shape {
        Shape::Model(path) => Some(path),
        Shape::Lantern => Some("assets/sample.glb"),
        _ => None,
    }
}

fn valid(name: &str) -> bool {
    let p = Path::new(name);
    !name.contains(['\\', '%', ':', '?', '#'])
        && !name.chars().any(char::is_control)
        && p.starts_with("assets")
        && p.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}
fn relative(model: &str, uri: &str) -> Option<String> {
    if uri.is_empty() || uri.starts_with('/') {
        return None;
    }
    let path = Path::new(model).parent()?.join(uri.replace("%20", " "));
    let path = path.to_str()?;
    valid(path).then(|| path.to_owned())
}
#[cfg(not(target_arch = "wasm32"))]
fn read_file(path: &str) -> std::io::Result<Vec<u8>> {
    #[cfg(target_os = "macos")]
    let _file = crate::load::span(|r, d| {
        r.read += d;
        r.files += 1;
    });
    std::fs::read(path)
}
impl Assets {
    #[cfg(not(target_arch = "wasm32"))]
    fn read_file(&self, path: &str) -> std::io::Result<Vec<u8>> {
        #[cfg(all(feature = "editor", target_os = "macos"))]
        if let Some(root) = &self.project_root {
            let file =
                crate::editor_scene::project_file(root, path).map_err(std::io::Error::other)?;
            return std::fs::read(file);
        }
        read_file(path)
    }
    pub fn unload_valley(&mut self) {
        let shape = Shape::Model(crate::stream::SOURCE.into());
        self.meshes.remove(&shape);
        self.failures.remove(&shape);
        self.reports.remove(crate::stream::SOURCE);
        self.valley_active = false;
        self.valley_bytes = 0;
        #[cfg(target_arch = "wasm32")]
        {
            self.waiting.remove(crate::stream::SOURCE);
            self.files.remove(crate::stream::BASE);
            self.files.remove(crate::stream::SOURCE);
        }
    }
    pub fn stream_stats(&self) -> [u32; 12] {
        let Some(ground) = self
            .meshes
            .get(&Shape::Model(crate::stream::SOURCE.into()))
            .and_then(|m| m.first())
        else {
            return [0; 12];
        };
        let mut stats = ground
            .regions
            .as_deref()
            .map_or([0; 12], crate::stream::Regions::stats);
        stats[8] = stats[8].saturating_add(self.valley_bytes);
        stats[9] += (ground.vertex.storage.size() + ground.index.size()) as u32;
        stats
    }
    #[cfg(target_arch = "wasm32")]
    pub fn regions(&mut self) -> Option<&mut crate::stream::Regions> {
        self.meshes
            .get_mut(&Shape::Model(crate::stream::SOURCE.into()))?
            .first_mut()?
            .regions
            .as_deref_mut()
    }
    fn valley(&mut self) -> Result<Option<Vec<Mesh>>, String> {
        use crate::stream::{BASE, SOURCE};
        if !self.full_valley {
            #[cfg(not(target_arch = "wasm32"))]
            let base = self.read_file(BASE).unwrap_or_default();
            #[cfg(target_arch = "wasm32")]
            let Some(base) = self.files.get_mut(BASE) else {
                if !self.requests.iter().any(|s| s == BASE) {
                    self.requests.push(BASE.into());
                }
                return Ok(None);
            };
            #[cfg(target_arch = "wasm32")]
            let base = std::mem::take(base);
            self.valley_bytes = self.valley_bytes.saturating_add(base.len() as u32);
            if let Ok(meshes) = crate::stream::decode(&base) {
                #[cfg(target_arch = "wasm32")]
                self.files.remove(BASE);
                return Ok(Some(meshes));
            }
        }
        let result = self.read(SOURCE)?;
        #[cfg(target_arch = "wasm32")]
        if result.is_some() {
            self.files.remove(SOURCE);
            self.files.remove(BASE);
        }
        Ok(result)
    }

    pub fn retry_failed(&mut self) {
        if !self.failures.is_empty() {
            self.failures.clear();
            self.reports.retain(|_, r| r["status"] != "error");
            #[cfg(target_arch = "wasm32")]
            {
                self.files.clear();
                self.missing.clear();
                self.waiting.clear();
            }
        }
    }

    // Missing artwork should never take down the game loop. Interactive
    // sessions keep drawing the remaining scene until the next TS edit.
    pub fn end_batch(&mut self) {
        // An active document requeues missing sidecars on every visit until
        // they arrive. An abandoned one can stay in waiting after a scene
        // switch and must not retain the temporary upload batch.
        #[cfg(target_arch = "wasm32")]
        if !self.requests.is_empty() {
            return;
        }
        self.uploads.clear();
    }

    pub fn prepare(
        &mut self,
        shape: &Shape,
        device: &Device,
        queue: &Queue,
        pipeline: &Pipelines,
        strict: bool,
    ) -> Result<bool, String> {
        if self.failures.contains(shape) {
            return Ok(false);
        }
        match self.ensure(shape, device, queue, pipeline) {
            Err(error) => {
                let mut message = format!("Cannot load {shape:?}: {error}");
                if let Some(path) = model_path(shape) {
                    if !self
                        .reports
                        .get(path)
                        .is_some_and(|r| r["status"] == "error")
                    {
                        let mut report = crate::model_check::Report::new(path);
                        report.error(
                            "MODEL_PREPARE",
                            "",
                            &format!("Model çizime hazırlanamadı. {error}"),
                            "Model yolunu, doku boyutlarını ve cihaz sınırlarını kontrol edin.",
                        );
                        message = report.summary();
                        self.reports.insert(path.into(), report.json());
                    }
                }
                if strict {
                    return Err(message);
                }
                self.failures.insert(shape.clone());
                #[cfg(target_arch = "wasm32")]
                web_sys::console::error_1(&message.into());
                #[cfg(not(target_arch = "wasm32"))]
                eprintln!("{message}");
                Ok(false)
            }
            result => result,
        }
    }

    fn ensure(
        &mut self,
        shape: &Shape,
        device: &Device,
        queue: &Queue,
        pipeline: &Pipelines,
    ) -> Result<bool, String> {
        if self.meshes.contains_key(shape) {
            return Ok(false);
        }
        #[cfg(target_os = "macos")]
        let _asset = crate::load::span(if matches!(shape, Shape::Model(_) | Shape::Lantern) {
            |r, d| {
                r.assets += d;
                r.models += 1;
            }
        } else {
            |r, d| r.assets += d
        });
        let meshes = match shape {
            Shape::Ground => vec![mesh::ground()],
            Shape::Box => vec![mesh::cube()],
            Shape::Sphere => vec![mesh::sphere()],
            Shape::Model(_) | Shape::Lantern => {
                let path = if let Shape::Model(p) = shape {
                    p.as_str()
                } else {
                    "assets/sample.glb"
                };
                if !valid(path) {
                    return Err(format!("Use a model inside assets/: {path}"));
                }
                let source = if path == crate::stream::SOURCE {
                    self.valley()
                } else {
                    self.read(path)
                };
                let Some(mut meshes) = source? else {
                    return Ok(false);
                };
                if *shape == Shape::Lantern {
                    mesh::fit(&mut meshes);
                }
                meshes
            }
        };
        let skinned = meshes.iter().any(|m| m.skin.is_some());
        let landscape = meshes.iter().any(|m| {
            m.lake.is_some() || m.river.is_some() || m.sea.is_some() || m.terrain.is_some()
        });
        if skinned && landscape {
            return Err("Water and terrain must be separate from skinned models".into());
        }
        let plant = match shape {
            Shape::Model(path) if !skinned => crate::wind::Plant::named(path),
            _ => None,
        };
        let plant = plant.and_then(|kind| {
            if !meshes
                .iter()
                .any(|m| thin_foliage(&m.material) && m.material.transmission == 0.)
            {
                return None;
            }
            let height = meshes
                .iter()
                .flat_map(|m| &m.vertices)
                .map(|v| v.position[1])
                .fold(0., f32::max);
            (height > 1e-5).then_some((kind, height))
        });
        let tree = crate::renderer::impostor::Tree::new(plant, &meshes);
        // Water tags can live only on the first batch. Exclude the entire
        // model, including any rigid attachments on a skinned model.
        let keep_surface = !skinned && !landscape && plant.is_none();
        let rigid = if keep_surface
            && !self.skip_static_lod
            && matches!(shape, Shape::Model(_) | Shape::Lantern)
        {
            crate::lod::rigid::extent(&meshes)
        } else {
            None
        };
        let locks = (plant.is_some() || rigid.is_some()).then(|| crate::lod::seams(&meshes));
        let mut uploaded = meshes
            .into_iter()
            .enumerate()
            .map(|(part, m)| {
                upload(
                    m,
                    device,
                    queue,
                    pipeline,
                    plant,
                    (rigid, locks.as_ref().map_or(&[][..], |s| &s[part])),
                    keep_surface,
                    &mut self.uploads,
                )
            })
            .collect::<Result<Vec<_>, String>>()?;
        // Only the first part owns the optional atlas of the entire model.
        let has_levels = uploaded.iter().any(|m| m.lod.is_some());
        if let Some(first) = uploaded.first_mut() {
            first.rigid_extent = rigid.filter(|_| has_levels);
            first.impostor = tree;
        }
        if let Some(path) = model_path(shape)
            && let Some(report) = self.reports.get_mut(path)
        {
            let gpu = &mut report["gpu"];
            gpu["geometryBytes"] = uploaded
                .iter()
                .map(|m| m.vertex.storage.size() + m.index.size())
                .sum::<u64>()
                .into();
            gpu["textureBytes"] = uploaded.iter().map(|m| m.map_bytes).sum::<u64>().into();
            let saved = uploaded.iter().map(|m| m.shared_bytes).sum::<u64>();
            let uv = uploaded
                .iter()
                .filter_map(|m| m.chart.as_ref())
                .map(|chart| chart.uv_bytes())
                .sum::<u64>();
            for (key, bytes) in [("sharedTextureBytes", saved), ("lightmapUvBytes", uv)] {
                if bytes != 0 {
                    gpu[key] = bytes.into();
                } else if let Some(fields) = gpu.as_object_mut() {
                    fields.remove(key);
                }
            }
            gpu["triangles"] = uploaded
                .iter()
                .map(|m| u64::from(m.count) / 3)
                .sum::<u64>()
                .into();
            gpu["wind"] = plant
                .map_or_else(|| "off".to_owned(), |(kind, _)| format!("{kind:?}"))
                .into();
            if report["status"] == "warning" {
                let mut message = format!("Luma · {path}");
                for issue in report["issues"].as_array().into_iter().flatten().take(8) {
                    use std::fmt::Write;
                    let field = |k: &str| issue[k].as_str().unwrap_or_default();
                    let _ = write!(
                        message,
                        "\n[{}] {} {} {}",
                        field("code"),
                        field("pointer"),
                        field("message"),
                        field("advice")
                    );
                }
                #[cfg(target_arch = "wasm32")]
                web_sys::console::warn_1(&message.into());
                #[cfg(not(target_arch = "wasm32"))]
                eprintln!("{message}");
            }
        }
        self.meshes.insert(shape.clone(), uploaded);
        Ok(true)
    }
}

// One upload feeds the camera, cascades, GI and all reflection faces.
// Keep the original u32 stream if any merged primitive needs the full range.
fn compact_indices(indices: &[u32]) -> Option<Vec<u16>> {
    indices.iter().map(|&i| u16::try_from(i).ok()).collect()
}

fn thin_foliage(m: &mesh::Material) -> bool {
    m.alpha_cutoff >= 0. && m.double_sided && m.coat[0] == 0. && m.metallic < 0.02
}

// Both specialized passes omit the vertex color. A single tinted vertex,
// non-unit alpha factor or transmissive material requires the general path.
fn texture_only_leaf(mesh: &Mesh) -> bool {
    let m = &mesh.material;
    thin_foliage(m)
        && m.transmission == 0.
        && m.alpha_cutoff > 0.
        && m.base_map.is_some()
        && m.color[3] == 1.
        && mesh.vertices.iter().all(|v| v.color == [255; 4])
}

fn upload(
    mut mesh: Mesh,
    device: &Device,
    queue: &Queue,
    pipeline: &Pipelines,
    plant: Option<(crate::wind::Plant, f32)>,
    (rigid, locked): (Option<f32>, &[bool]),
    keep_surface: bool,
    uploads: &mut uploads::Uploads,
) -> Result<Geometry, String> {
    if mesh.vertices.is_empty() || mesh.indices.is_empty() {
        return Err("Cannot upload an empty mesh".into());
    }
    let buffer = |usage, contents: &[u8]| {
        device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents,
            usage,
        })
    };
    let mut min = glam::Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for v in &mesh.vertices {
        let p = glam::Vec3::from(v.position);
        min = min.min(p);
        max = max.max(p);
    }
    // Keep only verified opaque patches of rigid parts as occluders.
    let skin = mesh
        .skin
        .take()
        .map(|s| crate::renderer::poses::Source::new(device, *s, &mesh.vertices))
        .transpose()?;
    let occluder = if plant.is_none() && skin.is_none() {
        crate::renderer::occlusion::Occluder::from_mesh(&mesh, max - min)
    } else {
        None
    };
    if plant.is_some() && mesh.terrain.is_some() {
        return Err("LUMA_terrain requires rigid geometry".into());
    }
    let basin = if plant.is_none() && skin.is_none() {
        crate::renderer::lake_view::Basin::new(&mesh)
    } else {
        None
    };
    let lake_ranges = if plant.is_none() && mesh.terrain.is_none() && skin.is_none() {
        crate::renderer::lake_ranges::LakeRanges::new(&mesh)
    } else {
        None
    };
    let count = mesh.indices.len() as u32;
    let trunk = match plant {
        Some((crate::wind::Plant::Tree, height)) => {
            crate::renderer::trunk::Trunk::new(&mesh, height)
        }
        _ => None,
    };
    let mut tree_ranges = if matches!(plant, Some((crate::wind::Plant::Tree, _)))
        && mesh.material.alpha_cutoff != -2.
        && mesh.material.transmission == 0.
    {
        crate::renderer::tree_ranges::TreeRanges::new(&mesh.vertices, &mesh.indices)
    } else {
        None
    };
    let lod = plant
        .filter(|_| mesh.material.alpha_cutoff != -2. && mesh.material.transmission == 0.)
        .map(|plant| {
            #[cfg(target_os = "macos")]
            let _lod = crate::load::span(|r, d| r.lod += d);
            crate::lod::build(&mesh.vertices, &mut mesh.indices, plant, locked)
        })
        .filter(|_| mesh.indices.len() > count as usize)
        .or_else(|| {
            // Occlusion relies on the exact opaque surface. Never replace
            // a proven blocker with an approximation.
            let extent = rigid.filter(|_| occluder.is_none() && basin.is_none())?;
            #[cfg(target_os = "macos")]
            let _lod = crate::load::span(|r, d| r.lod += d);
            crate::lod::rigid::build(&mut mesh, extent, locked)
        });
    if let (Some(ranges), Some(levels)) = (&mut tree_ranges, &lod) {
        ranges.add_levels(&mesh.vertices, &mesh.indices, levels);
    }
    let (regions, vertex, index, index_format, pick) =
        if let Some(hashes) = mesh.terrain.as_ref().and_then(|t| t.pages) {
            let (regions, vertex, index) = crate::stream::Regions::upload(device, &mesh, hashes);
            (Some(regions), vertex, index, IndexFormat::Uint16, None)
        } else {
            let vertex = crate::vertices::Streams::source(device, &mesh.vertices, skin.is_some());
            let compact = compact_indices(&mesh.indices);
            let (index, index_format) = if let Some(compact) = &compact {
                (
                    buffer(BufferUsages::INDEX, bytemuck::cast_slice(compact)),
                    IndexFormat::Uint16,
                )
            } else {
                (
                    buffer(BufferUsages::INDEX, bytemuck::cast_slice(&mesh.indices)),
                    IndexFormat::Uint32,
                )
            };
            let pick = keep_surface
                .then(|| Box::new(crate::picking::Surface::new(&mut mesh, compact, count)));
            (None, vertex, index, index_format, pick)
        };
    #[cfg(all(target_os = "macos", feature = "editor"))]
    let editor_pick = (pick.is_none() && skin.is_none()).then(|| {
        let compact = compact_indices(&mesh.indices[..count as usize]);
        crate::picking::Surface::editor_only(&mut mesh, compact, count)
    });
    let thin_foliage = thin_foliage(&mesh.material);
    let texture_only = texture_only_leaf(&mesh);
    // Per-instance paint replaces the original linear RGB factor, including
    // zero channels. Texture, vertex colors and material alpha stay in place.
    if pick.as_ref().is_some_and(|s| !s.parts.is_empty()) {
        mesh.material.color[..3].fill(1.);
    }
    let m = mesh.material;
    // The forward pass already uses all 16 WebGPU texture slots. The loader
    // resolves conflicts with emission and clearcoat before reaching here.
    let diffuse_layer = m.diffuse_transmission > 0.;
    let emission = if let Some(map) = &m.lightmap {
        // This non-emissive material reuses the existing texture binding.
        [0., 0., 0., 1. + map.range]
    } else if diffuse_layer {
        let [r, g, b] = m.diffuse_transmission_color;
        [r, g, b, -m.diffuse_transmission]
    } else {
        let [r, g, b] = m.emissive;
        [r, g, b, f32::from(m.emissive_map.is_some())]
    };
    let material = buffer(
        BufferUsages::UNIFORM,
        bytemuck::cast_slice(&[
            m.color,
            emission,
            [
                m.metallic,
                m.roughness,
                m.alpha_cutoff,
                f32::from(m.double_sided),
            ],
            [
                m.coat[0],
                if diffuse_layer {
                    if cfg!(feature = "scattering-check") {
                        0.8
                    } else {
                        0.
                    }
                } else {
                    m.coat[1]
                },
                f32::from(m.packed_ao),
                f32::from(
                    m.ao_map.is_some()
                        && (!m.packed_ao || m.coat[0] > 0. || (diffuse_layer && m.mapped_optics)),
                ),
            ],
            [m.transmission, m.thickness, m.ior, m.normal_scale],
            [
                m.absorption[0],
                m.absorption[1],
                m.absorption[2],
                f32::from(m.mapped_optics),
            ],
        ]),
    );
    let sampler = device.create_sampler(&SamplerDescriptor {
        address_mode_u: AddressMode::Repeat,
        address_mode_v: AddressMode::Repeat,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: FilterMode::Linear,
        anisotropy_clamp: 4,
        ..Default::default()
    });
    // Only MASK has a hard discard. A single threshold cannot describe
    // varying vertex alpha, so leave that case on ordinary filtered mips.
    let mask_cutoff = if m.alpha_cutoff > 0. && m.color[3] > 0. {
        mesh.vertices.first().and_then(|v| {
            let alpha = v.color[3];
            (alpha > 0 && mesh.vertices.iter().all(|v| v.color[3] == alpha))
                .then(|| m.alpha_cutoff / (m.color[3] * (f32::from(alpha) / 255.)))
        })
    } else {
        None
    };
    let (chart, mut map_bytes) = match m.lightmap {
        Some(_) if plant.is_some() || skin.is_some() => {
            return Err("LUMA_lightmap requires static surfaces".into());
        }
        Some(map) => {
            let (chart, allocated) = uploads.charts.prepare(device, queue, *map)?;
            (Some(chart), allocated)
        }
        None => (None, 0),
    };
    let mut shared_bytes = 0;
    let mut leaf_mask = None;
    let mut map = |data: Option<RgbaImage>,
                   srgb: bool,
                   coverage: bool,
                   fallback: [u8; 4]|
     -> Result<TextureView, String> {
        let mut img = data.unwrap_or_else(|| RgbaImage::from_pixel(1, 1, Rgba(fallback)));
        let (width, height) = img.dimensions();
        if width.max(height) > device.limits().max_texture_dimension_2d || width.min(height) == 0 {
            return Err("Unsupported texture dimensions".into());
        }
        // Mask coverage and shadow alpha depend on the material. Never
        // substitute a regular colour mip chain for these derived maps.
        let shareable = !coverage && img.len() >= 4096;
        if shareable && let Some((view, bytes)) = uploads.get(&img, srgb) {
            map_bytes += bytes;
            shared_bytes += bytes;
            return Ok(view);
        }
        let remember = shareable && uploads.reserve(&img);
        let first_byte = map_bytes;
        let mut source = None;
        let levels = width.max(height).ilog2() + 1;
        let descriptor = TextureDescriptor {
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            label: Some("Material map"),
            mip_level_count: levels,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: if srgb {
                TextureFormat::Rgba8UnormSrgb
            } else {
                TextureFormat::Rgba8Unorm
            },
            usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        let texture = device.create_texture(&descriptor);
        let alpha = (coverage && texture_only).then(|| {
            device.create_texture(&TextureDescriptor {
                label: Some("Shadow alpha"),
                format: TextureFormat::R8Unorm,
                ..descriptor
            })
        });
        let mut channel = Vec::new();
        let mask = mask_cutoff.filter(|_| coverage).and_then(|cutoff| {
            #[cfg(target_os = "macos")]
            let _mask = crate::load::span(|r, d| r.coverage += d);
            crate::mips::MaskCoverage::new(&img, cutoff)
        });
        for mip_level in 0..levels {
            let (width, height) = img.dimensions();
            // RGBA8 ve varsa gölge için ayrılan tek kanal. Tüm mip düzeyleri.
            map_bytes += u64::from(width) * u64::from(height) * (4 + u64::from(alpha.is_some()));
            let next = (mip_level + 1 < levels).then(|| {
                if srgb {
                    #[cfg(target_os = "macos")]
                    let _srgb = crate::load::span(|r, d| r.srgb += d);
                    crate::mips::downsample(&img, coverage)
                } else {
                    #[cfg(target_os = "macos")]
                    let _linear = crate::load::span(|r, d| r.linear += d);
                    crate::mips::linear_mip(&img)
                }
            });
            if mip_level > 0
                && let Some(mask) = &mask
            {
                #[cfg(target_os = "macos")]
                let _mask = crate::load::span(|r, d| r.coverage += d);
                mask.adjust(&mut img);
            }
            let write = |target: &Texture, bytes: &[u8], stride: u32| {
                #[cfg(target_os = "macos")]
                let _write = crate::load::span(|r, d| r.writes += d);
                queue.write_texture(
                    TexelCopyTextureInfo {
                        texture: target,
                        mip_level,
                        origin: Origin3d::ZERO,
                        aspect: TextureAspect::All,
                    },
                    bytes,
                    TexelCopyBufferLayout {
                        bytes_per_row: Some(stride),
                        ..Default::default()
                    },
                    Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                );
            };
            write(&texture, &img, width * 4);
            // The mask must use the adjusted alpha bytes at every level.
            // The next mip above was generated from the unadjusted image.
            if let Some(mask) = &alpha {
                channel.clear();
                channel.extend(img.pixels().map(|p| p[3]));
                write(mask, &channel, width);
            }
            if let Some(next) = next {
                if remember && mip_level == 0 {
                    source = Some(img);
                }
                img = next;
            }
        }
        if let Some(alpha) = alpha {
            let shadow = bind(
                device,
                &pipeline.shadow_material,
                &[
                    material.as_entire_binding(),
                    R::Sampler(&sampler),
                    R::TextureView(&alpha.create_view(&Default::default())),
                ],
            );
            leaf_mask = Some(shadow);
        }
        let view = texture.create_view(&Default::default());
        if let Some(source) = source {
            uploads.store(source, srgb, view.clone(), map_bytes - first_byte);
        }
        Ok(view)
    };
    use BindingResource as R;
    let white = [255; 4];
    let min_roughness = m.roughness
        * m.mr_map.as_ref().map_or(1., |img| {
            f32::from(img.pixels().map(|p| p[1]).min().unwrap_or(255)) / 255.
        });
    let glossy_coat = m.coat[0] > 0.
        && (m.coat[1] < 0.62
            || m.ao_map.as_ref().is_some_and(|img| {
                img.pixels()
                    .any(|p| f32::from(p[3]) * m.coat[1] < 0.62 * 255.)
            }));
    let ao = map(m.ao_map, false, false, white)?;
    let extra = match &chart {
        Some(chart) => chart.view.as_ref().clone(),
        None => map(
            if diffuse_layer {
                m.diffuse_transmission_map
            } else {
                m.emissive_map
            },
            true,
            false,
            white,
        )?,
    };
    let material = bind(
        device,
        &pipeline.materials,
        &[
            material.as_entire_binding(),
            R::Sampler(&sampler),
            R::TextureView(&map(m.base_map, true, m.alpha_cutoff != -1., white)?),
            R::TextureView(&map(m.mr_map, false, false, white)?),
            R::TextureView(&map(m.normal_map, false, false, [128, 128, 255, 255])?),
            R::TextureView(&extra),
            R::TextureView(&ao),
            uploads.charts.coordinates(device, chart.as_deref()),
        ],
    );
    Ok(Geometry {
        chart,
        map_bytes,
        shared_bytes,
        pick,
        #[cfg(all(target_os = "macos", feature = "editor"))]
        editor_pick,
        skin,
        regions,
        lake: mesh.lake,
        sea: mesh.sea,
        river: mesh
            .river
            .map(|surface| crate::renderer::river::River::upload(device, *surface))
            .transpose()?,
        basin,
        lake_ranges,
        terrain: mesh.terrain,
        double_sided: m.double_sided,
        vertex,
        index,
        index_format,
        count,
        lod,
        rigid_extent: None,
        material,
        blend: m.alpha_cutoff == -2.,
        transmissive: m.transmission > 0.,
        volume_exit: m.transmission > 0. && m.thickness > 0.,
        masked: m.alpha_cutoff >= 0.,
        leaf_mask,
        min_roughness,
        glossy_coat,
        vehicle_surface: mesh.vehicle_surface,
        emissive_name: mesh.emissive_name,
        live_material: m.emissive != [0.; 3] || diffuse_layer,
        plant,
        occluder,
        impostor: None,
        wind_padding: plant.map_or(glam::Vec3::ZERO, |(kind, _)| kind.padding(min, max)),
        trunk,
        tree_ranges,
        tree_bounds: matches!(plant, Some((crate::wind::Plant::Tree, _)))
            .then(|| Box::new(crate::wind::TreeBounds::new(&mesh.vertices, min.y, max.y))),
        thin_foliage,
        diffuse_layer,
        min,
        max,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_resources_stay_below_the_model_folder() {
        let model = "assets/room/lamp.gltf";
        assert_eq!(
            relative(model, "tex/base%20color.png").as_deref(),
            Some("assets/room/tex/base color.png")
        );
        for uri in [
            "",
            "../other.bin",
            "/tmp/a",
            "https://example.org/file",
            "//host/file",
            r"..\a",
            "%2E%2E/a",
            "%252e%252e/a",
            "a?x",
            "a#b",
        ] {
            assert!(relative(model, uri).is_none(), "{uri}");
        }
    }

    #[test]
    fn leaf_shortcut_requires_an_unmodified_texture_mask() {
        let mut leaf = mesh::ground();
        leaf.material.double_sided = true;
        leaf.material.metallic = 0.;
        leaf.material.alpha_cutoff = 0.41;
        leaf.material.color = [0.3, 1., 0.6, 1.];
        assert!(!texture_only_leaf(&leaf));
        leaf.material.base_map = Some(RgbaImage::new(3, 5));
        assert!(texture_only_leaf(&leaf));
        for component in 0..4 {
            leaf.vertices[1].color[component] = 254;
            assert!(!texture_only_leaf(&leaf));
            leaf.vertices[1].color[component] = 255;
        }
        leaf.material.color[3] = 0.95;
        assert!(!texture_only_leaf(&leaf));
        leaf.material.color[3] = 1.;
        leaf.material.transmission = 0.2;
        assert!(!texture_only_leaf(&leaf));
        leaf.material.transmission = 0.;
        for cutoff in [-2., -1., 0.] {
            leaf.material.alpha_cutoff = cutoff;
            assert!(!texture_only_leaf(&leaf));
        }
    }

    #[test]
    fn compact_triangle_indices_never_wrap() {
        assert_eq!(compact_indices(&[0, 205, 65535]), Some(vec![0, 205, 65535]));
        assert_eq!(compact_indices(&[0, 205, 65536]), None);
        assert_eq!(compact_indices(&[u32::MAX, 0, 1]), None);
    }
}
