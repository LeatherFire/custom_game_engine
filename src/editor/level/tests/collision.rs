use super::*;

fn fixture() -> Version {
    Version {
        doc: Document::parse(
            r#"{"schema":1,"nodes":[{"id":"legacy","mesh":"box"},{"id":"decor","mesh":"sphere"}]}"#,
        )
        .unwrap(),
        selected: None,
        others: vec![],
        serials: Default::default(),
    }
}

#[test]
fn new_primitives_are_fixed_but_old_geometry_and_models_stay_visual() {
    let mut v = fixture();
    v.duplicate("legacy").unwrap();
    for (stem, mesh) in [
        ("box", Mesh::Box),
        ("sphere", Mesh::Sphere),
        ("model", Mesh::Model("assets/tree.glb".into())),
    ] {
        let mut node = Node::default();
        set_new_geometry(&mut node, mesh);
        v.add(stem, node);
    }
    v.duplicate("box-1").unwrap();
    let doc = Document::parse(&serde_json::to_string(&v.doc).unwrap()).unwrap();
    for id in ["box-1", "sphere-1", "box-2"] {
        let body = doc.nodes[doc.index(id).unwrap()].body.unwrap();
        assert!(!body.dynamic);
        assert_eq!(body.grip, 1.);
        assert!(body.box_size.is_none());
    }
    for id in ["legacy", "legacy-1", "decor", "model-1"] {
        assert!(doc.nodes[doc.index(id).unwrap()].body.is_none());
    }
}

#[test]
fn sphere_gizmo_keeps_world_diameter_through_a_scaled_parent() {
    let mut v = fixture();
    let mut group = Node::default();
    group.transform.scale = [2., 1., 0.5];
    v.add("group", group);
    let mut ball = Node::default();
    set_new_geometry(&mut ball, Mesh::Sphere);
    v.add("ball", ball);
    let id = "ball-1";
    v.doc.reparent(id, Some("group-1")).unwrap();
    let parent = v.doc.index("group-1").unwrap();
    v.doc.nodes[parent].transform.rotation = [0.173, 1.713, 0.286];
    let i = v.doc.index(id).unwrap();
    for dynamic in [false, true] {
        v.doc.nodes[i].body.as_mut().unwrap().dynamic = dynamic;
        for axis in 0..3 {
            let mut drag = editor_pose(v.doc.resolve().unwrap()[i].local());
            for diameter in [1.5, 0.75, 1., 1.000001] {
                drag.scale[axis] = diameter;
                v.move_world(id, drag).unwrap();
                let world = v.doc.resolve().unwrap()[i].scale;
                assert_eq!(world.as_vec3().to_array(), [diameter; 3]);
            }
        }
    }
    let mut drag = editor_pose(v.doc.resolve().unwrap()[i].local());
    drag.scale = [2.; 3];
    v.move_world(id, drag).unwrap();
    let resized = v.doc.nodes[i].transform;
    assert_eq!(resized.scale.map(|x| x as f32), [1., 2., 4.]);
    drag.scale = [1., 2., 3.];
    assert!(v.move_world(id, drag).is_err());
    assert_eq!(v.doc.nodes[i].transform, resized);
}

#[test]
fn box_colliders_and_visual_spheres_allow_independent_axes() {
    let mut v = fixture();
    let mut cube = Node::default();
    set_new_geometry(&mut cube, Mesh::Box);
    v.add("cube", cube);
    for id in ["cube-1", "decor"] {
        let i = v.doc.index(id).unwrap();
        let mut drag = editor_pose(v.doc.resolve().unwrap()[i].local());
        drag.scale = [1., 2., 3.];
        v.move_world(id, drag).unwrap();
        assert_eq!(v.doc.resolve().unwrap()[i].local().scale, [1., 2., 3.]);
    }
}
