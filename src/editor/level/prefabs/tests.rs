use super::*;

fn setup() -> (Version, Document) {
    let mut v = Version {
        doc: Document::parse(
            r#"{"schema":1,"nodes":[
        {"id":"seat","parent":"left","transform":{"position":[1,0,0]},"mesh":"box","material":{}},
        {"id":"left","parent":"house"},
        {"id":"right","parent":"house","transform":{"position":[10,0,0]}},
        {"id":"house","transform":{"position":[100000,1,2]}}
    ]}"#,
        )
        .unwrap(),
        selected: Some("house".into()),
        others: vec![],
        serials: Default::default(),
    };
    let source = extract(&mut v, "house", "Home", None).unwrap();
    (v, source)
}

fn refresh(v: &mut Version, doc: &Document) -> Vec<merge::Row> {
    let link = v.doc.nodes[v.doc.index("house").unwrap()]
        .prefab
        .clone()
        .unwrap();
    let mut changes = vec![];
    merge::update(v, "house", &link, doc, &mut changes).unwrap();
    let bytes = serde_json::to_string(&v.doc).unwrap();
    assert_eq!(Document::parse(&bytes).unwrap(), v.doc);
    changes
}

#[test]
fn prefab_preserves_reparented_pose_in_one_coordinate_space() {
    let (mut v, mut source) = setup();
    v.doc.nodes[0].transform.position[0] = 2.;
    source.reparent("seat", Some("right")).unwrap();
    source.nodes[0].name = "Seat A".into();
    let before = v.doc.resolve().unwrap()[0];
    let rows = refresh(&mut v, &source);
    assert!(rows.iter().any(|r| r.kind == merge::Kind::Conflict));
    assert_eq!(v.doc.resolve().unwrap()[0], before);
    assert_eq!(v.doc.nodes[0].name, "Seat A");
    assert_eq!(v.doc.nodes[0].parent.as_deref(), Some("left"));
    let stable = v.doc.clone();
    refresh(&mut v, &source);
    assert_eq!(v.doc, stable);
}

#[test]
fn prefab_local_deletion_blocks_new_descendants_without_stranding_existing_children() {
    let (mut v, mut source) = setup();
    v.doc.nodes.retain(|n| n.id != "right");
    source.nodes.push(Node {
        id: "under".into(),
        parent: Some("right".into()),
        ..Default::default()
    });
    source.reparent("seat", Some("under")).unwrap();
    source.nodes[0].name = "Seat B".into();
    let before = v.doc.resolve().unwrap()[0];
    let rows = refresh(&mut v, &source);
    assert!(rows.iter().any(|r| r.kind == merge::Kind::Conflict));
    assert_eq!(v.doc.nodes.len(), 3);
    assert_eq!(v.doc.resolve().unwrap()[0], before);
    assert_eq!(v.doc.nodes[0].name, "Seat B");
    let link = v.doc.nodes[2].prefab.as_ref().unwrap();
    assert_eq!(link.members.len(), 5);
    let stable = v.doc.clone();
    refresh(&mut v, &source);
    assert_eq!(v.doc, stable);
}

#[test]
fn prefab_removed_parent_keeps_local_attachment_while_unmodified_parts_retire() {
    let (mut v, mut source) = setup();
    v.doc.nodes.push(Node {
        id: "lamp".into(),
        parent: Some("left".into()),
        ..Default::default()
    });
    source.nodes.retain(|n| n.id == "house");
    let rows = refresh(&mut v, &source);
    assert!(
        rows.iter()
            .any(|r| r.kind == merge::Kind::Conflict && r.path == "left")
    );
    assert!(v.doc.index("right").is_err() && v.doc.index("seat").is_err());
    assert!(v.doc.index("lamp").is_ok() && v.doc.index("left").is_ok());
    let i = v.doc.index("house").unwrap();
    let link = v.doc.nodes[i].prefab.clone().unwrap();
    let out = extract(&mut v, "house", "Home", Some(&link)).unwrap();
    assert!(out.index("lamp").is_ok() && out.index("left").is_ok());
    assert_eq!(root(&out.nodes).unwrap().transform.position, [0.; 3]);
}

#[test]
fn prefab_placement_override_axis_and_new_source_member_are_independent() {
    let (mut v, mut source) = setup();
    v.doc.nodes[0].transform.position = [2., 0., 0.];
    source.nodes[0].transform.position = [1., 5., 0.];
    source.nodes.push(Node {
        id: "lamp".into(),
        parent: Some("seat".into()),
        ..Default::default()
    });
    source.nodes.reverse();
    let original = v.doc.clone();
    let mut next = fork(&v);
    let rows = refresh(&mut next, &source);
    assert!(rows.iter().all(|r| r.kind != merge::Kind::Conflict));
    assert_eq!(next.doc.nodes[0].transform.position, [2., 5., 0.]);
    assert_eq!(
        next.doc.nodes.last().unwrap().parent.as_deref(),
        Some("seat")
    );
    assert!(v.serials.borrow().next.is_empty());
    assert_eq!(original, v.doc);
}

#[test]
fn prefab_moved_member_and_unrelated_objects_stay_untouched() {
    let (mut v, mut source) = setup();
    v.doc.reparent("seat", None).unwrap();
    let before = v.doc.nodes[0].clone();
    source.nodes[0].name = "Different".into();
    refresh(&mut v, &source);
    assert_eq!(v.doc.nodes[0], before);
    let link = v.doc.nodes[3].prefab.clone().unwrap();
    assert!(extract(&mut v, "house", "Home", Some(&link)).is_err());
}

#[test]
fn prefab_stale_source_prevents_publishing_and_locked_member_blocks_preview() {
    let dir = super::super::tests::sandbox("prefab-prepare");
    files::create(&dir, "main").unwrap();
    let mut l = Level::open(&dir, "main").unwrap();
    let (v, mut source) = setup();
    l.current = v;
    store::write(&l.source, "Home", &source, None).unwrap();
    let prev = store::read(&l.source, "Home").unwrap().1;
    source.nodes[0].name = "External".into();
    store::write(&l.source, "Home", &source, Some(&prev)).unwrap();
    assert!(l.prepare("house".into(), true, false).is_err());
    assert!(l.prepare("house".into(), false, false).is_ok());
    l.change_filter(FilterAction::Lock(0));
    assert!(l.prepare("house".into(), false, false).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
