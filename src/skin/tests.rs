use super::*;
use crate::mesh;

// An indexed triangle with no normals. One material is reused by a static
// instance, two different skeletons and a second primitive on the first skin.
const MODEL: &str = r#"{
  "asset":{"version":"2.0"},
  "scenes":[{"nodes":[0,3,4,5]}],
  "nodes":[
    {"translation":[1,0,0],"children":[1]},
    {"translation":[0,1,0],"children":[2]},
    {"translation":[0,1,0]},
    {"mesh":0,"translation":[30,0,0],"skin":0},
    {"mesh":1,"translation":[40,0,0]},
    {"mesh":0,"skin":1}
  ],
  "skins":[{"joints":[2,1],"inverseBindMatrices":6},{"joints":[1,2]}],
  "materials":[{},{}],
  "meshes":[{"primitives":[
    {"attributes":{"POSITION":0,"JOINTS_0":1,"WEIGHTS_0":2},"indices":3,"material":0},
    {"attributes":{"POSITION":0,"JOINTS_0":1,"WEIGHTS_0":2},"indices":3,"material":1}
  ]},{"primitives":[{"attributes":{"POSITION":0},"indices":3,"material":0}]}],
  "animations":[{"name":"Move",
    "channels":[{"sampler":0,"target":{"node":0,"path":"translation"}}],
    "samplers":[{"input":4,"output":5}]
  }],
  "buffers":[{"uri":"test.bin","byteLength":224}],
  "bufferViews":[{"buffer":0,"byteLength":224}],
  "accessors":[
    {"bufferView":0,"componentType":5126,"type":"VEC3","count":3,"min":[0,0,0],"max":[1,1,0]},
    {"bufferView":0,"byteOffset":36,"componentType":5121,"type":"VEC4","count":3},
    {"bufferView":0,"byteOffset":48,"componentType":5121,"type":"VEC4","normalized":true,"count":3},
    {"bufferView":0,"byteOffset":60,"componentType":5121,"type":"SCALAR","count":3},
    {"bufferView":0,"byteOffset":64,"componentType":5126,"type":"SCALAR","count":2,"min":[0],"max":[2]},
    {"bufferView":0,"byteOffset":72,"componentType":5126,"type":"VEC3","count":2},
    {"bufferView":0,"byteOffset":96,"componentType":5126,"type":"MAT4","count":2}
  ]
}"#;

fn bytes() -> Vec<u8> {
    let mut bytes = bytemuck::cast_slice(&[0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]).to_vec();
    bytes.extend([0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend([128, 127, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0]);
    bytes.extend([1, 2, 0, 0]);
    bytes.extend_from_slice(bytemuck::cast_slice(&[0_f32, 2., 1., 0., 0., 5., 0., 0.]));
    for y in [-2., -1.] {
        bytes.extend_from_slice(bytemuck::bytes_of(&Mat4::from_translation(Vec3::new(
            -1., y, 0.,
        ))));
    }
    bytes
}

fn load(model: &str, data: Vec<u8>) -> Result<Vec<mesh::Mesh>, String> {
    mesh::load(model.as_bytes(), |_| Some(data.clone()))
}

#[test]
fn shared_rig_keeps_static_batches_and_flat_vertex_weights_separate() {
    let meshes = load(MODEL, bytes()).unwrap();
    assert_eq!(meshes.len(), 5);
    assert!(meshes[0].skin.is_none());
    assert_eq!(meshes[0].vertices[0].position, [41., 0., 0.]);
    assert_eq!(meshes[1].vertices[0].position, [1., 0., 0.]);
    let skin = meshes[1].skin.as_ref().unwrap();
    let other = meshes[2].skin.as_ref().unwrap();
    assert!(Arc::ptr_eq(
        &skin.rig,
        &meshes[3].skin.as_ref().unwrap().rig
    ));
    assert!(!Arc::ptr_eq(&skin.rig, &other.rig));
    assert_eq!(skin.weights.len(), 3);
    assert_eq!(skin.weights[0].joints[0], 1);
    assert_eq!(skin.weights[2].weights[0], 128. / 255.);
    let mut pose = Vec::new();
    other.rig.sample(None, 0., &mut pose).unwrap();
    assert_eq!(pose[1].transform_point3(Vec3::ZERO), Vec3::new(1., 2., 0.));
}

#[test]
fn gltf_rest_pose_and_animated_parent_respect_inverse_binds() {
    let meshes = load(MODEL, bytes()).unwrap();
    let rig = &meshes[1].skin.as_ref().unwrap().rig;
    let mut a = Vec::new();
    let mut b = Vec::new();
    assert_eq!(rig.duration("Move"), Some(2.));
    rig.sample(None, 1., &mut a).unwrap();
    assert_eq!(a, [Mat4::IDENTITY; 2]);
    rig.sample(Some("Move"), 1., &mut a).unwrap();
    rig.sample(Some("Move"), 4., &mut b).unwrap();
    assert_eq!(a, [Mat4::from_translation(Vec3::X * 2.); 2]);
    assert_eq!(b, [Mat4::from_translation(Vec3::X * 4.); 2]);
    rig.sample(Some("Move"), -1., &mut b).unwrap();
    assert_eq!(b, [Mat4::IDENTITY; 2]);
    assert!(rig.sample(Some("unknown"), 1., &mut b).is_err());
    assert!(rig.sample(Some("Move"), f32::NAN, &mut b).is_err());
}

#[test]
fn invalid_skin_and_clip_data_returns_an_error() {
    for (offset, value, message) in [
        (36, 2, "JOINTS_0"),
        (37, 0, "Duplicate"),
        (48, 126, "WEIGHTS_0"),
        (52, 0, "WEIGHTS_0"),
        (71, 0, "key times"),
    ] {
        let mut data = bytes();
        data[offset] = value;
        assert!(load(MODEL, data).err().unwrap().contains(message));
    }
    for (src, dst) in [
        ("\"node\":0", "\"node\":6"),
        ("translation\"", "bad\""),
        ("\"WEIGHTS_0\":2", "\"WEIGHTS_0\":2,\"JOINTS_1\":1"),
        ("\"joints\":[2,1]", "\"joints\":[1,1]"),
    ] {
        assert!(load(&MODEL.replace(src, dst), bytes()).is_err());
    }
}

#[test]
fn step_spherical_and_cubic_tracks_use_gltf_timing() {
    let mut track = Track {
        node: 0,
        property: Property::Scale,
        interpolation: Interpolation::Step,
        times: vec![1., 3.],
        values: vec![Vec4::ZERO, Vec4::X],
    };
    assert_eq!(track.value(2.99), Vec4::ZERO);
    assert_eq!(track.value(3.), Vec4::X);
    track.interpolation = Interpolation::CubicSpline;
    track.values = vec![
        Vec4::ZERO,
        Vec4::ZERO,
        Vec4::X,
        Vec4::ZERO,
        Vec4::X,
        Vec4::ZERO,
    ];
    assert_eq!(track.value(2.), Vec4::X * 0.75);
    track.interpolation = Interpolation::Linear;
    track.property = Property::Rotation;
    track.values = vec![Vec4::W, -Vec4::from(Quat::from_rotation_z(1.6))];
    let q = Quat::from_vec4(track.value(1.5));
    assert!(q.abs_diff_eq(Quat::from_rotation_z(0.4), 0.00001));
}

#[test]
fn crane_matches_three_js_between_keys_and_across_the_loop() {
    let data = std::fs::read("assets/animation/crane.glb").unwrap();
    let meshes = mesh::load(&data, |_| None).unwrap();
    let rig = &meshes[0].skin.as_ref().unwrap().rig;
    assert_eq!(rig.joint_count(), 14);
    let mut pose = Vec::new();
    rig.sample(None, 0., &mut pose).unwrap();
    assert!(pose.iter().all(|m| m.abs_diff_eq(Mat4::IDENTITY, 1e-6)));
    // Three.js GLTFLoader + AnimationMixer, Box3.setFromObject(scene, true)
    // at frame 19 of 96 in scripts/crane.mjs, halfway between keys 9 and 10.
    for (clip, duration, min, max) in [
        (
            "Flight",
            2.,
            [-1.693508, -0.266744, -1.556565],
            [1.632052, 1.142339, 1.475309],
        ),
        (
            "Glide",
            4.,
            [-1.9475, -0.209951, -1.552832],
            [1.917984, 0.582911, 1.475286],
        ),
    ] {
        assert_eq!(rig.duration(clip), Some(duration));
        rig.sample(Some(clip), 0., &mut pose).unwrap();
        let start = pose.clone();
        rig.sample(Some(clip), duration, &mut pose).unwrap();
        assert!(pose.iter().zip(start).all(|(a, b)| a.abs_diff_eq(b, 1e-6)));
        rig.sample(Some(clip), duration * 19. / 96., &mut pose)
            .unwrap();
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = -low;
        for mesh in &meshes {
            let skin = mesh.skin.as_ref().unwrap();
            assert!(Arc::ptr_eq(&skin.rig, rig));
            assert_eq!(skin.weights.len(), mesh.vertices.len());
            for (v, w) in mesh.vertices.iter().zip(&skin.weights) {
                let mut p = Vec3::ZERO;
                for (index, weight) in w.joints.into_iter().zip(w.weights) {
                    p += pose[index as usize].transform_point3(v.position.into()) * weight;
                }
                low = low.min(p);
                high = high.max(p);
            }
        }
        assert!(low.abs_diff_eq(min.into(), 1e-5), "{clip}: {low}");
        assert!(high.abs_diff_eq(max.into(), 1e-5), "{clip}: {high}");
    }
}

// Retain the indexed fixture's two palettes. Give the second skin its own
// shorter node chain so an interrupted blend cannot share per-node snapshots.
fn transition_rigs() -> [Arc<Rig>; 2] {
    use gltf::json::{Value, deserialize::from_str};
    let mut doc: Value = from_str(MODEL).unwrap();
    doc["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(6.into());
    let nodes = doc["nodes"].as_array_mut().unwrap();
    nodes.push(from_str(r#"{"translation":[-2,0,0],"children":[7]}"#).unwrap());
    nodes.push(from_str(r#"{"translation":[0,3,0]}"#).unwrap());
    doc["skins"][1]["joints"] = from_str("[6,7]").unwrap();

    // Use the negative representation of +120 degrees. The long arc would
    // turn the limb clockwise and matrix interpolation would shrink its length.
    let mut data = bytes();
    let q = -Quat::from_rotation_z(2. * std::f32::consts::FRAC_PI_3);
    data.extend_from_slice(bytemuck::cast_slice(&[q.to_array(); 2]));
    data.extend_from_slice(bytemuck::cast_slice(&[[3_f32, 1., 1.]; 2]));
    doc["buffers"][0]["byteLength"] = data.len().into();
    doc["bufferViews"][0]["byteLength"] = data.len().into();
    for (offset, shape) in [(224, "VEC4"), (256, "VEC3")] {
        let mut accessor = doc["accessors"][5].clone();
        accessor["byteOffset"] = offset.into();
        accessor["type"] = shape.into();
        doc["accessors"].as_array_mut().unwrap().push(accessor);
    }
    doc["animations"].as_array_mut().unwrap().push(
        from_str(
            r#"{
        "name":"Turn",
        "channels":[
            {"sampler":0,"target":{"node":1,"path":"rotation"}},
            {"sampler":1,"target":{"node":1,"path":"scale"}},
            {"sampler":2,"target":{"node":6,"path":"translation"}}
        ],
        "samplers":[{"input":4,"output":7},{"input":4,"output":8},{"input":4,"output":5}]
    }"#,
        )
        .unwrap(),
    );
    let meshes = load(&doc.to_string(), data).unwrap();
    [1, 2].map(|i| Arc::clone(&meshes[i].skin.as_ref().unwrap().rig))
}

fn evaluate(rig: &Rig, playback: &Playback, index: usize) -> Vec<Mat4> {
    let mut result = Vec::new();
    rig.evaluate(playback.pose(index, 0.), &mut result).unwrap();
    result
}

#[test]
fn fade_rotates_the_child_on_an_arc_and_fills_missing_channels_from_rest() {
    let [rig, _] = transition_rigs();
    let mut player = Playback::new(Some("Move".into()), 0.5, 1., true);
    player.request("Turn".into(), 1.);
    player.prepare(std::iter::once(rig.as_ref())).unwrap();
    for i in 0..=4 {
        let t = i as f32 * 0.25;
        let weight = t * t * (3. - 2. * t);
        let angle = 2. * std::f32::consts::FRAC_PI_3 * weight;
        let matrices = evaluate(&rig, &player, 0);
        // Joint order is tip, pivot. Undo the inverse binds at their bind points.
        let pivot = matrices[1].transform_point3(Vec3::new(1., 1., 0.));
        let tip = matrices[0].transform_point3(Vec3::new(1., 2., 0.));
        // Only Move animates X. Turn omits it, so X approaches the rest value 1.
        let x = 1. + 2. * (0.5 + t) * (1. - weight);
        assert!(pivot.abs_diff_eq(Vec3::new(x, 1., 0.), 1e-5));
        let (s, c) = angle.sin_cos();
        assert!((tip - pivot).abs_diff_eq(Vec3::new(-s, c, 0.), 1e-5));
        // Only Turn animates local scale. The parent's rotation applies after it.
        let axis = matrices[1].transform_vector3(Vec3::X);
        assert!(axis.abs_diff_eq(Vec3::new(c, s, 0.) * (1. + 2. * weight), 1e-5));
        player.advance(0.25);
    }
}

#[test]
fn play_from_rest_and_reselecting_the_same_clip_do_not_restart_a_fade() {
    let [rig, _] = transition_rigs();
    let mut player = Playback::new(None, 0., 1., true);
    let rigs = std::iter::once(rig.as_ref());
    player.request("Turn".into(), 1.);
    player.prepare(rigs.clone()).unwrap();
    assert_eq!(evaluate(&rig, &player, 0), [Mat4::IDENTITY; 2]);
    player.advance(0.5);
    let mid = evaluate(&rig, &player, 0);
    let key = player.key();
    player.request("Turn".into(), 0.);
    player.prepare(rigs.clone()).unwrap();
    assert!(key == player.key());
    assert_eq!(evaluate(&rig, &player, 0), mid);
    assert!(player.pose(0, 0.).mix.is_some());
    player.request("Missing".into(), 0.5);
    assert!(player.prepare(rigs).is_err());
    assert!(key == player.key());
    player.advance(0.5);
    assert!(player.pose(0, 0.).mix.is_none());
    assert_eq!(player.pose(0, 0.).target.time, 1.);
    assert_ne!(evaluate(&rig, &player, 0), mid);
}

#[test]
fn immediate_cut_cancels_the_mix_and_inherits_speed_loop_and_pause() {
    let [rig, _] = transition_rigs();
    for (speed, repeat, expected) in [(2., true, 0.5), (2., false, 2.), (0., true, 0.)] {
        let mut player = Playback::new(Some("Move".into()), 0.25, speed, repeat);
        let rigs = std::iter::once(rig.as_ref());
        player.request("Turn".into(), 1.);
        player.prepare(rigs.clone()).unwrap();
        player.advance(0.5);
        let key = player.key();
        player.request("Move".into(), 0.);
        player.prepare(rigs.clone()).unwrap();
        assert!(player.key() != key);
        assert!(player.pose(0, 0.).mix.is_none());
        assert_eq!(evaluate(&rig, &player, 0), [Mat4::IDENTITY; 2]);
        player.advance(1.25);
        let key = player.key();
        player.request("Move".into(), 1.);
        player.prepare(rigs).unwrap();
        assert!(player.key() == key);
        assert_eq!(player.pose(0, 0.).target.time, expected);
        let translation = Mat4::from_translation(Vec3::X * (2. * expected));
        assert_eq!(evaluate(&rig, &player, 0), [translation; 2]);
    }
}

#[test]
fn interrupted_fade_preserves_each_skeleton_and_resumes_the_outgoing_clock() {
    let rigs = transition_rigs();
    let mut player = Playback::new(Some("Move".into()), 0.75, 1., true);
    player.request("Turn".into(), 1.);
    player.prepare(rigs.iter().map(Arc::as_ref)).unwrap();
    player.advance(0.5);
    let before = [0, 1].map(|i| evaluate(&rigs[i], &player, i));
    // The shorter skeleton translates from its own rest X (-2) toward Turn (2).
    assert!(
        before[1][1]
            .transform_point3(Vec3::ZERO)
            .abs_diff_eq(Vec3::Y * 3., 1e-6)
    );
    player.request("Move".into(), 0.5);
    player.prepare(rigs.iter().map(Arc::as_ref)).unwrap();
    for (i, rig) in rigs.iter().enumerate() {
        assert_eq!(evaluate(rig, &player, i), before[i]);
    }
    player.advance(0.5);
    for (i, rig) in rigs.iter().enumerate() {
        let mut expected = Vec::new();
        rig.sample(Some("Move"), 1.75, &mut expected).unwrap();
        assert_eq!(evaluate(rig, &player, i), expected);
    }
}

#[test]
fn audio_uses_the_pose_clock_and_smoothstep_through_two_reversals() {
    let [rig, _] = transition_rigs();
    let rigs = std::iter::once(rig.as_ref());
    let mut p = Playback::new(Some("Move".into()), 1.5, 2., true);
    assert_eq!(p.audio("Move"), None); // No loaded clip yet.
    p.prepare(rigs.clone()).unwrap();
    p.advance(0.5);
    assert_eq!(p.audio("Move"), Some((0.5, 2., 1.)));
    p.request("Turn".into(), 0.5);
    p.prepare(rigs.clone()).unwrap();
    assert_eq!(p.audio("Turn"), Some((0., 2., 0.)));
    p.advance(0.125);
    let pose = p.pose(0, 0.);
    let weight = pose.mix.unwrap().1;
    assert_eq!(weight, 0.15625);
    assert_eq!(p.audio("Move"), Some((0.75, 2., 1. - weight)));
    assert_eq!(p.audio("Turn"), Some((0.25, 2., weight)));

    for (target, duration) in [("Move", 0.5), ("Turn", 0.25)] {
        let before = [p.audio("Move"), p.audio("Turn")];
        p.request(target.into(), duration);
        p.prepare(rigs.clone()).unwrap();
        assert_eq!([p.audio("Move"), p.audio("Turn")], before);
        assert_eq!(p.pose(0, 0.).target.time, p.audio(target).unwrap().0 as f32);
        p.advance(0.25);
        if target == "Move" {
            assert_eq!(p.audio("Move"), Some((1.25, 2., 0.921875)));
            assert_eq!(p.audio("Turn"), Some((0.75, 2., 0.078125)));
        }
    }
    assert_eq!(p.audio("Turn"), Some((1.25, 2., 1.)));
    assert_eq!(p.audio("Move"), None);
    p.request("Move".into(), 0.);
    p.prepare(rigs).unwrap();
    assert_eq!(p.audio("Move"), Some((0., 2., 1.)));
    assert_eq!(p.audio("Turn"), None);
}

#[test]
fn audio_stops_at_one_shot_end_and_stays_silent_on_pause_or_rest() {
    let [rig, _] = transition_rigs();
    let rigs = std::iter::once(rig.as_ref());
    let mut p = Playback::new(Some("Move".into()), 1.5, 1., false);
    p.prepare(rigs.clone()).unwrap();
    p.advance(0.5);
    assert_eq!(p.audio("Move"), Some((2., 0., 1.)));
    p.advance(5.);
    assert_eq!(p.audio("Move"), Some((2., 0., 1.)));
    p.invalid = true;
    assert!(p.audio("Move").is_none());
    p.reset_to_rest();
    assert!(p.audio("Move").is_none());
    let mut paused = Playback::new(Some("Turn".into()), 0.75, 0., true);
    paused.prepare(rigs).unwrap();
    paused.advance(4.);
    assert_eq!(paused.audio("Turn"), Some((0.75, 0., 1.)));
    assert!(paused.audio("Unknown").is_none());
}
