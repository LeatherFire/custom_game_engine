use super::{Report, Value, index, list};
use std::collections::BTreeSet;

fn node_scale(node: &Value) -> (bool, bool, bool) {
    let scale = list(&node["scale"]);
    let matrix = list(&node["matrix"]);
    let value = |v: &Value| v.as_f64().unwrap_or(0.) as f32;
    let basis = if matrix.len() == 16 {
        glam::Mat3::from_mat4(glam::Mat4::from_cols_array(&std::array::from_fn(|i| {
            value(&matrix[i])
        })))
    } else if let [x, y, z] = scale {
        glam::Mat3::from_diagonal(glam::Vec3::new(value(x), value(y), value(z)))
    } else {
        return (false, false, false);
    };
    let d = basis.determinant();
    let scaled = [basis.x_axis, basis.y_axis, basis.z_axis]
        .iter()
        .any(|a| (a.length_squared() - 1.).abs() > 1e-5);
    (scaled, d < 0., d == 0.)
}

fn accessor_ok(a: &Value, kind: &str) -> bool {
    let element = a["componentType"].as_u64();
    let normalized = a["normalized"].as_bool().unwrap_or(false);
    let float = element == Some(5126) && !normalized;
    let packed = matches!(element, Some(5121 | 5123)) && normalized;
    let ty = &a["type"];
    match kind {
        "indices" => ty == "SCALAR" && !normalized && matches!(element, Some(5121 | 5123 | 5125)),
        "POSITION" | "NORMAL" => ty == "VEC3" && float,
        "TANGENT" => ty == "VEC4" && float,
        "COLOR_0" => (ty == "VEC3" || ty == "VEC4") && (float || packed),
        name if name.starts_with("TEXCOORD_") => ty == "VEC2" && (float || packed),
        _ => true,
    }
}

// mesh::load_document yalnız varsayılan sahneyi, seçim yoksa ilkini açar.
// Henüz doğrulanmamış bir belgeyi döngü veya bozuk indis olsa da güvenle tara.
pub(super) fn active(root: &Value) -> (Vec<Option<usize>>, Vec<bool>) {
    let nodes = list(&root["nodes"]);
    let meshes = list(&root["meshes"]);
    let scenes = list(&root["scenes"]);
    let scene = index(&root["scene"]).unwrap_or(0);
    let mut pending: Vec<_> = scenes
        .get(scene)
        .into_iter()
        .flat_map(|s| list(&s["nodes"]))
        .filter_map(index)
        .collect();
    let mut seen = vec![false; nodes.len()];
    let mut owners = vec![None; meshes.len()];
    while let Some(n) = pending.pop() {
        if n >= nodes.len() || std::mem::replace(&mut seen[n], true) {
            continue;
        }
        let node = &nodes[n];
        pending.extend(list(&node["children"]).iter().filter_map(index));
        if let Some(owner) = index(&node["mesh"]).and_then(|m| owners.get_mut(m))
            && (owner.is_none() || node.get("skin").is_some())
        {
            *owner = Some(n);
        }
    }
    // Sahne içermeyen, yalnız malzeme tanımlayan belgelerde tümünü denetle.
    let mut materials = vec![scenes.is_empty(); list(&root["materials"]).len()];
    for (mesh, owner) in meshes.iter().zip(&owners) {
        if owner.is_none() {
            continue;
        }
        for primitive in list(&mesh["primitives"]) {
            if let Some(used) = index(&primitive["material"]).and_then(|m| materials.get_mut(m)) {
                *used = true;
            }
        }
    }
    (owners, materials)
}

pub(super) fn scan(
    out: &mut Report,
    root: &Value,
    mat_sets: &[Option<u64>],
    selected: &[Option<usize>],
) {
    let nodes = list(&root["nodes"]);
    let meshes = list(&root["meshes"]);
    // Sahnenin dışındaki bir primitive de gltf-rs doğrulamasında POSITION
    // indisiyle doğrudan erişiliyor. Bütün indisleri okumadan önce sına.
    let mut owners = selected.to_vec();
    let mut scaled = 0;
    let mut mirrored = 0;
    if let Some(scene) = root.get("scene") {
        out.reference(root, "scenes", scene, "/scene");
    }
    for (i, scene) in list(&root["scenes"]).iter().enumerate() {
        for (k, n) in list(&scene["nodes"]).iter().enumerate() {
            out.reference(root, "nodes", n, &format!("/scenes/{i}/nodes/{k}"));
        }
    }
    for (n, node) in nodes.iter().enumerate() {
        let first_issue = out.issues.len();
        if let Some(mesh) = node.get("mesh")
            && let Some(m) = out.reference(root, "meshes", mesh, &format!("/nodes/{n}/mesh"))
        {
            owners[m].get_or_insert(n);
        }
        for (k, child) in list(&node["children"]).iter().enumerate() {
            out.reference(root, "nodes", child, &format!("/nodes/{n}/children/{k}"));
        }
        let (scale, mirror, collapsed) = node_scale(node);
        scaled += usize::from(scale);
        mirrored += usize::from(mirror);
        if collapsed && node.get("skin").is_none() {
            out.warn(
                "SINGULAR_NODE",
                &format!("/nodes/{n}"),
                "Dönüşüm bir ekseni sıfıra indiriyor. Yüzeyler görünmeyebilir.",
                "Düğümün ve üst düğümlerin ölçeklerini kontrol edin.",
            );
        }
        for d in &mut out.issues[first_issue..] {
            d["node"] = n.into();
            if let Some(name) = node["name"].as_str() {
                d["nodeName"] = name.into();
            }
        }
    }
    let mut sets = BTreeSet::new();
    let mut primitives = 0;
    let mut normals = 0;
    let mut tangents = 0;
    for (m, mesh) in meshes.iter().enumerate() {
        let node = selected[m].map(|n| &nodes[n]);
        for (p, primitive) in list(&mesh["primitives"]).iter().enumerate() {
            let path = format!("/meshes/{m}/primitives/{p}");
            let first_issue = out.issues.len();
            let attrs = &primitive["attributes"];
            let mode = primitive["mode"].as_u64().unwrap_or(4);
            if node.is_some()
                && mode != 4
                && !node.is_some_and(|n| mode == 0 && n["extensions"].get("LUMA_sea").is_some())
            {
                out.error(
                    "UNSUPPORTED_PRIMITIVE",
                    &path,
                    "Bu geometri üçgenlerden oluşmuyor.",
                    "Ağı üçgenlere ayırarak dışa aktarın.",
                );
            }
            let material = primitive
                .get("material")
                .and_then(|mat| out.reference(root, "materials", mat, &format!("{path}/material")));
            if node.is_some()
                && let Some(uv) = material.and_then(|i| mat_sets[i])
                && attrs.get(format!("TEXCOORD_{uv}")).is_none()
            {
                out.error(
                    "MISSING_TEXCOORD",
                    &format!("{path}/attributes"),
                    &format!("Malzemenin istediği TEXCOORD_{uv} eksik."),
                    "Dokuya karşılık gelen UV kümesini dışa aktarın.",
                );
            }
            if let (Some(owner), Some(index)) = (node, material)
                && root["materials"][index]["extensions"]
                    .get(crate::mesh::lightmap::NAME)
                    .is_some()
            {
                if attrs.get("TEXCOORD_1").is_none() || attrs.get("NORMAL").is_none() {
                    out.error(
                        "MISSING_LIGHTMAP_ATTRIBUTE",
                        &format!("{path}/attributes"),
                        "Sabit ışığın yüzey koordinatları veya normalleri yok.",
                        "Ayrılmış TEXCOORD_1 ve NORMAL alanlarını birlikte dışa aktarın.",
                    );
                }
                if owner.get("skin").is_some() || owner["extensions"].get("LUMA_terrain").is_some()
                {
                    out.error("NONRIGID_LIGHTMAP",&path,
                        "Sabit ışık haritası yalnız katı ağlarda destekleniyor.",
                        "Hareketli iskeletten veya bölgesel araziden LUMA_lightmap uzantısını kaldırın.");
                }
            }
            if attrs.get("POSITION").is_none() {
                out.error(
                    "MISSING_POSITION",
                    &format!("{path}/attributes"),
                    "Geometrinin konum verisi eksik.",
                    "POSITION alanı ekleyin.",
                );
            }
            let pos_count = index(&attrs["POSITION"])
                .and_then(|i| root["accessors"].get(i))
                .and_then(|a| a["count"].as_u64());
            for (key, value) in attrs
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| (k.as_str(), v))
                .chain(primitive.get("indices").map(|v| ("indices", v)))
            {
                let ptr = if key == "indices" {
                    format!("{path}/indices")
                } else {
                    format!(
                        "{path}/attributes/{}",
                        key.replace('~', "~0").replace('/', "~1")
                    )
                };
                let Some(a) = out.reference(root, "accessors", value, &ptr) else {
                    continue;
                };
                let attr = &root["accessors"][a];
                if !accessor_ok(attr, key) {
                    out.error(
                        "INVALID_ACCESSOR_FORMAT",
                        &ptr,
                        &format!(
                            "{key} için veri biçimi geçersiz veya desteklenmiyor (accessors/{a})."
                        ),
                        "Bileşen türünü, boyutu ve normalleştirme işaretini kontrol edin.",
                    );
                }
                if key != "indices" && attr["count"].as_u64() != pos_count && pos_count.is_some() {
                    out.error(
                        "ATTRIBUTE_COUNT_MISMATCH",
                        &ptr,
                        "Köşe sayısı POSITION ile eşleşmiyor.",
                        "Bütün köşe verilerini aynı sayıda dışa aktarın.",
                    );
                }
                if let Some(uv) = key
                    .strip_prefix("TEXCOORD_")
                    .and_then(|s| s.parse::<u32>().ok())
                {
                    sets.insert(uv);
                }
            }
            if node.is_some() && !list(&primitive["targets"]).is_empty() {
                let severity = if node.is_some_and(|n| n.get("skin").is_some()) {
                    "error"
                } else {
                    "warning"
                };
                out.issue(
                    severity,
                    "MORPH_TARGETS_UNSUPPORTED",
                    &format!("{path}/targets"),
                    "Şekil hedefleri uygulanmıyor.",
                    "Gerekli pozu sabit geometriye aktarın.",
                );
            }
            primitives += 1;
            normals += usize::from(attrs.get("NORMAL").is_some());
            tangents += usize::from(attrs.get("TANGENT").is_some());
            for d in &mut out.issues[first_issue..] {
                if let Some(n) = owners[m] {
                    d["node"] = n.into();
                    if let Some(name) = nodes[n]["name"].as_str() {
                        d["nodeName"] = name.into();
                    }
                }
                if let Some(i) = material {
                    d["material"] = i.into();
                }
            }
        }
    }
    if !list(&root["animations"]).is_empty() && nodes.iter().all(|n| n.get("skin").is_none()) {
        out.warn(
            "UNSKINNED_ANIMATION",
            "/animations",
            "İskeletsiz düğüm animasyonu oynatılmıyor.",
            "Sabit pozu kontrol edin veya iskeletli klip kullanın.",
        );
    }
    out.features["uvSets"] = sets.into_iter().collect();
    out.features["primitives"] = primitives.into();
    out.features["normalPrimitives"] = normals.into();
    out.features["tangentPrimitives"] = tangents.into();
    out.features["scaledNodes"] = scaled.into();
    out.features["mirroredNodes"] = mirrored.into();
}

#[test]
fn only_selected_scene_requires_renderable_meshes_and_textures() {
    let data = r#"{
        "asset":{"version":"2.0"},"scene":1,
        "scenes":[{"nodes":[0]},{"nodes":[1]}],
        "nodes":[{"mesh":0},{"children":[2]},{"mesh":1}],
        "buffers":[{"byteLength":60,"uri":"mesh.bin"}],
        "bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":24}],
        "accessors":[
            {"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]},
            {"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"}
        ],
        "meshes":[
            {"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":1,"TEXCOORD_1":1},"material":0,"mode":3}]},
            {"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":1},"material":1}]}
        ],
        "materials":[
            {"pbrMetallicRoughness":{"baseColorTexture":{"index":1}},"normalTexture":{"index":1,"texCoord":1}},
            {"pbrMetallicRoughness":{"baseColorTexture":{"index":0}}}
        ],
        "textures":[{"source":1},{"source":0}],
        "images":[{"uri":"unused.png"},{"uri":"needed.png"}]
    }"#;
    gltf::Gltf::from_slice(data.as_bytes()).unwrap();
    let report = super::inspect("scenes.gltf", data.as_bytes());
    assert!(!report.blocked(), "{}", report.summary());
    assert!(!report.uses_image(0));
    assert!(report.uses_image(1));

    let first = data.replace(r#""scene":1,"#, "");
    let report = super::inspect("scenes.gltf", first.as_bytes());
    assert!(report.uses_image(0));
    assert!(!report.uses_image(1));
    for code in ["UNSUPPORTED_PRIMITIVE", "UNSUPPORTED_UV_SETS"] {
        assert!(report.issues.iter().any(|issue| issue["code"] == code));
    }
}
