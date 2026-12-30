//! Y-up, right-handed meshes. UVs follow glTF's top-left convention.

use base64::Engine;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};
use image::RgbaImage;
use std::collections::{BTreeMap, btree_map::Entry};
use std::sync::Arc;

use crate::skin::{Rig, Skin};

pub(crate) mod diffuse;
pub(crate) mod lightmap;
mod vehicle_surface;
pub(crate) use vehicle_surface::VehicleSurface;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub tangent: [f32; 4],
    /// Linear glTF COLOR_0. GPU vertex fetch expands this UNORM attribute.
    pub color: [u8; 4],
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// glTF node spans in this material batch, before any LOD indices.
    pub(crate) parts: Vec<crate::picking::Part>,
    pub material: Material,
    pub(crate) vehicle_surface: VehicleSurface,
    pub(crate) emissive_name: Option<std::sync::Arc<str>>,
    pub skin: Option<Box<Skin>>,
    /// Optional empty glTF node, retained once on the first material batch.
    pub lake: Option<Box<Mat4>>,
    pub river: Option<Box<RiverMesh>>,
    pub sea: Option<std::sync::Arc<crate::renderer::sea::Domain>>,
    pub terrain: Option<Box<crate::renderer::terrain_tiles::Tiles>>,
}

/// Baked in model coordinates, outside the opaque material batches.
pub struct RiverMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub rise: f32,
    pub run: f32,
}

/// Base, emissive and diffuse transmission RGB are sRGB. Factors, alpha and data maps are linear.
pub struct Material {
    pub(crate) lightmap: Option<Box<lightmap::Lightmap>>,
    pub color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
    pub coat: [f32; 2],
    extension_uv: Option<u32>,
    pub double_sided: bool,
    pub base_map: Option<RgbaImage>,
    pub mr_map: Option<RgbaImage>,
    pub normal_map: Option<RgbaImage>,
    pub normal_scale: f32,
    pub transmission: f32,
    pub diffuse_transmission: f32,
    pub diffuse_transmission_color: [f32; 3],
    pub diffuse_transmission_map: Option<RgbaImage>,
    pub ior: f32,
    pub thickness: f32,
    pub absorption: [f32; 3],
    pub mapped_optics: bool,
    pub emissive_map: Option<RgbaImage>,
    pub ao_map: Option<RgbaImage>,
    pub packed_ao: bool,
    /// -1 for opaque, -2 for blend, or the glTF alpha mask threshold.
    pub alpha_cutoff: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            lightmap: None,
            color: [1.; 4],
            metallic: 1.,
            roughness: 1.,
            emissive: [0.; 3],
            coat: [0.; 2],
            extension_uv: None,
            double_sided: false,
            base_map: None,
            mr_map: None,
            normal_map: None,
            normal_scale: 0.,
            transmission: 0.,
            diffuse_transmission: 0.,
            diffuse_transmission_color: [1.; 3],
            diffuse_transmission_map: None,
            ior: 1.5,
            thickness: 0.,
            absorption: [0.; 3],
            mapped_optics: false,
            emissive_map: None,
            ao_map: None,
            packed_ao: false,
            alpha_cutoff: -1.,
        }
    }
}

impl Mesh {
    // Append an indexed rectangular patch with outward winding U cross V.
    fn patch(&mut self, w: u32, h: u32, sample: impl Fn(u32, u32) -> Vertex) {
        let start = self.vertices.len() as u32;
        for y in 0..=h {
            for x in 0..=w {
                self.vertices.push(sample(x, y));
                if x < w && y < h {
                    let i = start + y * (w + 1) + x;
                    let j = i + w + 1;
                    self.indices.extend([i, i + 1, j, j, i + 1, j + 1]);
                }
            }
        }
    }
}

pub fn ground() -> Mesh {
    let mut mesh = Mesh::default();
    mesh.patch(1, 1, |x, y| {
        let (u, v) = (x as f32, 1. - y as f32);
        Vertex {
            position: [u - 0.5, 0., v - 0.5],
            uv: [u, v],
            normal: Vec3::Y.to_array(),
            tangent: [1., 0., 0., -1.],
            color: [255; 4],
        }
    });
    mesh
}

/// A small geometric bevel catches highlights without rounding the flat faces.
pub fn cube() -> Mesh {
    const R: f32 = 0.018;
    const INNER: f32 = 0.5 - R;
    const STEPS: u32 = 5;
    const SIDE: u32 = 2 * STEPS + 1;
    // Concentrate subdivisions along the two bevels. Keep only one quad in the middle.
    let axis = |i: u32| {
        let t = i.min(SIDE - i) as f32 / STEPS as f32;
        let sign = if i <= STEPS { -1. } else { 1. };
        sign * (0.5 - R * t)
    };

    let mut mesh = Mesh::default();
    for n in [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ] {
        let u = if n.y != 0. { Vec3::X } else { Vec3::Y.cross(n) };
        let v = n.cross(u);
        mesh.patch(SIDE, SIDE, |i, j| {
            let (x, y) = (axis(i), axis(j));
            let p = n * 0.5 + u * x + v * y;
            let inner = p.clamp(Vec3::splat(-INNER), Vec3::splat(INNER));
            let normal = (p - inner).normalize();
            let tangent = (u - normal * u.dot(normal)).normalize();
            Vertex {
                position: (inner + R * normal).to_array(),
                normal: normal.to_array(),
                uv: [x + 0.5, 0.5 - y],
                tangent: tangent.extend(-1.).to_array(),
                color: [255; 4],
            }
        });
    }
    mesh
}

pub fn sphere() -> Mesh {
    const W: u32 = 96;
    const H: u32 = 64;
    let mut mesh = Mesh::default();
    for y in 0..=H {
        let v = y as f32 / H as f32;
        let (mut radius, height) = (v * std::f32::consts::PI).sin_cos();
        if y == 0 || y == H {
            radius = 0.;
        }
        for x in 0..=W {
            // Use exactly the same position at the seam, but distinct UVs.
            let (sin, cos) = (std::f32::consts::TAU * (x % W) as f32 / W as f32).sin_cos();
            let n = Vec3::new(radius * sin, height, radius * cos);
            mesh.vertices.push(Vertex {
                position: (n * 0.5).to_array(),
                normal: n.to_array(),
                uv: [x as f32 / W as f32, v],
                tangent: [cos, 0., -sin, -1.],
                color: [255; 4],
            });
            if x < W && y < H {
                let i = y * (W + 1) + x;
                let j = i + W + 1;
                if y > 0 {
                    mesh.indices.extend([i, j, i + 1]);
                }
                if y + 1 < H {
                    mesh.indices.extend([i + 1, j, j + 1]);
                }
            }
        }
    }
    mesh
}

/// Center a group as one object, place its base at y=0 and give it unit height.
/// Call explicitly for previews. Loaded geometry otherwise stays in glTF meters.
pub fn fit(meshes: &mut [Mesh]) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for vertex in meshes.iter().flat_map(|m| &m.vertices) {
        let p = Vec3::from(vertex.position);
        min = min.min(p);
        max = max.max(p);
    }
    let size = max - min;
    let scale = if size.y > 0. {
        size.y
    } else {
        size.max_element()
    };
    if scale > 0. {
        let origin = min + size * Vec3::new(0.5, 0., 0.5);
        for mesh in meshes {
            // Preview fitting invalidates model-space tile bounds.
            mesh.terrain = None;
            mesh.material.thickness /= scale;
            for vertex in &mut mesh.vertices {
                vertex.position = ((Vec3::from(vertex.position) - origin) / scale).to_array();
            }
        }
    }
}

type Resolver<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;

fn resource(uri: &str, external: Resolver<'_>) -> Result<Vec<u8>, String> {
    if uri.starts_with("data:") {
        let (_, data) = uri
            .split_once(";base64,")
            .ok_or("Expected base64 data URI")?;
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| e.to_string())
    } else {
        external(uri).ok_or_else(|| format!("Missing glTF resource {uri}"))
    }
}

// One texture holds separate AO, transmission and thickness, in that
// order. This keeps the forward pass within WebGPU's 16-texture limit.
fn pack_optics(
    ao: Option<RgbaImage>,
    tr: Option<RgbaImage>,
    th: Option<RgbaImage>,
    shared: bool,
) -> Result<RgbaImage, String> {
    let size = [&ao, &tr, &th]
        .into_iter()
        .flatten()
        .fold((1, 1), |(w, h), map| {
            (w.max(map.width()), h.max(map.height()))
        });
    // A wide strip and a tall strip can have an enormous combined footprint.
    if size.0.max(size.1) > wgpu::Limits::default().max_texture_dimension_2d {
        return Err("Unsupported optical map dimensions".into());
    }
    let fit = |img: RgbaImage| {
        if img.dimensions() == size {
            img
        } else {
            image::imageops::resize(&img, size.0, size.1, image::imageops::FilterType::Triangle)
        }
    };
    let mut packed = ao
        .map(fit)
        .unwrap_or_else(|| RgbaImage::from_pixel(size.0, size.1, image::Rgba([255; 4])));
    let transmission = tr.map(fit);
    let thickness = th.map(fit);
    let green = if shared { &transmission } else { &thickness };
    for (x, y, p) in packed.enumerate_pixels_mut() {
        p[1] = transmission.as_ref().map_or(255, |m| m[(x, y)][0]);
        p[2] = green.as_ref().map_or(255, |m| m[(x, y)][1]);
        p[3] = 255;
    }
    Ok(packed)
}

// The alpha channels in glTF ORM and auxiliary data are unused. Pack the
// two varnish maps there, leaving every previously bound channel intact.
// A missing map multiplies by one, irrespective of any source-file alpha.
fn pack_coat(
    base: &mut Option<RgbaImage>,
    map: Option<&RgbaImage>,
    channel: usize,
) -> Result<(), String> {
    let Some(coat) = map else {
        if let Some(data) = base {
            for px in data.pixels_mut() {
                px[3] = 255;
            }
        }
        return Ok(());
    };
    let (mut w, mut h) = coat.dimensions();
    if let Some(data) = base {
        w = w.max(data.width());
        h = h.max(data.height());
    }
    if w.max(h) > wgpu::Limits::default().max_texture_dimension_2d {
        return Err("Unsupported clearcoat dimensions".into());
    }
    let resize = |image: &RgbaImage| {
        image::imageops::resize(image, w, h, image::imageops::FilterType::Triangle)
    };
    let data = base.get_or_insert_with(|| RgbaImage::from_pixel(w, h, image::Rgba([255; 4])));
    if data.dimensions() != (w, h) {
        *data = resize(data);
    }
    let resized;
    let coat = if coat.dimensions() == (w, h) {
        coat
    } else {
        resized = resize(coat);
        &resized
    };
    for (dst, src) in data.pixels_mut().zip(coat.pixels()) {
        dst[3] = src[channel];
    }
    Ok(())
}

struct Encoded<'a> {
    index: usize,
    bytes: std::borrow::Cow<'a, [u8]>,
}

impl Encoded<'_> {
    fn decode(&self) -> Result<RgbaImage, String> {
        image::load_from_memory(&self.bytes)
            .map(|im| im.into_rgba8())
            .map_err(|e| format!("glTF texture {}: {e}", self.index))
    }
}

// Resolve sidecars on the caller. Only the independent, compressed image
// slices go to helpers. No worker touches wgpu, the resolver or scene state.
fn decode_maps(maps: [Option<Encoded<'_>>; 3]) -> Result<[Option<RgbaImage>; 3], String> {
    #[cfg(target_os = "macos")]
    let _decode = crate::load::decode(maps.iter().flatten().count());
    let decode = |i: usize| maps[i].as_ref().map(Encoded::decode).transpose();
    #[cfg(not(target_arch = "wasm32"))]
    {
        // At most two short-lived helpers per material. Keep one large
        // image on this thread. Small textures do not pay thread startup.
        let large = maps
            .each_ref()
            .map(|m| m.as_ref().is_some_and(|e| e.bytes.len() >= 64 * 1024));
        if large.iter().filter(|&&b| b).count() >= 2 {
            return std::thread::scope(|scope| {
                let local = large.iter().rposition(|&b| b);
                let mut jobs = Vec::with_capacity(2);
                let mut results = [Ok(None), Ok(None), Ok(None)];
                for (i, &big) in large.iter().enumerate() {
                    if big
                        && Some(i) != local
                        && let Ok(job) =
                            std::thread::Builder::new().spawn_scoped(scope, move || decode(i))
                    {
                        jobs.push((i, job));
                    } else {
                        // Also covers a failed thread allocation.
                        results[i] = decode(i);
                    }
                }
                for (i, job) in jobs {
                    results[i] = job
                        .join()
                        .unwrap_or_else(|_| Err("Image decoder failed".into()));
                }
                let [normal, mr, base] = results;
                Ok([normal?, mr?, base?])
            });
        }
    }
    Ok([decode(0)?, decode(1)?, decode(2)?])
}

fn material(
    document: &gltf::Document,
    mat: gltf::Material<'_>,
    buffers: &[Vec<u8>],
    external: Resolver<'_>,
    charts: &mut BTreeMap<usize, Arc<[u8]>>,
) -> Result<Material, String> {
    let pbr = mat.pbr_metallic_roughness();
    let source = |texture: gltf::Texture<'_>| -> Result<Encoded<'_>, String> {
        use std::borrow::Cow;
        let bytes = match texture.source().source() {
            gltf::image::Source::View { view, .. } => {
                let start = view.offset();
                let end = start
                    .checked_add(view.length())
                    .ok_or("Invalid image size")?;
                Cow::Borrowed(
                    buffers[view.buffer().index()]
                        .get(start..end)
                        .ok_or("Truncated glTF image")?,
                )
            }
            gltf::image::Source::Uri { uri, .. } => Cow::Owned(resource(uri, external)?),
        };
        Ok(Encoded {
            index: texture.index(),
            bytes,
        })
    };
    let map = |texture: gltf::Texture<'_>| -> Result<RgbaImage, String> {
        let data = source(texture)?;
        #[cfg(target_os = "macos")]
        let _decode = crate::load::decode(1);
        data.decode()
    };
    let mr = pbr.metallic_roughness_texture();
    let [normal_map, mut mr_map, base_map] = decode_maps([
        mat.normal_texture()
            .map(|t| source(t.texture()))
            .transpose()?,
        mr.as_ref().map(|t| source(t.texture())).transpose()?,
        pbr.base_color_texture()
            .map(|t| source(t.texture()))
            .transpose()?,
    ])?;
    let transmission = mat.transmission();
    let volume = mat.volume();
    let tr = transmission.as_ref().and_then(|t| t.transmission_texture());
    let th = volume.as_ref().and_then(|t| t.thickness_texture());
    let absorption = volume.as_ref().map_or([0.; 3], |v| {
        let distance = v.attenuation_distance().max(1e-6);
        v.attenuation_color()
            .map(|c| -c.clamp(1e-7, 1.).ln() / distance)
    });
    // glTF often stores occlusion, roughness and metalness together.
    // Decode the image once and keep occlusion in the unused red channel.
    let mut ao_map = None;
    let mut packed_ao = false;
    if let Some(info) = mat.occlusion_texture() {
        packed_ao = mr
            .as_ref()
            .is_some_and(|t| t.texture().source().index() == info.texture().source().index());
        let img = if packed_ao {
            mr_map.as_mut().ok_or("Missing packed map")?
        } else {
            ao_map.insert(map(info.texture())?)
        };
        let strength = info.strength();
        if strength != 1. {
            for p in img.pixels_mut() {
                p[0] = (255. - (255. - p[0] as f32) * strength).round() as u8;
            }
        }
    }
    let mapped_optics = tr.is_some() || th.is_some();
    if mapped_optics {
        let shared = tr
            .as_ref()
            .zip(th.as_ref())
            .is_some_and(|(a, b)| a.texture().source().index() == b.texture().source().index());
        ao_map = Some(pack_optics(
            ao_map,
            tr.map(|t| map(t.texture())).transpose()?,
            th.filter(|_| !shared)
                .map(|t| map(t.texture()))
                .transpose()?,
            shared,
        )?);
    }
    let clearcoat = mat.extension_value("KHR_materials_clearcoat");
    let factor = |name: &str| {
        clearcoat
            .and_then(|value| value.get(name))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.)
            .clamp(0., 1.) as f32
    };
    let coat = [
        factor("clearcoatFactor"),
        factor("clearcoatRoughnessFactor"),
    ];
    // gltf-rs exposes these extensions through an untyped JSON map.
    // Validate both their texture indices and the single shared UV set.
    let mut extension_uv = None;
    let mut info = |ext: Option<&gltf::json::Value>,
                    name: &str|
     -> Result<Option<gltf::Texture<'_>>, String> {
        let Some(value) = ext.and_then(|ext| ext.get(name)) else {
            return Ok(None);
        };
        let index = value
            .get("index")
            .and_then(|v| v.as_u64())
            .and_then(|i| usize::try_from(i).ok())
            .ok_or_else(|| format!("Invalid {name} index"))?;
        let set = match value.get("texCoord") {
            None => 0,
            Some(uv) => uv
                .as_u64()
                .and_then(|i| u32::try_from(i).ok())
                .ok_or_else(|| format!("Invalid {name} texCoord"))?,
        };
        if extension_uv.is_some_and(|other| other != set) {
            return Err("Multiple UV sets on one glTF material are unsupported".into());
        }
        extension_uv = Some(set);
        document
            .textures()
            .nth(index)
            .map(Some)
            .ok_or_else(|| format!("Missing {name} texture {index}"))
    };
    if coat[0] > 0. {
        let strength = info(clearcoat, "clearcoatTexture")?;
        let roughness = info(clearcoat, "clearcoatRoughnessTexture")?;
        let shared = strength
            .as_ref()
            .zip(roughness.as_ref())
            .is_some_and(|(s, r)| s.source().index() == r.source().index());
        let red = strength.map(map).transpose()?;
        let green = roughness.filter(|_| !shared).map(map).transpose()?;
        pack_coat(&mut mr_map, red.as_ref(), 0)?;
        pack_coat(
            &mut ao_map,
            if shared { red.as_ref() } else { green.as_ref() },
            1,
        )?;
    }
    let ext = mat.extension_value(diffuse::NAME);
    let emissive = mat
        .emissive_factor()
        .map(|v| v * mat.emissive_strength().unwrap_or(1.));
    let (mut diffuse_transmission, diffuse_transmission_color) = ext
        .map(diffuse::factors)
        .transpose()
        .map_err(|field| format!("Invalid {}{field}", diffuse::NAME))?
        .unwrap_or((0., [1.; 3]));
    // These layers share storage with diffuse transmission. Q03 reports
    // the fallback for optional use and rejects required extensions.
    if coat[0] > 0. || emissive.iter().any(|&c| c > 0.) {
        diffuse_transmission = 0.;
    }
    let diffuse_transmission_map = if diffuse_transmission > 0. {
        let color = info(ext, "diffuseTransmissionColorTexture")?;
        let amount = info(ext, "diffuseTransmissionTexture")?;
        match (color, amount) {
            (Some(rgb), Some(a)) if rgb.source().index() == a.source().index() => Some(map(rgb)?),
            (rgb, a) => diffuse::pack(rgb.map(map).transpose()?, a.map(map).transpose()?)?,
        }
    } else {
        None
    };
    let lightmap = if let Some(ext) = mat.extension_value(lightmap::NAME) {
        let (index, anchor, range) =
            lightmap::settings(ext).map_err(|k| format!("Invalid LUMA_lightmap/{k}"))?;
        if mat.emissive_texture().is_some()
            || emissive != [0.; 3]
            || diffuse_transmission > 0.
            || mat.alpha_mode() != gltf::material::AlphaMode::Opaque
            || transmission
                .as_ref()
                .is_some_and(|t| t.transmission_factor() > 0.)
        {
            return Err("LUMA_lightmap requires non-emissive opaque surfaces".into());
        }
        let image = match charts.entry(index) {
            Entry::Occupied(entry) => entry.get().clone(),
            Entry::Vacant(entry) => {
                let texture = document
                    .textures()
                    .nth(index)
                    .ok_or("Invalid LUMA_lightmap texture")?;
                let data = source(texture)?;
                entry.insert(data.bytes.into_owned().into()).clone()
            }
        };
        Some(Box::new(lightmap::Lightmap {
            anchor,
            range,
            image,
            uv: Vec::new(),
        }))
    } else {
        None
    };
    Ok(Material {
        lightmap,
        color: pbr.base_color_factor(),
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        emissive,
        coat,
        extension_uv,
        double_sided: mat.double_sided(),
        base_map,
        mr_map,
        normal_map,
        normal_scale: mat.normal_texture().map_or(0., |t| t.scale()),
        diffuse_transmission,
        diffuse_transmission_color,
        diffuse_transmission_map,
        transmission: transmission.map_or(0., |t| t.transmission_factor().clamp(0., 1.)),
        ior: mat.ior().unwrap_or(1.5),
        thickness: volume.map_or(0., |v| v.thickness_factor().max(0.)),
        absorption,
        mapped_optics,
        emissive_map: mat
            .emissive_texture()
            .filter(|_| diffuse_transmission == 0.)
            .map(|t| map(t.texture()))
            .transpose()?,
        ao_map,
        packed_ao,
        alpha_cutoff: match mat.alpha_mode() {
            gltf::material::AlphaMode::Opaque => -1.,
            gltf::material::AlphaMode::Mask => mat.alpha_cutoff().unwrap_or(0.5),
            gltf::material::AlphaMode::Blend => -2.,
        },
    })
}

/// Load a glTF/GLB scene. The caller resolves sidecar URIs relative to its asset root.
/// Group primitives sharing a material and a skin (or no skin).
pub fn load(bytes: &[u8], external: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Vec<Mesh>, String> {
    load_document(
        &mut gltf::Gltf::from_slice(bytes).map_err(|e| e.to_string())?,
        external,
    )
}

pub fn load_document(
    scene: &mut gltf::Gltf,
    external: impl Fn(&str) -> Option<Vec<u8>>,
) -> Result<Vec<Mesh>, String> {
    let gltf::Gltf { document, blob } = scene;
    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or("glTF document has no scene")?;
    let mut buffers = Vec::new();
    for buffer in document.buffers() {
        let data = match buffer.source() {
            gltf::buffer::Source::Bin => blob.take().ok_or("Missing GLB binary chunk")?,
            gltf::buffer::Source::Uri(uri) => resource(uri, &external)?,
        };
        if data.len() < buffer.length() {
            return Err(format!("Truncated glTF buffer {}", buffer.index()));
        }
        buffers.push(data);
    }
    for view in document.views() {
        let bytes = buffers[view.buffer().index()].len();
        if view
            .offset()
            .checked_add(view.length())
            .is_none_or(|end| end > bytes)
        {
            return Err(format!("Truncated glTF buffer view {}", view.index()));
        }
    }
    for accessor in document.accessors() {
        if accessor.count() == 0 || accessor.sparse().is_some_and(|s| s.count() == 0) {
            return Err(format!("Invalid empty glTF accessor {}", accessor.index()));
        }
        if let Some(view) = accessor.view() {
            let stride = view.stride().unwrap_or(accessor.size());
            let end = (accessor.count() - 1)
                .checked_mul(stride)
                .and_then(|n| n.checked_add(accessor.offset()))
                .and_then(|n| n.checked_add(accessor.size()));
            if stride < accessor.size() || end.is_none_or(|n| n > view.length()) {
                return Err(format!("Invalid glTF accessor {}", accessor.index()));
            }
        }
    }

    let mut batches = BTreeMap::new();
    let mut charts = BTreeMap::new();
    let mut rigs = BTreeMap::new();
    let mut lake = None;
    let mut river = None;
    let mut sea = None;
    let mut pending: Vec<_> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    let mut visited = vec![false; document.nodes().len()];
    while let Some((node, parent)) = pending.pop() {
        if std::mem::replace(&mut visited[node.index()], true) {
            return Err("Repeated node in glTF scene graph".into());
        }
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        let skin = node.skin();
        if skin.is_some()
            && (node.mesh().is_none()
                || ["LUMA_terrain", "LUMA_river", "LUMA_sea", "LUMA_ocean"]
                    .iter()
                    .any(|tag| node.extension_value(tag).is_some()))
        {
            return Err("Expected a regular triangle mesh on a glTF skin node".into());
        }
        let terrain = if let Some(tag) = node.extension_value("LUMA_terrain") {
            if world != Mat4::IDENTITY
                || node.mesh().is_none_or(|mesh| mesh.primitives().len() != 1)
                || ["LUMA_ocean", "LUMA_sea", "LUMA_river"]
                    .iter()
                    .any(|name| node.extension_value(name).is_some())
            {
                return Err("Expected one world-aligned LUMA_terrain primitive".into());
            }
            Some(
                tag.get("trianglesPerTile")
                    .and_then(|n| n.as_u64())
                    .and_then(|n| u32::try_from(n).ok())
                    .and_then(|n| n.checked_mul(3))
                    .filter(|&n| n > 0)
                    .ok_or("Invalid LUMA_terrain trianglesPerTile")?,
            )
        } else {
            None
        };
        if let Some(tag) = node.extension_value("LUMA_ocean") {
            if sea.is_some()
                || !tag.is_object()
                || world != Mat4::IDENTITY
                || node.mesh().is_some()
                || node.children().next().is_some()
                || node.extension_value("LUMA_river").is_some()
                || node.extension_value("LUMA_sea").is_some()
            {
                return Err("Expected one empty, world-aligned LUMA_ocean node".into());
            }
            let heading = match tag.get("windHeading") {
                None => -0.48,
                Some(v) => {
                    v.as_f64()
                        .filter(|value| value.is_finite() && value.abs() <= std::f64::consts::TAU)
                        .ok_or("Invalid ocean wind heading in radians")? as f32
                }
            };
            sea = Some(std::sync::Arc::new(crate::renderer::sea::Domain::Open {
                heading,
            }));
            continue;
        }
        if let Some(tag) = node.extension_value("LUMA_sea") {
            if sea.is_some()
                || !tag.is_object()
                || world != Mat4::IDENTITY
                || node.extension_value("LUMA_river").is_some()
                || node.children().next().is_some()
            {
                return Err("Expected one LUMA_sea grid in world coordinates".into());
            }
            let mesh = node.mesh().ok_or("Missing LUMA_sea grid")?;
            let mut parts = mesh.primitives();
            let prim = parts.next().ok_or("Empty LUMA_sea grid")?;
            let pos = prim
                .get(&gltf::Semantic::Positions)
                .ok_or("Missing seabed positions")?;
            if parts.next().is_some()
                || prim.mode() != gltf::mesh::Mode::Points
                || prim.indices().is_some()
                || pos.dimensions() != gltf::accessor::Dimensions::Vec3
                || pos.data_type() != gltf::accessor::DataType::F32
                || pos.normalized()
            {
                return Err("Expected one non-indexed float3 LUMA_sea point grid".into());
            }
            let points = prim
                .reader(|b| Some(&buffers[b.index()]))
                .read_positions()
                .ok_or("Invalid LUMA_sea grid")?;
            sea = Some(std::sync::Arc::new(crate::renderer::sea::Domain::Cove(
                crate::renderer::sea::bed(points)?,
            )));
            continue;
        }
        pending.extend(node.children().map(|n| (n, world)));
        // glTF 2.0 §3.7.3.2: the mesh node transform affects its children, but
        // the skinned vertices themselves are positioned by the joints alone.
        let world = if skin.is_some() {
            Mat4::IDENTITY
        } else {
            world
        };
        if world.determinant() == 0. {
            continue;
        }
        if let Some(profile) = node.extension_value("LUMA_river") {
            if river.is_some() || world != Mat4::IDENTITY {
                return Err("Expected one LUMA_river mesh in model coordinates".into());
            }
            let positive = |key: &str| {
                profile
                    .get(key)
                    .and_then(|v| v.as_f64())
                    .map(|n| n as f32)
                    .filter(|v| v.is_finite() && *v > 0.0001)
                    .ok_or_else(|| format!("Invalid LUMA_river {key}"))
            };
            let rise = positive("rise")?;
            let run = positive("run")?;
            let src = node.mesh().ok_or("Missing LUMA_river mesh")?;
            let mut surface = Mesh::default();
            for prim in src.primitives() {
                validate_river_primitive(&prim)?;
                // The velocity field always uses set zero, even if an ordinary
                // glTF viewer's fallback material samples another UV set.
                append(&mut surface, prim, &buffers, world, Some(0))?;
            }
            if surface.indices.is_empty()
                || surface.vertices.iter().any(|v| {
                    let [_, y, z] = v.position;
                    let t = (-z / run).clamp(0., 1.);
                    !Vec3::from(v.position).is_finite()
                        || !Vec2::from(v.uv).is_finite()
                        || (y - rise * t * t * (3. - 2. * t)).abs() > 0.002
                })
            {
                return Err("Invalid LUMA_river height profile or velocity".into());
            }
            river = Some(Box::new(RiverMesh {
                vertices: surface.vertices,
                indices: surface.indices,
                rise,
                run,
            }));
            continue;
        }
        let Some(src) = node.mesh() else {
            if node.name() == Some("LumaLake") {
                if lake.is_some() {
                    return Err("Only one LumaLake node per model is supported".into());
                }
                lake = Some(Box::new(world));
            }
            continue;
        };
        let skin_index = skin.as_ref().map(gltf::Skin::index);
        let rig = if let Some(skin) = skin {
            Some(match rigs.entry(skin.index()) {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    e.insert(Arc::new(Rig::load(document, &scene, skin, &buffers)?))
                }
            })
        } else {
            None
        };
        for prim in src.primitives() {
            if prim.mode() != gltf::mesh::Mode::Triangles {
                return Err(format!("Unsupported glTF primitive {:?}", prim.mode()));
            }
            let mat = prim.material();
            // Node transforms are baked into vertices. Preserve the matching
            // thickness scale for glass, even when two nodes share a material.
            let scale = if mat.volume().is_some_and(|v| v.thickness_factor() > 0.) {
                world.determinant().abs().cbrt()
            } else {
                1.
            };
            let batch = match batches.entry((mat.index(), scale.to_bits(), skin_index)) {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    let name = mat.name().map(Arc::<str>::from);
                    let mut material = material(document, mat, &buffers, &external, &mut charts)?;
                    if material.lightmap.is_some() && (rig.is_some() || terrain.is_some()) {
                        return Err("LUMA_lightmap requires rigid geometry".into());
                    }
                    material.thickness *= scale;
                    e.insert(Mesh {
                        vehicle_surface: VehicleSurface::classify(
                            name.as_deref(),
                            material.transmission,
                            material.alpha_cutoff,
                            material.emissive != [0.; 3],
                        ),
                        emissive_name: if material.emissive != [0.; 3] {
                            name
                        } else {
                            None
                        },
                        material,
                        skin: rig.as_ref().map(|rig| {
                            Box::new(Skin {
                                rig: Arc::clone(rig),
                                weights: Vec::new(),
                            })
                        }),
                        ..Mesh::default()
                    })
                }
            };
            // A tile describes contiguous spans of one primitive. Never append
            // another node to that stream, even if its material is identical.
            if batch.terrain.is_some() || (terrain.is_some() && !batch.indices.is_empty()) {
                return Err("LUMA_terrain needs its own material batch".into());
            }
            if let Some(stride) = terrain {
                let count = prim
                    .indices()
                    .ok_or("LUMA_terrain requires indices")?
                    .count();
                if batch.material.alpha_cutoff != -1.
                    || batch.material.transmission != 0.
                    || count > u32::MAX as usize
                    || !count.is_multiple_of(stride as usize)
                {
                    return Err("Expected opaque, complete LUMA_terrain tiles".into());
                }
                validate_triangle_accessors(&prim, "LUMA_terrain")?;
                for (semantic, a) in prim.attributes() {
                    use gltf::accessor::{DataType as D, Dimensions};
                    if matches!(semantic, gltf::Semantic::TexCoords(_))
                        && (a.dimensions() != Dimensions::Vec2
                            || !matches!(
                                (a.data_type(), a.normalized()),
                                (D::F32, false) | (D::U8 | D::U16, true)
                            ))
                    {
                        return Err("Invalid LUMA_terrain texcoord accessor".into());
                    }
                }
            }
            let set = material_uv_set(&batch.material, prim.material())?;
            let start = batch.indices.len();
            append(batch, prim, &buffers, world, set)?;
            if let Some(stride) = terrain {
                batch.terrain = Some(crate::renderer::terrain_tiles::Tiles::new(batch, stride)?);
            } else if skin_index.is_none() && batch.indices.len() > start {
                let end =
                    u32::try_from(batch.indices.len()).map_err(|_| "Too many glTF indices")?;
                let name = node
                    .name()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| src.name().filter(|s| !s.trim().is_empty()))
                    .map_or_else(|| format!("#{}", node.index()), str::to_owned);
                batch.parts.push(crate::picking::Part::new(
                    node.index() as u32,
                    name,
                    start as u32..end,
                ));
            }
        }
    }
    if batches.is_empty() {
        return Err("glTF scene has no visible mesh".into());
    }
    let mut meshes: Vec<_> = batches.into_values().collect();
    if [river.is_some(), lake.is_some(), sea.is_some()]
        .into_iter()
        .filter(|v| *v)
        .count()
        > 1
    {
        return Err("Use only one water surface per model".into());
    }
    meshes[0].sea = sea;
    meshes[0].river = river;
    meshes[0].lake = lake;
    Ok(meshes)
}

fn validate_river_primitive(prim: &gltf::Primitive<'_>) -> Result<(), String> {
    use gltf::{
        Semantic,
        accessor::{DataType, Dimensions},
    };
    // The glTF reader assumes compatible attribute shapes and index types.
    // Velocities in metres/second can be negative or greater than one.
    let floats = |a: gltf::Accessor<'_>, shape| {
        a.data_type() == DataType::F32 && !a.normalized() && a.dimensions() == shape
    };
    if prim.mode() != gltf::mesh::Mode::Triangles
        || !prim
            .get(&Semantic::TexCoords(0))
            .is_some_and(|a| floats(a, Dimensions::Vec2))
        || prim.get(&Semantic::Colors(0)).is_none()
    {
        return Err(
            "LUMA_river needs triangles, float2 velocity in TEXCOORD_0 and foam in COLOR_0".into(),
        );
    }
    validate_triangle_accessors(prim, "LUMA_river")
}

fn validate_triangle_accessors(prim: &gltf::Primitive<'_>, tag: &str) -> Result<(), String> {
    use gltf::{
        Semantic,
        accessor::{DataType, Dimensions},
    };
    let floats = |a: gltf::Accessor<'_>, shape| {
        a.data_type() == DataType::F32 && !a.normalized() && a.dimensions() == shape
    };
    if !prim
        .get(&Semantic::Positions)
        .is_some_and(|a| floats(a, Dimensions::Vec3))
        || prim
            .get(&Semantic::Normals)
            .is_some_and(|a| !floats(a, Dimensions::Vec3))
        || prim
            .get(&Semantic::Tangents)
            .is_some_and(|a| !floats(a, Dimensions::Vec4))
        || prim.indices().is_some_and(|a| {
            a.dimensions() != Dimensions::Scalar
                || a.normalized()
                || !matches!(a.data_type(), DataType::U8 | DataType::U16 | DataType::U32)
        })
    {
        return Err(format!("Invalid {tag} geometry accessor"));
    }
    Ok(())
}

fn material_uv_set(material: &Material, mat: gltf::Material<'_>) -> Result<Option<u32>, String> {
    let pbr = mat.pbr_metallic_roughness();
    let mut sets = [
        material.extension_uv,
        pbr.base_color_texture().map(|t| t.tex_coord()),
        pbr.metallic_roughness_texture().map(|t| t.tex_coord()),
        mat.normal_texture().map(|t| t.tex_coord()),
        mat.emissive_texture()
            .filter(|_| material.emissive_map.is_some())
            .map(|t| t.tex_coord()),
        mat.occlusion_texture().map(|t| t.tex_coord()),
        mat.transmission()
            .and_then(|t| t.transmission_texture())
            .map(|t| t.tex_coord()),
        mat.volume()
            .and_then(|v| v.thickness_texture())
            .map(|t| t.tex_coord()),
    ]
    .into_iter()
    .flatten();
    let set = sets.next();
    if sets.any(|other| Some(other) != set) {
        return Err("Multiple UV sets on one glTF material are unsupported".into());
    }
    Ok(set)
}

fn append(
    mesh: &mut Mesh,
    prim: gltf::Primitive<'_>,
    buffers: &[Vec<u8>],
    world: Mat4,
    set: Option<u32>,
) -> Result<(), String> {
    if mesh.skin.is_some() {
        validate_triangle_accessors(&prim, "skinned glTF")?;
    }
    let reader = prim.reader(|b| Some(&buffers[b.index()]));
    let mut uv = reader
        .read_tex_coords(set.unwrap_or(0))
        .map(|s| s.into_f32());
    if set.is_some() && uv.is_none() {
        return Err("Missing texture coordinates".into());
    }
    let mut normals = reader.read_normals();
    let mut tangents = reader.read_tangents();
    let mut colors = if let Some(attr) = prim.get(&gltf::Semantic::Colors(0)) {
        use gltf::accessor::{DataType, Dimensions};
        // gltf's reader assumes a valid combination and panics for other shapes.
        let valid = match attr.data_type() {
            DataType::U8 | DataType::U16 => attr.normalized(),
            DataType::F32 => !attr.normalized(),
            _ => false,
        };
        if !valid || !matches!(attr.dimensions(), Dimensions::Vec3 | Dimensions::Vec4) {
            return Err("Invalid glTF COLOR_0 format".into());
        }
        Some(
            reader
                .read_colors(0)
                .ok_or("Missing glTF COLOR_0 data")?
                .into_rgba_f32(),
        )
    } else {
        None
    };
    let positions = reader
        .read_positions()
        .ok_or("Missing glTF vertex positions")?;
    if prim.attributes().any(|(_, a)| a.count() != positions.len()) {
        return Err("Inconsistent glTF attribute counts".into());
    }

    if let Some(chart) = &mut mesh.material.lightmap {
        if normals.is_none() || set == Some(1) {
            return Err("LUMA_lightmap needs NORMAL and a dedicated TEXCOORD_1".into());
        }
        chart.append(&prim, buffers, positions.len())?;
    }
    let basis = Mat3::from_mat4(world);
    let normal_world = basis.inverse().transpose();
    let parity = basis.determinant().signum();
    let mut vertices = Vec::with_capacity(positions.len());
    for point in positions {
        let position = world.transform_point3(Vec3::from(point));
        let normal = normals
            .as_mut()
            .and_then(Iterator::next)
            .map(|n| (normal_world * Vec3::from(n)).normalize_or(Vec3::Y))
            .unwrap_or_default();
        let tangent = tangents
            .as_mut()
            .and_then(Iterator::next)
            .map(|t| {
                let dir = (basis * Vec4::from(t).truncate()).normalize_or_zero();
                dir.extend(t[3] * parity)
            })
            .unwrap_or_default();
        vertices.push(Vertex {
            position: position.to_array(),
            normal: normal.to_array(),
            uv: uv.as_mut().and_then(Iterator::next).unwrap_or_default(),
            tangent: tangent.to_array(),
            color: match &mut colors {
                Some(colors) => colors
                    .next()
                    .ok_or("Truncated glTF COLOR_0")?
                    .map(|v| (v * 255.).round() as u8),
                None => [255; 4],
            },
        });
    }
    let mut indices: Vec<u32> = match reader.read_indices() {
        Some(i) => i.into_u32().collect(),
        None if prim.indices().is_none() => (0..vertices.len() as u32).collect(),
        None => return Err("Invalid glTF indices".into()),
    };
    if !indices.len().is_multiple_of(3) || indices.iter().any(|&i| i as usize >= vertices.len()) {
        return Err("Invalid glTF triangle indices".into());
    }
    if parity < 0. {
        for tri in indices.chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
    }

    if let Some(skin) = mesh.skin.as_mut() {
        // Flat shading expands each indexed triangle into independent vertices.
        // Its joint attributes must follow the same permutation as positions.
        skin.append(&prim, buffers, normals.is_none().then_some(&indices))?;
    }

    if normals.is_none() {
        // The glTF default is flat shading. Don't share vertices across hard edges.
        vertices = indices.iter().map(|&i| vertices[i as usize]).collect();
        indices = (0..vertices.len() as u32).collect();
        for tri in vertices.chunks_exact_mut(3) {
            let a = Vec3::from(tri[0].position);
            let b = Vec3::from(tri[1].position);
            let c = Vec3::from(tri[2].position);
            let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
            for v in tri {
                v.normal = normal.to_array();
            }
        }
    }
    if tangents.is_none() || normals.is_none() {
        generate_tangents(&mut vertices, &indices);
    }
    let offset = mesh.vertices.len() as u32;
    mesh.vertices.extend(vertices);
    mesh.indices.extend(indices.into_iter().map(|i| i + offset));
    Ok(())
}

fn generate_tangents(vertices: &mut [Vertex], indices: &[u32]) {
    let mut basis = vec![(Vec3::ZERO, Vec3::ZERO); vertices.len()];
    for tri in indices.chunks_exact(3) {
        let a = vertices[tri[0] as usize];
        let b = vertices[tri[1] as usize];
        let c = vertices[tri[2] as usize];
        let d1 = Vec3::from(b.position) - Vec3::from(a.position);
        let d2 = Vec3::from(c.position) - Vec3::from(a.position);
        let u1 = Vec2::from(b.uv) - Vec2::from(a.uv);
        let u2 = Vec2::from(c.uv) - Vec2::from(a.uv);
        let det = u1.perp_dot(u2);
        if det.abs() <= 1e-12 {
            continue;
        }
        let t = (d1 * u2.y - d2 * u1.y) / det;
        let b = (d2 * u1.x - d1 * u2.x) / det;
        for &i in tri {
            basis[i as usize].0 += t;
            basis[i as usize].1 += b;
        }
    }
    for (v, (t, b)) in vertices.iter_mut().zip(basis) {
        let n = Vec3::from(v.normal).normalize_or(Vec3::Y);
        let tangent = (t - n * t.dot(n)).normalize_or(n.any_orthonormal_vector());
        let sign = if n.cross(tangent).dot(b) < 0. {
            -1.
        } else {
            1.
        };
        v.tangent = tangent.extend(sign).to_array();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_tag_describes_complete_index_runs_without_duplicating_vertices() {
        let mut bytes: Vec<_> = [
            0_f32, 0., 0., 1., 0., 0., 0., 0., 1., 1., 0., 1., 0., 1., 0., 0., 1., 0., 0., 1., 0.,
            0., 1., 0.,
        ]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
        bytes.extend([0, 2, 1, 1, 2, 3]);
        let doc = r#"{
            "asset":{"version":"2.0"}, "extensionsUsed":["LUMA_terrain"],
            "scenes":[{"nodes":[0,1]}],
            "nodes":[{"mesh":0,"extensions":{"LUMA_terrain":{"trianglesPerTile":1}}},
                     {"name":"LumaLake"}],
            "materials":[{"alphaMode":"OPAQUE"}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1},
                "indices":2,"material":0}]}],
            "buffers":[{"uri":"grid.bin","byteLength":102}],
            "bufferViews":[{"buffer":0,"byteLength":48},
                {"buffer":0,"byteOffset":48,"byteLength":48},
                {"buffer":0,"byteOffset":96,"byteLength":6}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":4,
                "type":"VEC3","min":[0,0,0],"max":[1,0,1]},
                {"bufferView":1,"componentType":5126,"count":4,"type":"VEC3"},
                {"bufferView":2,"componentType":5121,"count":6,"type":"SCALAR"}]
        }"#;
        let read = |s: &str| load(s.as_bytes(), |_| Some(bytes.clone()));
        let terrain = read(doc).unwrap();
        assert_eq!(terrain.len(), 1);
        assert!(terrain[0].terrain.is_some() && terrain[0].lake.is_some());
        assert_eq!(terrain[0].vertices.len(), 4);
        assert_eq!(terrain[0].indices, [0, 2, 1, 1, 2, 3]);
        let plain = read(&doc.replace("LUMA_terrain", "OTHER_extension")).unwrap();
        assert!(plain[0].terrain.is_none());
        assert_eq!(plain[0].indices, terrain[0].indices);
        for n in ["0", "-2", "1.5", "3", "4294967296", "null"] {
            assert!(read(&doc.replace("Tile\":1", &format!("Tile\":{n}"))).is_err());
        }
        assert!(read(&doc.replace("OPAQUE", "BLEND")).is_err());
        assert!(read(&doc.replace("\"indices\":2,", "")).is_err());
        assert!(read(&doc.replace("\"mesh\":0,", "")).is_err());
        assert!(read(&doc.replace("\"mesh\":0,", "\"mesh\":0,\"scale\":[2,1,1],")).is_err());
        assert!(read(&doc.replace("\"componentType\":5121", "\"componentType\":5120")).is_err());
        let shared = doc.replace("\"name\":\"LumaLake\"", "\"mesh\":0");
        assert!(read(&shared).is_err());
        assert!(read(&shared.replace("[0,1]", "[1,0]")).is_err());
    }

    #[test]
    fn lake_marker_bakes_parent_transform_once_and_ignores_unused_nodes() {
        let data: Vec<_> = [0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let doc = r#"{
            "asset":{"version":"2.0"}, "scenes":[{"nodes":[0]}],
            "nodes":[{"mesh":0,"translation":[5,1,-2],"children":[1]},
                {"name":"LumaLake","translation":[0,2,0],"scale":[7,1,4]},
                {"name":"LumaLake"}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
            "buffers":[{"uri":"tri.bin","byteLength":36}],
            "bufferViews":[{"buffer":0,"byteLength":36}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,
                "type":"VEC3","max":[1,1,0],"min":[0,0,0]}]
        }"#;
        let read = |s: &str| load(s.as_bytes(), |_| Some(data.clone()));
        let meshes = read(doc).unwrap();
        assert_eq!(meshes.len(), 1);
        let marker = meshes[0].lake.as_deref().unwrap();
        assert_eq!(marker.transform_point3(Vec3::ONE), Vec3::new(12., 4., 2.));
        let duplicate = doc.replace("\"children\":[1]", "\"children\":[1,2]");
        assert!(read(&duplicate).is_err());
    }

    // One bed and one ribbon. The fallback material deliberately uses UV1.
    fn river_glb(
        edit: impl FnOnce(&mut gltf::json::Value, &mut [u8]),
    ) -> Result<Vec<Mesh>, String> {
        let mut doc = gltf::json::deserialize::from_str(
            r#"{
            "asset":{"version":"2.0"}, "extensionsUsed":["LUMA_river"],
            "scenes":[{"nodes":[0,1]}],
            "nodes":[{"mesh":0,"translation":[0,-2,0]},
                     {"mesh":1,"extensions":{"LUMA_river":{"rise":2,"run":4}}},
                     {"mesh":1,"extensions":{"LUMA_river":{"rise":2,"run":4}}},
                     {"name":"LumaLake"}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]},
                      {"primitives":[{"material":0,"attributes":{"POSITION":0,
                        "TEXCOORD_0":1,"COLOR_0":2,"TEXCOORD_1":3}}]}],
            "materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0,"texCoord":1}}}],
            "textures":[{"source":0}], "images":[{"uri":"preview.png"}],
            "buffers":[{"byteLength":72}],
            "bufferViews":[{"buffer":0,"byteLength":36},
                {"buffer":0,"byteOffset":36,"byteLength":24},
                {"buffer":0,"byteOffset":60,"byteLength":12,"byteStride":4}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,
                "type":"VEC3","min":[0,0,-2],"max":[1,1,0]},
                {"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"},
                {"bufferView":2,"componentType":5121,"count":3,"type":"VEC4","normalized":true},
                {"bufferView":2,"componentType":5121,"count":3,"type":"VEC2","normalized":true}]
        }"#,
        )
        .unwrap();
        let mut data: Vec<_> = [
            0_f32, 0., 0., 1., 0., 0., 0., 1., -2., // positions
            -0.25, 1.5, 0., 0., 0.5, 2., // signed velocities
        ]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
        data.extend([10, 20, 30, 255, 0, 0, 0, 255, 255, 0, 0, 255]);
        edit(&mut doc, &mut data);
        let glb = gltf::Glb {
            header: gltf::binary::Header {
                magic: *b"glTF",
                version: 2,
                length: 0,
            },
            json: doc.to_string().into_bytes().into(),
            bin: Some(data.into()),
        };
        load(&glb.to_vec().unwrap(), |_| None)
    }

    #[test]
    fn river_preserves_signed_velocity_and_masks_outside_opaque_geometry() {
        let meshes = river_glb(|_, _| {}).unwrap();
        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].vertices.len(), 3);
        assert_eq!(meshes[0].vertices[0].position, [0., -2., 0.]);
        let river = meshes[0].river.as_deref().unwrap();
        assert_eq!((river.rise, river.run), (2., 4.));
        assert_eq!(river.indices, [0, 1, 2]);
        assert_eq!(river.vertices[2].position, [0., 1., -2.]);
        assert_eq!(river.vertices[0].uv, [-0.25, 1.5]);
        assert_eq!(river.vertices[0].color, [10, 20, 30, 255]);
    }

    #[test]
    fn river_rejects_duplicate_water_and_misplaced_surfaces() {
        // The second river and the lake are otherwise outside the active scene.
        for extra in [2, 3] {
            let result = river_glb(|doc, _| doc["scenes"][0]["nodes"] = vec![0, 1, extra].into());
            assert!(result.is_err(), "extra node {extra}");
        }
        let moved = river_glb(|doc, _| doc["nodes"][1]["translation"] = vec![0, 1, 0].into());
        assert!(moved.is_err());
    }

    #[test]
    fn river_rejects_invalid_profile_and_non_finite_flow() {
        for (key, value) in [("run", 0.), ("rise", -1.), ("rise", 1e64), ("run", 8.)] {
            let result =
                river_glb(|doc, _| doc["nodes"][1]["extensions"]["LUMA_river"][key] = value.into());
            assert!(result.is_err(), "{key} = {value}");
        }
        assert!(
            river_glb(|_, data| data[36..40].copy_from_slice(&f32::NAN.to_le_bytes())).is_err()
        );
    }

    #[test]
    fn river_rejects_incompatible_accessors_before_reading() {
        for key in ["TEXCOORD_0", "COLOR_0"] {
            let missing = river_glb(|doc, _| {
                let attrs = &mut doc["meshes"][1]["primitives"][0]["attributes"];
                attrs.as_object_mut().unwrap().remove(key);
            });
            assert!(missing.is_err(), "missing {key}");
        }
        assert!(river_glb(|doc, _| doc["accessors"][1]["componentType"] = 5125.into()).is_err());
        assert!(river_glb(|doc, _| doc["accessors"][1]["type"] = "SCALAR".into()).is_err());
        assert!(
            river_glb(|doc, _| doc["meshes"][1]["primitives"][0]["indices"] = 1.into()).is_err()
        );
    }

    // Two primitives in one material batch, only the first has vertex colors.
    fn tinted_triangles(kind: u32, channels: u32, normalized: bool) -> Result<Vec<Mesh>, String> {
        let mut bytes: Vec<_> = [0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        for v in [1_f32, 0.5, 0., 0.25, 0., 0., 1., 1., 0., 1., 0., 0.] {
            match kind {
                5121 => bytes.push((v * 255.).round() as u8),
                5123 => bytes.extend(((v * 65535.).round() as u16).to_le_bytes()),
                _ => bytes.extend(v.to_le_bytes()),
            }
        }
        let total = bytes.len();
        let len = total - 36;
        let stride = len / 3;
        let doc = format!(
            r#"{{
                "asset":{{"version":"2.0"}}, "scenes":[{{"nodes":[0]}}], "nodes":[{{"mesh":0}}],
                "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"COLOR_0":1}}}},
                                          {{"attributes":{{"POSITION":0}}}}]}}],
                "buffers":[{{"uri":"tri.bin","byteLength":{total}}}],
                "bufferViews":[{{"buffer":0,"byteLength":36}},
                    {{"buffer":0,"byteOffset":36,"byteLength":{len},"byteStride":{stride}}}],
                "accessors":[{{"bufferView":0,"componentType":5126,"count":3,
                    "type":"VEC3","max":[1,1,0],"min":[0,0,0]}},
                    {{"bufferView":1,"componentType":{kind},"count":3,
                    "type":"VEC{channels}","normalized":{normalized}}}]
            }}"#
        );
        load(doc.as_bytes(), |_| Some(bytes.clone()))
    }

    #[test]
    fn grouped_decoder_keeps_slots_and_reports_bad_texture_indices() {
        let image = |index: usize| {
            let img = RgbaImage::from_pixel(2, 2, image::Rgba([index as u8; 4]));
            let mut bytes = std::io::Cursor::new(Vec::new());
            img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
            // Exercise the worker path without allocating large decoded textures.
            let mut bytes = bytes.into_inner();
            bytes.resize(65_536, 0);
            Some(Encoded {
                index,
                bytes: bytes.into(),
            })
        };
        let [normal, mr, base] = decode_maps([image(2), None, image(4)]).unwrap();
        assert_eq!(normal.unwrap()[(0, 0)].0, [2; 4]);
        assert!(mr.is_none());
        assert_eq!(base.unwrap()[(0, 0)].0, [4; 4]);
        let bad = Some(Encoded {
            index: 6,
            bytes: vec![0; 65_536].into(),
        });
        let error = decode_maps([image(1), bad, image(3)]).unwrap_err();
        assert!(error.contains("glTF texture 6"));
    }

    #[test]
    fn vertex_tint_is_linear_and_rgb_defaults_to_full_coverage() {
        for kind in [5121, 5123, 5126] {
            for channels in [3, 4] {
                let meshes = tinted_triangles(kind, channels, kind != 5126).unwrap();
                assert_eq!(meshes.len(), 1);
                let v = &meshes[0].vertices;
                let alpha = |a| if channels == 4 { a } else { 255 };
                assert_eq!(v[0].color, [255, 128, 0, alpha(64)]);
                assert_eq!(v[1].color, [0, 0, 255, 255]);
                assert_eq!(v[2].color, [0, 255, 0, alpha(0)]);
                assert!(v[3..].iter().all(|v| v.color == [255; 4]));
            }
        }
    }

    #[test]
    fn malformed_vertex_tints_are_rejected() {
        assert!(tinted_triangles(5121, 3, false).is_err());
        assert!(tinted_triangles(5126, 2, false).is_err());
    }

    // Two instances share the same triangle and material, one mirrored and enlarged.
    fn optical_scene(material: &str) -> Result<Vec<Mesh>, String> {
        let doc = r#"{
            "asset":{"version":"2.0"},
            "extensionsUsed":["KHR_materials_transmission","KHR_materials_volume","KHR_materials_ior","KHR_materials_diffuse_transmission"],
            "scenes":[{"nodes":[0,1]}],
            "nodes":[{"mesh":0},{"mesh":0,"scale":[-2,2,2]}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":1},"material":0}]}],
            "buffers":[{"uri":"tri.bin","byteLength":60}],
            "bufferViews":[{"buffer":0,"byteLength":60}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,
                "type":"VEC3","max":[1,1,0],"min":[0,0,0]},
                {"bufferView":0,"byteOffset":36,"componentType":5126,"count":3,"type":"VEC2"}],
            "images":[{"uri":"tr.png"},{"uri":"th.png"},{"uri":"ao.png"}],
            "textures":[{"source":0},{"source":1},{"source":2}],
            "materials":[MATERIAL]
        }"#
        .replace("MATERIAL", material);
        load(doc.as_bytes(), |uri| {
            let img = match uri {
                "tri.bin" => {
                    let tri = [0f32, 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 1.];
                    return Some(tri.into_iter().flat_map(f32::to_le_bytes).collect());
                }
                "tr.png" => RgbaImage::from_fn(2, 1, |x, _| {
                    image::Rgba([10 + x as u8, 80, 0, 40 + x as u8])
                }),
                "th.png" => {
                    RgbaImage::from_fn(1, 2, |_, y| image::Rgba([90, 20 + y as u8, 0, 255]))
                }
                "ao.png" => RgbaImage::from_pixel(1, 1, image::Rgba([51, 30, 40, 255])),
                _ => return None,
            };
            let mut png = std::io::Cursor::new(Vec::new());
            img.write_to(&mut png, image::ImageFormat::Png).unwrap();
            Some(png.into_inner())
        })
    }

    #[test]
    fn diffuse_transmission_keeps_coverage_and_volume_channels_independent() {
        let doc = r#"{
            "alphaMode":"MASK","alphaCutoff":0.4,
            "pbrMetallicRoughness":{"baseColorFactor":[1,1,1,0.8]},
            "extensions":{
                "KHR_materials_diffuse_transmission":{
                    "diffuseTransmissionFactor":0.6,"diffuseTransmissionColorFactor":[0.8,0.3,0.2],
                    "diffuseTransmissionTexture":{"index":0},"diffuseTransmissionColorTexture":{"index":0}},
                "KHR_materials_transmission":{"transmissionFactor":0.2,"transmissionTexture":{"index":0}},
                "KHR_materials_volume":{"thicknessFactor":0.5,"thicknessTexture":{"index":1},
                    "attenuationColor":[0.25,0.5,1],"attenuationDistance":2}
            }
        }"#;
        let mut meshes = optical_scene(doc).unwrap();
        assert_eq!(meshes.len(), 2);
        meshes.sort_by(|a, b| a.material.thickness.total_cmp(&b.material.thickness));
        assert_eq!(meshes[0].material.thickness, 0.5);
        assert_eq!(meshes[1].material.thickness, 1.);
        for mesh in &meshes {
            let mat = &mesh.material;
            assert_eq!((mat.alpha_cutoff, mat.color[3]), (0.4, 0.8));
            assert_eq!((mat.transmission, mat.diffuse_transmission), (0.2, 0.6));
            assert_eq!(mat.diffuse_transmission_color, [0.8, 0.3, 0.2]);
            assert_eq!(
                mat.diffuse_transmission_map.as_ref().unwrap()[(1, 0)].0,
                [11, 80, 0, 41]
            );
            assert_eq!(mat.ao_map.as_ref().unwrap()[(1, 1)].0, [255, 11, 21, 255]);
            assert!(((-2. * mat.absorption[0]).exp() - 0.25).abs() < 1e-6);
        }
        let mixed = doc.replace(
            r#""diffuseTransmissionTexture":{"index":0}"#,
            r#""diffuseTransmissionTexture":{"index":0,"texCoord":1}"#,
        );
        assert!(optical_scene(&mixed).is_err_and(|e| e.contains("Multiple UV sets")));
        let bad = doc.replace(
            r#""diffuseTransmissionTexture":{"index":0}"#,
            r#""diffuseTransmissionTexture":{"index":55}"#,
        );
        assert!(optical_scene(&bad).is_err_and(|e| e.contains("diffuseTransmissionTexture")));
    }

    #[test]
    fn diffuse_transmission_defaults_and_layer_fallbacks() {
        let doc = r#"{"extensions":{"KHR_materials_diffuse_transmission":{
            "diffuseTransmissionFactor":1,"diffuseTransmissionColorTexture":{"index":0}
        }}}"#;
        let meshes = optical_scene(doc).unwrap();
        let mat = &meshes[0].material;
        assert_eq!(mat.diffuse_transmission, 1.);
        assert_eq!(mat.diffuse_transmission_color, [1.; 3]);
        assert_eq!(
            mat.diffuse_transmission_map.as_ref().unwrap()[(1, 0)].0,
            [11, 80, 0, 255]
        );
        let amount = doc.replace(
            "diffuseTransmissionColorTexture",
            "diffuseTransmissionTexture",
        );
        let meshes = optical_scene(&amount).unwrap();
        assert_eq!(
            meshes[0]
                .material
                .diffuse_transmission_map
                .as_ref()
                .unwrap()[(1, 0)]
                .0,
            [255, 255, 255, 41]
        );
        let disabled = doc.replace(r#""diffuseTransmissionFactor":1,"#, "");
        let coated = doc.replace(
            r#""extensions":{"#,
            r#""extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":0.5},"#,
        );
        let emitting = doc.replace(
            r#""extensions":"#,
            r#""emissiveFactor":[0,0.6,0],"emissiveTexture":{"index":1},"extensions":"#,
        );
        for src in [&disabled, &coated, &emitting] {
            let meshes = optical_scene(src).unwrap();
            let mat = &meshes[0].material;
            assert_eq!(mat.diffuse_transmission, 0.);
            assert!(mat.diffuse_transmission_map.is_none());
            assert_eq!(mat.emissive_map.is_some(), src == &emitting);
            assert_eq!(mat.coat[0] > 0., src == &coated);
        }
    }

    #[test]
    fn coat_maps_keep_orm_and_volume_channels_with_independent_sizes() {
        let doc = r#"{
            "pbrMetallicRoughness":{"metallicRoughnessTexture":{"index":2}},
            "occlusionTexture":{"index":2},
            "extensions":{
                "KHR_materials_transmission":{"transmissionFactor":0.6,"transmissionTexture":{"index":0}},
                "KHR_materials_volume":{"thicknessFactor":0.2,"thicknessTexture":{"index":1}},
                "KHR_materials_clearcoat":{"clearcoatFactor":0.8,"clearcoatRoughnessFactor":0.45,
                    "clearcoatTexture":{"index":0},"clearcoatRoughnessTexture":{"index":1}}
            }
        }"#;
        let meshes = optical_scene(doc).unwrap();
        let mat = &meshes[0].material;
        assert!(mat.packed_ao && mat.mapped_optics);
        assert_eq!(mat.coat, [0.8, 0.45]);
        assert_eq!(mat.mr_map.as_ref().unwrap()[(1, 0)].0, [51, 30, 40, 11]);
        assert_eq!(mat.ao_map.as_ref().unwrap()[(1, 1)].0, [255, 11, 21, 21]);
        let mixed = doc.replace(
            r#""clearcoatTexture":{"index":0}"#,
            r#""clearcoatTexture":{"index":0,"texCoord":1}"#,
        );
        assert!(optical_scene(&mixed).is_err_and(|e| e.contains("Multiple UV sets")));
        assert!(
            optical_scene(&doc.replace(
                r#""clearcoatTexture":{"index":0}"#,
                r#""clearcoatTexture":{"index":45}"#
            ))
            .is_err()
        );
    }

    #[test]
    fn shared_clearcoat_reads_red_and_green_and_missing_masks_stay_white() {
        let model = optical_scene(
            r#"{"extensions":{"KHR_materials_clearcoat":{
              "clearcoatFactor":1, "clearcoatRoughnessFactor":0.3,
              "clearcoatTexture":{"index":0},"clearcoatRoughnessTexture":{"index":0}
        }}}"#,
        )
        .unwrap();
        let mat = &model[0].material;
        assert_eq!(mat.mr_map.as_ref().unwrap()[(1, 0)].0, [255, 255, 255, 11]);
        assert_eq!(mat.ao_map.as_ref().unwrap()[(1, 0)].0, [255, 255, 255, 80]);
        let mut image = Some(RgbaImage::from_pixel(1, 1, image::Rgba([7, 6, 5, 4])));
        pack_coat(&mut image, None, 0).unwrap();
        assert_eq!(image.unwrap()[(0, 0)].0, [7, 6, 5, 255]);
    }

    #[test]
    fn optical_maps_preserve_separate_ao_and_reject_mixed_uv_sets() {
        let material = r#"{
            "occlusionTexture":{"index":2,"strength":0.5},
            "extensions":{
                "KHR_materials_transmission":{"transmissionFactor":0.8,"transmissionTexture":{"index":0}},
                "KHR_materials_volume":{"thicknessFactor":0.25,"thicknessTexture":{"index":1}}
            }
        }"#;
        let meshes = optical_scene(material).unwrap();
        let mat = &meshes[0].material;
        assert!(mat.mapped_optics && !mat.packed_ao);
        let map = mat.ao_map.as_ref().unwrap();
        assert_eq!(map.dimensions(), (2, 2));
        for (x, y, p) in map.enumerate_pixels() {
            assert_eq!(p.0, [153, 10 + x as u8, 20 + y as u8, 255]);
        }
        for index in [0, 1] {
            let mixed = material.replace(
                &format!(r#""index":{index}"#),
                &format!(r#""index":{index},"texCoord":1"#),
            );
            assert!(optical_scene(&mixed).is_err_and(|e| e.contains("Multiple UV sets")));
        }
    }

    #[test]
    fn volume_tracks_node_and_preview_scale_without_changing_absorption_or_alpha() {
        let mut meshes = optical_scene(
            r#"{
            "alphaMode":"MASK","alphaCutoff":0.3,
            "pbrMetallicRoughness":{"baseColorFactor":[1,1,1,0.6]},
            "extensions":{
                "KHR_materials_transmission":{"transmissionFactor":0.8},
                "KHR_materials_ior":{"ior":1.33},
                "KHR_materials_volume":{"thicknessFactor":0.25,
                    "attenuationColor":[0.25,0.5,1],"attenuationDistance":2}
            }
        }"#,
        )
        .unwrap();
        assert_eq!(meshes.len(), 2);
        meshes.sort_by(|a, b| a.material.thickness.total_cmp(&b.material.thickness));
        assert_eq!(meshes[0].material.thickness, 0.25);
        assert_eq!(meshes[1].material.thickness, 0.5);
        fit(&mut meshes);
        for (mesh, thickness) in meshes.iter().zip([0.125, 0.25]) {
            let mat = &mesh.material;
            assert_eq!(mat.thickness, thickness);
            assert_eq!((mat.transmission, mat.ior), (0.8, 1.33));
            assert_eq!((mat.alpha_cutoff, mat.color[3]), (0.3, 0.6));
            assert!(!mat.mapped_optics && mat.ao_map.is_none());
            for (k, color) in mat.absorption.into_iter().zip([0.25, 0.5, 1.]) {
                assert!(((-2. * k).exp() - color).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn shared_optics_read_red_and_green_without_quantizing_normal_strength() {
        let meshes = optical_scene(r#"{
            "normalTexture":{"index":2,"scale":0.044},
            "extensions":{
                "KHR_materials_transmission":{"transmissionFactor":1,"transmissionTexture":{"index":0}},
                "KHR_materials_volume":{"thicknessFactor":1,"thicknessTexture":{"index":0}}
            }
        }"#).unwrap();
        let m = &meshes[0].material;
        assert_eq!(m.ao_map.as_ref().unwrap()[(1, 0)].0, [255, 11, 80, 255]);
        assert_eq!(m.normal_scale, 0.044);
        assert_eq!(m.normal_map.as_ref().unwrap()[(0, 0)].0, [51, 30, 40, 255]);
    }

    #[test]
    fn missing_optical_maps_are_neutral_and_orm_keeps_its_ao() {
        let meshes = optical_scene(r#"{"alphaMode":"BLEND"}"#).unwrap();
        assert_eq!(meshes.len(), 1);
        let mat = &meshes[0].material;
        assert_eq!(
            (mat.alpha_cutoff, mat.transmission, mat.thickness),
            (-2., 0., 0.)
        );
        assert_eq!((mat.ior, mat.absorption), (1.5, [0.; 3]));
        let meshes = optical_scene(
            r#"{
            "occlusionTexture":{"index":2},
            "pbrMetallicRoughness":{"metallicRoughnessTexture":{"index":2}},
            "extensions":{"KHR_materials_transmission":{
                "transmissionFactor":1,"transmissionTexture":{"index":0}}}
        }"#,
        )
        .unwrap();
        let mat = &meshes[0].material;
        assert!(mat.packed_ao && mat.mapped_optics);
        assert_eq!(mat.mr_map.as_ref().unwrap()[(0, 0)].0, [51, 30, 40, 255]);
        assert_eq!(mat.ao_map.as_ref().unwrap()[(0, 0)].0, [255, 10, 255, 255]);
        assert_eq!(mat.alpha_cutoff, -1.);
    }

    #[test]
    fn primitives_have_consistent_tangent_frames_and_outward_winding() {
        for m in [cube(), sphere(), ground()] {
            for v in &m.vertices {
                assert!(Vec3::from(v.position).abs().max_element() <= 0.50001);
                let n = Vec3::from(v.normal);
                let t = Vec4::from(v.tangent).truncate();
                assert!(n.is_normalized() && t.is_normalized());
                assert!(n.dot(t).abs() < 1e-5);
                assert_eq!(v.tangent[3].abs(), 1.);
                assert_eq!(v.color, [255; 4]);
            }
            for tri in m.indices.chunks_exact(3) {
                let a = m.vertices[tri[0] as usize];
                let b = m.vertices[tri[1] as usize];
                let c = m.vertices[tri[2] as usize];
                let edge = |v: Vertex| Vec3::from(v.position) - Vec3::from(a.position);
                assert!(edge(b).cross(edge(c)).dot(Vec3::from(a.normal)) > 0.);
            }
        }
    }

    #[test]
    fn packed_orm_uses_one_texture_for_all_channels() {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/nature/fern.glb"
        ))
        .unwrap();
        let meshes = load(&bytes, |_| None).unwrap();
        let mat = &meshes[0].material;
        assert!(mat.packed_ao && mat.ao_map.is_none());
        assert!(mat.mr_map.as_ref().unwrap().pixels().any(|p| p[0] < 255));
    }

    #[test]
    fn lantern_keeps_its_scene_transforms_and_pbr_maps() {
        let bytes =
            std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sample.glb")).unwrap();
        let mut meshes = load(&bytes, |_| None).unwrap();
        assert_eq!(meshes.len(), 1);
        let m = &meshes[0];
        assert_eq!(m.vertices.len(), 4145);
        assert_eq!(m.indices.len(), 16182);
        assert!(
            m.vertices
                .iter()
                .any(|v| v.position[0] > 10. && v.position[1] > 16.)
        );
        let mat = &m.material;
        for map in [
            &mat.base_map,
            &mat.normal_map,
            &mat.emissive_map,
            &mat.mr_map,
        ] {
            assert_eq!(map.as_ref().unwrap().dimensions(), (2048, 2048));
        }
        fit(&mut meshes);
        let vertices = &meshes[0].vertices;
        let y = || vertices.iter().map(|v| v.position[1]);
        assert_eq!(y().reduce(f32::min).unwrap(), 0.);
        assert_eq!(y().reduce(f32::max).unwrap(), 1.);
    }

    #[test]
    fn shared_material_keeps_each_node_and_primitive_in_original_index_order() {
        let doc = br#"{
            "asset":{"version":"2.0"},"scenes":[{"nodes":[0,1,2]}],
            "nodes":[{"mesh":0,"name":"Kaput"},{"mesh":0,"name":" "},{"mesh":1}],
            "meshes":[
                {"name":"Door","primitives":[{"attributes":{"POSITION":0}},
                                              {"attributes":{"POSITION":0}}]},
                {"primitives":[{"attributes":{"POSITION":0}}]}
            ],
            "buffers":[{"uri":"triangle.bin","byteLength":36}],
            "bufferViews":[{"buffer":0,"byteLength":36}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,
                "type":"VEC3","max":[1,1,0],"min":[0,0,0]}]
        }"#;
        let bytes: Vec<u8> = [0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let meshes = load(doc, |_| Some(bytes.clone())).unwrap();
        assert_eq!(meshes.len(), 1);
        let mesh = &meshes[0];
        assert_eq!(mesh.parts.len(), 5);
        for (i, part) in mesh.parts.iter().enumerate() {
            let start = i as u32 * 3;
            assert_eq!(part.indices, start..start + 3);
            assert_eq!(part.name, ["Kaput", "Door", "#2"][part.node as usize]);
        }
        assert_eq!(mesh.parts.iter().filter(|p| p.node == 0).count(), 2);
        assert_eq!(mesh.parts.iter().filter(|p| p.node == 1).count(), 2);
        assert_eq!(mesh.indices.len(), 15);
    }

    #[test]
    fn external_and_embedded_buffers_keep_mirrored_winding() {
        let doc = r#"{
              "asset":{"version":"2.0"},
              "scenes":[{"nodes":[0]}],
              "nodes":[{"mesh":0,"scale":[-2,1,1]}],
              "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
              "buffers":[{"uri":"tri.bin","byteLength":36}],
              "bufferViews":[{"buffer":0,"byteLength":36}],
              "accessors":[{"bufferView":0,"componentType":5126,"count":3,
                  "type":"VEC3","max":[1,1,0],"min":[0,0,0]}]
        }"#;
        let bytes: Vec<u8> = [0f32, 0., 0., 1., 0., 0., 0., 1., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        assert!(load(doc.as_bytes(), |_| None).is_err());
        assert!(load(doc.as_bytes(), |_| Some(vec![0; 35])).is_err());
        let from_uri = load(doc.as_bytes(), |uri| {
            (uri == "tri.bin").then(|| bytes.clone())
        })
        .unwrap();
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        let inline = doc.replace(
            "tri.bin",
            &format!("data:application/octet-stream;base64,{encoded}"),
        );
        let from_data = load(inline.as_bytes(), |_| None).unwrap();
        for result in [from_uri, from_data] {
            let m = &result[0];
            assert_eq!(m.indices.len(), 3);
            assert!(m.vertices.iter().any(|v| v.position == [-2., 0., 0.]));
            assert!(m.vertices.iter().all(|v| v.normal == [0., 0., 1.]));
        }
    }
}
