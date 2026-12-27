use super::*;

#[test]
#[ignore = "requires Metal and npm run build"]
fn private_names_survive_save_and_undo_but_never_change_render_ids() -> Result<()> {
    use crate::editor::edit::{
        MAX_NAME,
        NameKey::{Light as Lamp, Object as Obj},
        Session,
    };
    use luma_engine::{
        editor_scene::{Snapshot, revision},
        game::{Commands, Light, Object},
    };
    use serde_json::{Value, json};
    let path = std::env::temp_dir().join(format!("luma-names-{}", std::process::id()));
    fs::create_dir(&path)?;
    let version = revision(&fs::read("dist/game.js")?);
    let mut capture = support::Capture::new(640, 360)?;
    let engine = &mut capture.engine;
    let load = |engine: &mut Engine| -> Result<_> {
        let mut cmd = Commands::default();
        cmd.reset();
        cmd.camera([0., 2., 7.], [0., 0.5, 0.], 40.);
        cmd.spawn(Object::cube().at([0., 0.5, 0.]));
        cmd.spawn_light(Light::point().at([1., 2., 1.]).shadow(true));
        engine.apply_commands(&mut cmd)?;
        engine.render(&capture.view, &[], [0.; 4], 0.)?;
        let mut doc = Session::default();
        doc.bind(engine, "names", &version, &path, Lang::En)?;
        Ok(doc)
    };
    let mut doc = load(engine)?;
    let mut snap = Snapshot::default();
    snap.sync(engine);
    let key = snap.objects[0].key();
    let id = snap.objects[0].id;
    // A lamp and a mesh can share the same numeric ID.
    assert_eq!(id, snap.lights[0].id);
    let original = engine.editor_inventory(&snap);
    let name = |doc: &Session, key| doc.display_name(key).map(str::to_owned);
    for invalid in ["a\nb", "g\u{202e}o", &"x".repeat(MAX_NAME + 1)] {
        assert!(doc.rename(Obj(id), invalid, Lang::Tr).is_err());
    }
    assert!(doc.rename(Lamp(id + 31), "missing", Lang::Tr).is_err());
    assert!(!doc.dirty());
    doc.rename(Obj(id), "  Taş  ", Lang::Tr)?;
    doc.rename(Lamp(id), "Abajur · Alt", Lang::En)?;
    doc.rename(Lamp(id), "Abajur · Alt", Lang::En)?;
    assert!(doc.dirty());
    assert_eq!(name(&doc, Obj(id)).as_deref(), Some("Taş"));
    assert_eq!(name(&doc, Lamp(id)).as_deref(), Some("Abajur · Alt"));
    assert_eq!(doc.step(engine, false)?, None);
    assert_eq!(doc.take_last_light(), Some(id));
    assert!(doc.display_name(Lamp(id)).is_none());
    assert_eq!(doc.step(engine, false)?, Some(key));
    assert!(!doc.dirty());
    doc.step(engine, true)?;
    doc.step(engine, true)?;
    snap.sync(engine);
    assert_eq!(engine.editor_inventory(&snap), original);
    let other = doc.duplicate(engine, key)?;
    let new = Obj(doc.target(other).unwrap().0);
    let added = doc.duplicate_light(engine, id)?;
    assert!(doc.display_name(new).is_none());
    assert!(doc.display_name(Lamp(added)).is_none());
    doc.rename(new, "Pencere yanı", Lang::Tr)?;
    doc.rename(Lamp(added), "Bookcase", Lang::En)?;
    doc.save(Lang::En)?;
    assert!(!doc.dirty());
    doc.delete_light(engine, added)?;
    doc.delete(engine, key)?;
    assert!(doc.display_name(Obj(id)).is_none());
    assert!(doc.display_name(Lamp(added)).is_none());
    let restored = doc.step(engine, false)?.unwrap();
    doc.step(engine, false)?;
    assert_eq!(doc.target(restored).unwrap().0, id);
    assert_eq!(doc.display_name(Obj(id)), Some("Taş"));
    assert_eq!(doc.display_name(Lamp(added)), Some("Bookcase"));
    assert!(!doc.dirty());
    doc.step(engine, true)?;
    doc.step(engine, true)?;
    assert!(doc.display_name(Obj(id)).is_none());
    assert!(doc.display_name(Lamp(added)).is_none());
    let mut again = load(engine)?;
    assert_eq!(again.display_name(Obj(id)), Some("Taş"));
    assert_eq!(again.display_name(Lamp(added)), Some("Bookcase"));
    assert_eq!(again.display_name(Lamp(id)), Some("Abajur · Alt"));
    assert_eq!(again.display_name(new), Some("Pencere yanı"));
    again.rename(Lamp(id), " ", Lang::Tr)?;
    assert!(again.display_name(Lamp(id)).is_none());
    let saved = again.path().to_owned();
    let actual: Value = serde_json::from_slice(&fs::read(&saved)?)?;
    let names = actual["names"].as_array().unwrap();
    assert_eq!(names.len(), 4);
    for field in [
        "source",
        "original",
        "missing",
        "duplicate",
        "long",
        "wrong type",
    ] {
        let mut bad = actual.clone();
        match field {
            "source" => bad["source"] = json!("stale"),
            "original" => bad["names"][0]["original"] = json!("unknown"),
            "missing" => bad["names"][1]["key"] = json!({"object":900}),
            "duplicate" => bad["names"].as_array_mut().unwrap().push(names[0].clone()),
            "long" => bad["names"][2]["name"] = json!("a".repeat(MAX_NAME + 1)),
            _ => bad["names"][0]["key"] = json!({"light":id}),
        }
        let bytes = serde_json::to_vec(&bad)?;
        fs::write(&saved, &bytes)?;
        assert!(again.save(Lang::Tr).is_err());
        assert!(load(engine).is_err(), "{field}");
        assert_eq!(fs::read(&saved)?, bytes);
        snap.sync(engine);
        assert_eq!((snap.objects.len(), snap.lights.len()), (1, 1));
    }
    let mut legacy = actual;
    legacy.as_object_mut().unwrap().remove("names");
    fs::write(saved, serde_json::to_vec(&legacy)?)?;
    assert!(load(engine)?.display_name(Obj(id)).is_none());
    fs::remove_dir_all(&path)?;
    Ok(())
}

// Exercise actual egui events, including F2, Enter, search and atlas capacity.
// No live project, user settings, or editor document is overwritten.
#[test]
#[ignore = "requires Metal and npm run build"]
fn outliner_names_and_shadow_states_on_metal() -> Result<()> {
    use crate::editor::edit::{LightSpec, NameKey};
    use egui::{Event, PointerButton, RawInput, pos2, vec2};
    let out = std::env::var_os("LUMA_OUTLINER_CAPTURE").map(std::path::PathBuf::from);
    let dir = std::env::temp_dir().join(format!("luma-outliner-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let scene = "listening";
    let slot = crate::native::SCENES
        .iter()
        .position(|id| *id == scene)
        .unwrap() as u8;
    let (w, h) = (2560, 1708);
    let mut target = support::Capture::new(w, h)?;
    let mut prev = Preview::new(&target.engine, slot, false, false)?;
    let script = Script::with_scene(slot)?;
    let panel = &mut prev.gui.panel;
    panel.tools.editing = true;
    panel.tools.tool = Tool::Move;
    panel.layout.lang = Lang::Tr;
    target
        .engine
        .set_editor_viewport(panel.layout.physical(w, h, 2.));
    target.engine.editor_render(
        &target.view,
        &script.editor_first_packet()?,
        [0.; 4],
        0.,
        |e| {
            panel
                .tools
                .doc
                .bind(e, scene, &script.editor_revision, &dir, Lang::Tr)
                .unwrap();
        },
    )?;
    let render = |prev: &mut Preview, target: &mut support::Capture, events| -> Result<()> {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 854.))),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        target.engine.render(&target.view, &[], [0.; 4], 0.)?;
        prev.gui.drawn = None;
        prev.gui
            .paint(&target.engine, &target.view, slot, input, None)?;
        Ok(())
    };
    let click = |prev: &mut Preview, target: &mut support::Capture, x, y| -> Result<()> {
        let pos = pos2(x, y);
        for pressed in [true, false] {
            render(
                prev,
                target,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            )?;
        }
        render(prev, target, vec![])
    };
    let capture = |prev: &mut Preview, target: &mut support::Capture, file: &str| -> Result<()> {
        render(prev, target, vec![Event::PointerGone])?;
        for _ in 0..3 {
            render(prev, target, vec![])?;
        }
        if let Some(out) = &out {
            fs::create_dir_all(out)?;
            image::save_buffer(
                out.join(format!("{file}.png")),
                &target.read()?,
                w,
                h,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(())
    };
    let rows = |p: &Panel| p.inspector.visible_light_ids(&p.tools.doc);
    let key = |k| Event::Key {
        key: k,
        physical_key: Some(k),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    panel.inspector.sync(&target.engine);
    panel.inspector.select_light(14);
    for _ in 0..32 {
        render(&mut prev, &mut target, vec![])?;
    }
    assert_eq!(rows(&prev.gui.panel).len(), 18);
    render(&mut prev, &mut target, vec![key(Key::F2)])?;
    render(
        &mut prev,
        &mut target,
        vec![Event::Text("Lambader · Koltuk".into())],
    )?;
    assert!(prev.gui.ctx.wants_keyboard_input());
    capture(&mut prev, &mut target, "rename")?;
    render(&mut prev, &mut target, vec![key(Key::Enter)])?;
    let doc = &mut prev.gui.panel.tools.doc;
    assert_eq!(
        doc.display_name(NameKey::Light(14)),
        Some("Lambader · Koltuk")
    );
    for (id, name) in [
        (2, "Sol kitaplık"),
        (8, "Sağ kitaplık"),
        (16, "Okuma ışığı"),
        (17, "Tavan ışığı"),
        (18, "Duvar baskısı"),
    ] {
        doc.rename(NameKey::Light(id), name, Lang::Tr)?;
    }
    click(&mut prev, &mut target, 1230., 126.)?;
    click(&mut prev, &mut target, 1181., 157.)?;
    click(&mut prev, &mut target, 1059., 183.)?;
    assert_eq!(rows(&prev.gui.panel), [2, 8, 14, 16, 17, 18]);
    capture(&mut prev, &mut target, "casting")?;
    // Match words in a Turkish alias, the default English type and the ID.
    prev.gui.panel.layout.lang = Lang::En;
    click(&mut prev, &mut target, 1041., 125.)?;
    render(
        &mut prev,
        &mut target,
        vec![Event::Text("koltuk point #l14".into())],
    )?;
    assert_eq!(rows(&prev.gui.panel), [14]);
    capture(&mut prev, &mut target, "search")?;
    let p = &mut prev.gui.panel;
    let mut extra = LightSpec::default_point([-0.21, 1.57, 0.13]);
    extra.shadow = true;
    extra.intensity = 0.21;
    let id = p.tools.doc.spawn_light(&mut target.engine, extra)?;
    p.tools
        .doc
        .rename(NameKey::Light(id), "Reading lamp", Lang::En)?;
    p.inspector.sync(&target.engine);
    p.inspector.select_light(id);
    render(&mut prev, &mut target, vec![])?;
    click(&mut prev, &mut target, 1181., 157.)?;
    click(&mut prev, &mut target, 1120., 183.)?;
    assert_eq!(rows(&prev.gui.panel), [id]);
    capture(&mut prev, &mut target, "waiting")?;
    let p = &mut prev.gui.panel;
    let mut current = p.tools.doc.light_target(14).unwrap();
    current.shadow = false;
    p.tools.doc.change_light(
        &mut target.engine,
        14,
        LightChange {
            spec: current,
            finished: true,
        },
    )?;
    capture(&mut prev, &mut target, "admitted")?;
    assert!(rows(&prev.gui.panel).is_empty());
    let light = prev
        .gui
        .panel
        .inspector
        .lights()
        .iter()
        .find(|l| l.id == id)
        .unwrap();
    assert!(light.spec.shadow && light.shadow_faces == 6);
    assert_eq!(prev.gui.panel.inspector.selected_light(), Some(id));
    fs::remove_dir_all(dir)?;
    Ok(())
}
