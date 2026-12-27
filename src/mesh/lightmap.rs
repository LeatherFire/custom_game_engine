//! Optional, static diffuse irradiance in a non-overlapping UV chart.
//! Ordinary glTF channels keep their own texture coordinates and color.
use glam::Mat4;
use gltf::json::Value;
use std::sync::Arc;
pub(crate) const NAME: &str = "LUMA_lightmap";

pub(crate) struct Lightmap {
    pub anchor: Mat4,
    pub range: f32,
    pub image: Arc<[u8]>,
    pub uv: Vec<[u16; 2]>,
}

pub(crate) fn settings(ext: &Value) -> Result<(usize, Mat4, f32), &'static str> {
    let info = &ext["texture"];
    let id = info["index"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("texture/index")?;
    if info["texCoord"].as_u64() != Some(1) {
        return Err("texture/texCoord");
    }
    let range = ext["range"]
        .as_f64()
        .map(|n| n as f32)
        .filter(|n| (0.125..=256.).contains(n))
        .ok_or("range")?;
    let mut m = [0.; 16];
    let values = ext["matrix"]
        .as_array()
        .filter(|a| a.len() == 16)
        .ok_or("matrix")?;
    for (f, v) in m.iter_mut().zip(values) {
        *f = v.as_f64().ok_or("matrix")? as f32;
    }
    let matrix = Mat4::from_cols_array(&m);
    if !matrix.is_finite()
        || !matrix.determinant().is_normal()
        || [m[3], m[7], m[11], m[15]] != [0., 0., 0., 1.]
    {
        return Err("matrix");
    }
    Ok((id, matrix, range))
}

impl Lightmap {
    pub fn append(
        &mut self,
        prim: &gltf::Primitive<'_>,
        buffers: &[Vec<u8>],
        vertices: usize,
    ) -> Result<(), String> {
        use gltf::accessor::{DataType, Dimensions};
        let a = prim
            .get(&gltf::Semantic::TexCoords(1))
            .ok_or("LUMA_lightmap requires TEXCOORD_1")?;
        let valid = match a.data_type() {
            DataType::U8 | DataType::U16 => a.normalized(),
            DataType::F32 => !a.normalized(),
            _ => false,
        };
        if !valid || a.dimensions() != Dimensions::Vec2 || a.count() != vertices {
            return Err("Invalid LUMA_lightmap coordinates".into());
        }
        let reader = prim.reader(|b| Some(&buffers[b.index()]));
        let set = reader
            .read_tex_coords(1)
            .ok_or("Missing LUMA_lightmap coordinates")?
            .into_f32();
        for uv in set {
            if uv.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return Err("LUMA_lightmap UV outside chart".into());
            }
            self.uv.push(uv.map(|v| (v * 65535.).round() as u16))
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn triangle() -> (Value, Vec<u8>) {
        let positions = [-1_f32, -1., 0., 1., -1., 0., 0., 1., 0.];
        let normals = [0_f32, 0., 1., 0., 0., 1., 0., 0., 1.];
        let uv = [0.125_f32, 0.875, 0.875, 0.875, 0.5, 0.125];
        let mut data = Vec::new();
        for f in positions.into_iter().chain(normals).chain(uv) {
            data.extend_from_slice(&f.to_le_bytes());
        }
        let doc = serde_json::json!({
          "asset":{"version":"2.0"},"extensionsUsed":[NAME],"scene":0,
          "scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
          "buffers":[{"uri":"tri.bin","byteLength":96}],
          "bufferViews":[
           {"buffer":0,"byteOffset":0,"byteLength":36},
           {"buffer":0,"byteOffset":36,"byteLength":36},
           {"buffer":0,"byteOffset":72,"byteLength":24}],
          "accessors":[
           {"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[-1,-1,0],"max":[1,1,0]},
           {"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"},
           {"bufferView":2,"componentType":5126,"count":3,"type":"VEC2"}],
          "images":[{"uri":"baked.png"}],"textures":[{"source":0}],
          "materials":[{"extensions":{"LUMA_lightmap":{"range":4,"matrix":Mat4::IDENTITY.to_cols_array(),
              "texture":{"index":0,"texCoord":1}}}}],
          "meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2,"TEXCOORD_1":2},"material":0}]}]
        });
        (doc, data)
    }
    fn texture() -> Vec<u8> {
        use image::ImageEncoder;
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(&[96, 192, 32], 1, 1, image::ExtendedColorType::Rgb8)
            .unwrap();
        bytes
    }
    fn read(doc: &Value, data: &[u8]) -> Result<Vec<crate::mesh::Mesh>, String> {
        crate::mesh::load(doc.to_string().as_bytes(), |uri| match uri {
            "tri.bin" => Some(data.to_vec()),
            "baked.png" => Some(texture()),
            _ => None,
        })
    }
    #[test]
    fn lightmap_rigid_primitives_append_uv_and_share_the_encoded_texture() {
        let (mut doc, data) = triangle();
        let mut other = doc["meshes"][0]["primitives"][0].clone();
        let material = doc["materials"][0].clone();
        doc["materials"].as_array_mut().unwrap().push(material);
        let primitives = doc["meshes"][0]["primitives"].as_array_mut().unwrap();
        primitives.push(other.clone());
        other["material"] = 1.into();
        primitives.push(other);
        let report = crate::model_check::inspect("tri.gltf", doc.to_string().as_bytes());
        assert!(!report.blocked(), "{}", report.summary());
        assert!(report.uses_image(0));
        let meshes = read(&doc, &data).unwrap();
        assert_eq!(meshes.len(), 2);
        let a = meshes[0].material.lightmap.as_ref().unwrap();
        let b = meshes[1].material.lightmap.as_ref().unwrap();
        assert_eq!(a.uv.len(), 6);
        assert_eq!(a.uv[2], [32768, 8192]);
        assert_eq!(a.uv[0], a.uv[3]);
        assert!(Arc::ptr_eq(&a.image, &b.image));
        assert_eq!(a.image.as_ref(), texture());
    }
    #[test]
    fn lightmap_incompatible_surfaces_fail_before_upload() {
        let (doc, data) = triangle();
        for (field, change) in [
            ("emissiveFactor", serde_json::json!([1, 0, 0])),
            ("alphaMode", "BLEND".into()),
            (
                "pbrMetallicRoughness",
                serde_json::json!({"baseColorTexture":{"index":0,"texCoord":1}}),
            ),
        ] {
            let mut invalid = doc.clone();
            invalid["materials"][0][field] = change;
            assert!(
                crate::model_check::inspect("tri.gltf", invalid.to_string().as_bytes()).blocked(),
                "{field}"
            );
            assert!(read(&invalid, &data).is_err(), "{field}");
        }
        for name in ["NORMAL", "TEXCOORD_1"] {
            let mut invalid = doc.clone();
            invalid["meshes"][0]["primitives"][0]["attributes"]
                .as_object_mut()
                .unwrap()
                .remove(name);
            assert!(
                crate::model_check::inspect("tri.gltf", invalid.to_string().as_bytes()).blocked(),
                "{name}"
            );
            assert!(read(&invalid, &data).is_err(), "{name}");
        }
        let mut bad = data.clone();
        bad[72..76].copy_from_slice(&1.2_f32.to_le_bytes());
        assert!(read(&doc, &bad).is_err());
        let msg = crate::mesh::load(doc.to_string().as_bytes(), |uri| {
            (uri == "tri.bin").then(|| data.clone())
        })
        .err()
        .expect("missing chart image");
        assert!(msg.contains("baked.png"));
    }
    #[test]
    fn chart_metadata_requires_separate_uv_and_affine_anchor() {
        let v = serde_json::json!({"matrix": Mat4::IDENTITY.to_cols_array(),"range": 4.,
            "texture":{"index":1,"texCoord":1}});
        assert_eq!(settings(&v).unwrap(), (1, Mat4::IDENTITY, 4.));
        for key in [
            "/texture/index",
            "/texture/texCoord",
            "/range",
            "/matrix",
            "/matrix/15",
        ] {
            let mut invalid = v.clone();
            *invalid.pointer_mut(key).unwrap() = serde_json::json!(-1);
            assert!(settings(&invalid).is_err(), "{key}")
        }
    }
}
