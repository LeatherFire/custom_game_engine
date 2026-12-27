use super::{Report, Value, list};
use crate::mesh::diffuse;
use std::collections::BTreeSet;

// Malzeme haritaları bir ortak UV kümesi kullanır. Sabit aydınlatma için
// TEXCOORD_1 ayrı bir tamponla gelir ve diğer kanallarla karıştırılmaz.
const MAPS: &[(&str, bool)] = &[
    ("/pbrMetallicRoughness/baseColorTexture", true),
    ("/emissiveTexture", true),
    ("/extensions/LUMA_lightmap/texture", true),
    ("/pbrMetallicRoughness/metallicRoughnessTexture", false),
    ("/occlusionTexture", false),
    ("/normalTexture", false),
    (
        "/extensions/KHR_materials_transmission/transmissionTexture",
        false,
    ),
    ("/extensions/KHR_materials_volume/thicknessTexture", false),
    (
        "/extensions/KHR_materials_diffuse_transmission/diffuseTransmissionTexture",
        false,
    ),
    (
        "/extensions/KHR_materials_diffuse_transmission/diffuseTransmissionColorTexture",
        true,
    ),
    (
        "/extensions/KHR_materials_clearcoat/clearcoatTexture",
        false,
    ),
    (
        "/extensions/KHR_materials_clearcoat/clearcoatRoughnessTexture",
        false,
    ),
];

fn has_emission(mat: &Value) -> bool {
    mat["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"]
        .as_f64()
        .unwrap_or(1.)
        > 0.
        && list(&mat["emissiveFactor"])
            .iter()
            .any(|v| v.as_f64().is_some_and(|c| c > 0.))
}

fn has_coat(mat: &Value) -> bool {
    mat["extensions"]["KHR_materials_clearcoat"]["clearcoatFactor"]
        .as_f64()
        .is_some_and(|n| n > 0.)
}

fn map_enabled(path: &str, coated: bool, translucent: bool) -> bool {
    if path.contains("clearcoat") {
        coated
    } else if path.contains(diffuse::NAME) {
        translucent
    } else {
        path != "/emissiveTexture" || !translucent
    }
}

fn uses_diffuse(out: &mut Report, mat: &Value, path: &str, coated: bool) -> bool {
    let extensions = &mat["extensions"];
    let Some(ext) = extensions.get(diffuse::NAME) else {
        return false;
    };
    let pointer = format!("{path}/extensions/{}", diffuse::NAME);
    if extensions.get("KHR_materials_unlit").is_some()
        || extensions
            .get("KHR_materials_pbrSpecularGlossiness")
            .is_some()
    {
        out.error(
            "INCOMPATIBLE_MATERIAL_EXTENSIONS",
            &pointer,
            "Yayınık geçirgenlik, unlit veya pbrSpecularGlossiness ile birlikte kullanılamaz.",
            "Malzemeyi metalik ve pürüzlülük tabanlı PBR olarak dışa aktarın.",
        );
        return false;
    }
    match diffuse::factors(ext) {
        Err(field) => {
            out.error(
                "INVALID_DIFFUSE_TRANSMISSION",
                &format!("{pointer}{field}"),
                "Yayınık geçirgenlik değeri geçersiz.",
                "Miktarı ve üç renk bileşenini 0 ile 1 arasında sayı olarak belirtin.",
            );
            false
        }
        Ok((0., _)) => false,
        Ok(_) if coated || has_emission(mat) => {
            let issue = out.issue(
                "warning",
                "DIFFUSE_TRANSMISSION_LIMITED",
                &pointer,
                "Etkin emisyon veya vernik korunuyor. Aynı malzemede yayınık geçirgenlik uygulanmıyor.",
                "Yayınık geçirgenlik için emisyon ve verniği ayrı malzemeye taşıyın.",
            );
            issue["extension"] = diffuse::NAME.into();
            false
        }
        Ok(_) => true,
    }
}

pub(super) fn scan(out: &mut Report, root: &Value, active: &[bool]) -> Vec<Option<u64>> {
    for (i, image) in list(&root["images"]).iter().enumerate() {
        let path = format!("/images/{i}");
        if let Some(view) = image.get("bufferView") {
            out.reference(root, "bufferViews", view, &format!("{path}/bufferView"));
            if !image["mimeType"].is_string() || image.get("uri").is_some() {
                out.error(
                    "INVALID_IMAGE_SOURCE",
                    &path,
                    "Gömülü görselin kaynağı belirsiz.",
                    "bufferView ile mimeType kullanın, uri alanını kaldırın.",
                );
            }
        } else if image["uri"].as_str().is_none_or(str::is_empty) {
            out.error(
                "INVALID_IMAGE_SOURCE",
                &path,
                "Görsel kaynağı eksik.",
                "Görsele uri veya bufferView ve mimeType ekleyin.",
            );
        }
    }
    for (i, t) in list(&root["textures"]).iter().enumerate() {
        let path = format!("/textures/{i}");
        if t.get("source").is_none() && t.get("extensions").is_some() {
            // Sıkıştırılmış doku uzantısının tek başına geçerli bir kaynak
            // olabildiği dosyalarda ikincil bir bozuk dizin hatası yazma.
            if !out.blocked() {
                out.error(
                    "MISSING_TEXTURE_FALLBACK",
                    &path,
                    "Luma'nın açabileceği temel doku yok.",
                    "PNG/JPEG karşılığını source ile belirtin.",
                );
            }
        } else {
            out.reference(root, "images", &t["source"], &format!("{path}/source"));
        }
        if let Some(s) = t.get("sampler") {
            out.reference(root, "samplers", s, &format!("{path}/sampler"));
        }
    }
    let samplers = list(&root["samplers"]);
    let mut sampler_issues = vec![None; samplers.len()];
    for (i, s) in samplers.iter().enumerate() {
        let different = [
            ("wrapS", 10497),
            ("wrapT", 10497),
            ("magFilter", 9729),
            ("minFilter", 9987),
        ]
        .iter()
        .any(|&(k, n)| s[k].as_u64().is_some_and(|v| v != n));
        if different {
            sampler_issues[i] = Some(out.issues.len());
            out.warn(
                "SAMPLER_OVERRIDE",
                &format!("/samplers/{i}"),
                "Luma doku tekrarını ve trilineer filtreyi kullanıyor.",
                "UV kenarlarını ve keskin piksel isteyen dokuları kontrol edin.",
            );
        }
    }
    let mut sets = Vec::new();
    let mut alpha = BTreeSet::new();
    let mut srgb = BTreeSet::new();
    let mut linear = BTreeSet::new();
    let mut normal_maps = 0;
    let mut diffuse_materials = Vec::new();
    let mut baked_materials = Vec::new();
    for (i, mat) in list(&root["materials"]).iter().enumerate() {
        let path = format!("/materials/{i}");
        let first_issue = out.issues.len();
        let mode = mat["alphaMode"].as_str().unwrap_or("OPAQUE");
        if !matches!(mode, "MASK" | "OPAQUE" | "BLEND") {
            out.error(
                "INVALID_ALPHA_MODE",
                &format!("{path}/alphaMode"),
                "Alfa modu tanınmıyor.",
                "OPAQUE, MASK veya BLEND seçin.",
            );
        }
        alpha.insert(mode);
        let coat = &mat["extensions"]["KHR_materials_clearcoat"];
        let coated = has_coat(mat);
        let translucent = uses_diffuse(out, mat, &path, coated);
        if translucent && active[i] {
            diffuse_materials.push(i);
        }
        if coated && coat.get("clearcoatNormalTexture").is_some() {
            out.warn(
                "CLEARCOAT_NORMAL_IGNORED",
                &format!("{path}/extensions/KHR_materials_clearcoat/clearcoatNormalTexture"),
                "Vernik katmanının ayrı normal dokusu uygulanmıyor.",
                "Ana normal dokusuyla ve kaynak görüntüyle karşılaştırın.",
            );
        }
        normal_maps += usize::from(mat.get("normalTexture").is_some());
        if let Some(ext) = mat["extensions"].get(crate::mesh::lightmap::NAME)
            && let Err(field) = crate::mesh::lightmap::settings(ext)
        {
            out.error(
                "INVALID_LIGHTMAP",
                &format!("{path}/extensions/LUMA_lightmap/{field}"),
                "Sabit ışık haritasının yerleşimi geçersiz.",
                "Doku, ikinci UV, ışık aralığı ve dünya matrisini denetleyin.",
            );
        }
        let mut set = None;
        for &(key, color) in MAPS {
            if !map_enabled(key, coated, translucent) {
                continue;
            }
            let Some(info) = mat.pointer(key) else {
                continue;
            };
            if let Some(texture) = out.reference(
                root,
                "textures",
                &info["index"],
                &format!("{path}{key}/index"),
            ) {
                if active[i]
                    && let Some(image) = super::index(&root["textures"][texture]["source"])
                {
                    out.images.insert(image);
                }
                if let Some(n) = super::index(&root["textures"][texture]["sampler"])
                    && let Some(row) = sampler_issues.get_mut(n).and_then(Option::take)
                {
                    let issue = &mut out.issues[row];
                    issue["material"] = i.into();
                    issue["texture"] = texture.into();
                    if let Some(name) = mat["name"].as_str() {
                        issue["materialName"] = name.into();
                    }
                }
                if color {
                    srgb.insert(texture);
                } else {
                    linear.insert(texture);
                }
            }
            let uv = match info.get("texCoord") {
                None => 0,
                Some(v) => match v.as_u64().filter(|&n| n <= u64::from(u32::MAX)) {
                    Some(n) => n,
                    None => {
                        out.error(
                            "INVALID_TEX_COORD",
                            &format!("{path}{key}/texCoord"),
                            "Doku koordinatı kümesinin indisi geçersiz.",
                            "texCoord için negatif olmayan 32 bit tam sayı kullanın.",
                        );
                        continue;
                    }
                },
            };
            if key == "/extensions/LUMA_lightmap/texture" {
                continue;
            }
            if active[i] && set.is_some_and(|s| s != uv) {
                out.error(
                    "UNSUPPORTED_UV_SETS",
                    &format!("{path}{key}"),
                    "Aynı malzeme birden fazla UV kümesi kullanıyor.",
                    "Doku koordinatlarını tek bir ortak UV kümesine aktarın.",
                );
            } else {
                set = Some(uv);
            }
        }
        if active[i] && mat["extensions"].get(crate::mesh::lightmap::NAME).is_some() {
            baked_materials.push(i);
            if set == Some(1) {
                out.error(
                    "SHARED_LIGHTMAP_UV",
                    &path,
                    "Aydınlatma ile malzeme aynı UV kümesini kullanıyor.",
                    "Malzeme haritalarını başka bir kümeye alın. TEXCOORD_1 sabit ışığa ayrılır.",
                );
            }
            if mode != "OPAQUE"
                || translucent
                || mat.get("emissiveTexture").is_some()
                || has_emission(mat)
                || mat["extensions"]["KHR_materials_transmission"]["transmissionFactor"]
                    .as_f64()
                    .is_some_and(|n| n > 0.)
            {
                out.error(
                    "INCOMPATIBLE_LIGHTMAP",
                    &path,
                    "Sabit ışık haritası saydam, geçirgen veya ışık yayan yüzeye atanmış.",
                    "Uzantıyı yalnız opak, ışık yaymayan bir malzemede kullanın.",
                );
            }
        }
        for issue in &mut out.issues[first_issue..] {
            issue["material"] = i.into();
            if let Some(name) = mat["name"].as_str() {
                issue["materialName"] = name.into();
            }
        }
        sets.push(set);
    }
    out.features["alphaModes"] = alpha.into_iter().collect();
    out.features["normalMaps"] = normal_maps.into();
    out.features["srgbTextures"] = srgb.into_iter().collect();
    out.features["linearTextures"] = linear.into_iter().collect();
    if !baked_materials.is_empty() {
        out.features["lightmapMaterials"] = baked_materials.into();
    }
    if !diffuse_materials.is_empty() {
        out.features["diffuseTransmissionMaterials"] = diffuse_materials.into();
    }
    sets
}

impl Report {
    /// Son yan dosya veya doku hatasını onu kullanan ilk malzeme ve
    /// düğümle eşleştir. İkili bölüme ve dosya sistemine tekrar erişilmez.
    pub fn annotate_resource(&mut self, doc: &gltf::Document) {
        let Some(issue) = self.issues.last_mut() else {
            return;
        };
        let mut parts = issue["pointer"].as_str().unwrap_or("").split('/');
        let (Some(""), Some(kind), Some(n)) = (
            parts.next(),
            parts.next(),
            parts.next().and_then(|s| s.parse::<usize>().ok()),
        ) else {
            return;
        };
        let root = doc.as_json();
        let by_image = kind == "images";
        let image = match kind {
            "images" => n,
            "textures" => {
                let Some(texture) = root.textures.get(n) else {
                    return;
                };
                issue["texture"] = n.into();
                texture.source.value()
            }
            _ => return,
        };
        if image >= root.images.len() {
            return;
        }
        issue["image"] = image.into();
        if let Some(first) = root.textures.iter().position(|t| t.source.value() == image)
            && by_image
        {
            issue["texture"] = first.into();
        }
        // Eşleşme yalnız hata yolunda aranır. Harita adları ana denetimle ortaktır.
        let diffuse_materials = list(&self.features["diffuseTransmissionMaterials"]);
        for (m, material) in root.materials.iter().enumerate() {
            let Ok(data) = gltf::json::serialize::to_value(material) else {
                continue;
            };
            let coated = has_coat(&data);
            let translucent = diffuse_materials
                .binary_search_by_key(&Some(m), super::index)
                .is_ok();
            let Some((path, tex)) = MAPS.iter().find_map(|&(path, _)| {
                if !map_enabled(path, coated, translucent) {
                    return None;
                }
                let tex = super::index(&data.pointer(path)?["index"])?;
                let src = root.textures.get(tex)?.source.value();
                (src == image && (by_image || tex == n)).then_some((path, tex))
            }) else {
                continue;
            };
            issue["texture"] = tex.into();
            issue["material"] = m.into();
            issue["usagePointer"] = format!("/materials/{m}{path}").into();
            if let Some(name) = material.name.as_deref() {
                issue["materialName"] = name.into();
            }
            if let Some((id, node)) = root.nodes.iter().enumerate().find(|(_, node)| {
                node.mesh
                    .as_ref()
                    .and_then(|key| root.meshes.get(key.value()))
                    .is_some_and(|mesh| {
                        mesh.primitives
                            .iter()
                            .any(|p| p.material.as_ref().is_some_and(|key| key.value() == m))
                    })
            }) {
                issue["node"] = id.into();
                if let Some(name) = node.name.as_deref() {
                    issue["nodeName"] = name.into();
                }
            }
            break;
        }
    }
}
