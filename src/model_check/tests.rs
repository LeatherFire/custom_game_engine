use super::*;

#[test]
fn invalid_json_and_glb_lengths_stop_before_the_decoder() {
    assert_eq!(
        inspect("a.gltf", b"{").json()["issues"][0]["code"],
        "INVALID_JSON"
    );
    let mut header = *b"glTF\x02\0\0\0\0\0\0\0\x10\0\0\0JSON";
    for length in [0_u32, 11, 20, u32::MAX] {
        header[8..12].copy_from_slice(&length.to_le_bytes());
        let report = inspect("kisa.glb", &header);
        assert!(report.blocked());
        assert_eq!(report.json()["issues"][0]["code"], "INVALID_GLB");
    }
}

#[test]
fn declared_draco_is_unsupported_instead_of_a_missing_fallback() {
    let report = inspect(
        "box.gltf",
        br#"{
        "asset":{"version":"2.0"},
        "extensionsRequired":["KHR_draco_mesh_compression"],
        "extensionsUsed":["KHR_draco_mesh_compression"]
    }"#,
    );
    assert!(report.blocked());
    let json = report.json();
    assert_eq!(json["path"], "box.gltf");
    assert_eq!(json["status"], "error");
    assert_eq!(list(&json["issues"]).len(), 1);
    let issue = &json["issues"][0];
    assert_eq!(issue["pointer"], "/extensionsRequired/0");
    assert_eq!(issue["code"], "UNSUPPORTED_REQUIRED_EXTENSION");
    assert_eq!(
        json["features"]["compression"][0],
        "KHR_draco_mesh_compression"
    );
    assert!(report.summary().contains("KHR_draco_mesh_compression"));
}

#[test]
fn invalid_position_index_outside_the_selected_scene_is_also_detected() {
    let report = inspect(
        "bad.gltf",
        br#"{
        "asset":{"version":"2.0"},"scenes":[{}],
        "nodes":[{"mesh":0,"name":"Fincan"}],
        "meshes":[{"primitives":[{"attributes":{"POSITION":4294967295}}]}]
    }"#,
    );
    assert!(report.blocked());
    let json = report.json();
    let issue = &json["issues"][0];
    assert_eq!(issue["code"], "INVALID_INDEX");
    assert_eq!(issue["nodeName"], "Fincan");
    assert_eq!(
        issue["pointer"],
        "/meshes/0/primitives/0/attributes/POSITION"
    );
}

#[test]
fn optional_material_has_a_location_and_keeps_a_usable_fallback() {
    let report=inspect("yaprak.gltf",br#"{
        "asset":{"version":"2.0"},
        "extensionsUsed":["KHR_materials_diffuse_transmission"],
        "materials":[{"name":"Yaprak","alphaMode":"MASK","extensions":{"KHR_materials_diffuse_transmission":{}}}],
        "nodes":[{"scale":[1,-2,1]}]
    }"#);
    assert!(!report.blocked());
    let json = report.json();
    assert_eq!(json["status"], "warning");
    let issue = &json["issues"][0];
    assert_eq!(issue["material"], 0);
    assert_eq!(issue["materialName"], "Yaprak");
    assert_eq!(
        issue["usagePointer"],
        "/materials/0/extensions/KHR_materials_diffuse_transmission"
    );
    assert_eq!(json["features"]["scaledNodes"], 1);
    assert_eq!(json["features"]["mirroredNodes"], 1);
    assert_eq!(json["features"]["alphaModes"][0], "MASK");
}

#[test]
fn separate_uv_sets_are_reported_per_material_and_sampler_is_not_fatal() {
    let data = r#"{
        "asset":{"version":"2.0"},
        "textures":[{"source":0,"sampler":0},{"source":0}],
        "images":[{"uri":"a.png"}],"samplers":[{"wrapS":33071}],
        "materials":[{"name":"Stone",
            "pbrMetallicRoughness":{"baseColorTexture":{"index":0}},
            "normalTexture":{"index":1,"texCoord":1}
        }]
    }"#;
    let report = inspect("a.gltf", data.as_bytes());
    assert!(report.blocked() && report.summary().contains("UNSUPPORTED_UV_SETS"));
    let json = report.json();
    assert_eq!(json["issues"][0]["materialName"], "Stone");
    assert_eq!(json["issues"][1]["pointer"], "/materials/0/normalTexture");
    assert_eq!(json["features"]["srgbTextures"][0], 0);
    assert_eq!(json["features"]["linearTextures"][0], 1);
    let same = data.replace("\"texCoord\":1", "\"texCoord\":0");
    let ok = inspect("a.gltf", same.as_bytes());
    assert!(!ok.blocked());
    assert_eq!(ok.json()["issues"][0]["code"], "SAMPLER_OVERRIDE");
}

#[test]
fn invalid_images_do_not_reach_image_source() {
    for image in [
        "{}",
        r#"{"bufferView":0}"#,
        r#"{"uri":"a.png","bufferView":0,"mimeType":"image/png"}"#,
    ] {
        let data =
            format!(r#"{{"asset":{{"version":"2.0"}},"bufferViews":[{{}}],"images":[{image}]}}"#);
        let report = inspect("a.gltf", data.as_bytes());
        assert!(report.blocked());
        assert_eq!(report.json()["issues"][0]["code"], "INVALID_IMAGE_SOURCE");
    }
}

#[test]
fn built_in_models_preserve_their_load_paths() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut seen = 0;
    for dir in ["", "nature", "animation", "architecture", "car", "atelier"] {
        for file in std::fs::read_dir(assets.join(dir)).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "glb") {
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            let report = inspect(path.to_str().unwrap(), &bytes);
            assert!(!report.blocked(), "{}", report.summary());
            assert_eq!(report.json()["features"]["format"], "GLB");
            seen += 1;
        }
    }
    assert!(seen >= 20);
}

#[test]
fn annotate_links_the_referenced_texture_and_leaves_buffer_errors_alone() {
    let scene=gltf::Gltf::from_slice(br#"{
      "asset":{"version":"2.0"},
      "nodes":[{"mesh":0,"name":"Kaya"}],
      "images":[{"uri":"a.png"}],"textures":[{"source":0},{"source":0}],
      "materials":[{"name":"Granit","normalTexture":{"index":1}}],
      "buffers":[{"byteLength":36,"uri":"a.bin"}],
      "bufferViews":[{"byteLength":36,"buffer":0}],
      "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
      "meshes":[{"primitives":[{"attributes":{"POSITION":0},"material":0}]}]
    }"#).unwrap();
    let mut report = Report::new("a.gltf");
    for ptr in ["/images/0/uri", "/textures/1"] {
        report.error("E", ptr, "Hata", "Kaynağı denetleyin.");
        report.annotate_resource(&scene.document);
        let issue = report.issues.last().unwrap();
        assert_eq!(issue["image"], 0);
        assert_eq!(issue["texture"], 1);
        assert_eq!(issue["materialName"], "Granit");
        assert_eq!(issue["nodeName"], "Kaya");
        assert_eq!(issue["usagePointer"], "/materials/0/normalTexture");
    }
    report.error("B", "/buffers/0/uri", "Tampon eksik.", "Dizini denetleyin.");
    let before = report.json();
    report.annotate_resource(&scene.document);
    assert_eq!(report.json(), before);
}
