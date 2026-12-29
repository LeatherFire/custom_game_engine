use super::*;
use crate::editor::{
    Gui, Result,
    projects::{
        catalog::Catalog,
        tests::{root, sample},
    },
    support,
};
use egui::{Event, Key, Modifiers, Pos2, RawInput, Rect, vec2};

#[test]
fn mixed_unicode_paths_conflicts_and_atomic_saves() -> Result<()> {
    let t = "a\r\nş🔥 \t🕹️\nlast\n";
    for index in 0..=t.chars().count() {
        assert_eq!(Position::at(t, index).index(t), index);
    }
    let dir = root("source");
    let p = sample(&dir, "Yarın");
    fs::create_dir(dir.join("src"))?;
    let path = dir.join(p.entry());
    fs::write(&path, t)?;
    std::os::unix::fs::symlink(&path, dir.join("src/linked.ts"))?;
    let engine = catalog::engine().unwrap();
    let mut w = Workspace::new(p.clone(), engine, Lang::En, false, true, None)?;
    assert!(w.service.is_none());
    assert_eq!(w.paths, vec!["src/main.ts"]);
    assert!(w.file("src/linked.ts").is_err());
    assert!(w.file("src/../outside.ts").is_err());
    w.tabs[0].cursor = 7;
    w.accept("other");
    assert_eq!(w.active().text, t);
    w.trusted = true;
    w.tabs[0].text = "/* 🚙 */ scene.lo".into();
    w.tabs[0].cursor = w.tabs[0].text.chars().count();
    w.accept("load");
    assert_eq!(w.active().text, "/* 🚙 */ scene.load");
    w.leave(Exit::Quit, false);
    assert!(w.confirm.is_some() && w.exit.is_none());
    w.confirm = None;
    assert!(w.save_all(Lang::Tr));
    assert_eq!(fs::read_to_string(&path)?, w.active().text);
    w.tabs[0].text.push('1');
    fs::write(&path, "outside change")?;
    assert!(!w.save_all(Lang::En));
    assert_eq!(fs::read_to_string(&path)?, "outside change");
    w.leave(Exit::Reload, true);
    assert!(!w.dirty());
    w.file_name = "kontrol".into();
    w.create(Lang::En)?;
    w.tabs[1].text = "export const x=1".into();
    assert!(w.save_all(Lang::En));
    w.file_name = "kontrol".into();
    assert!(w.create(Lang::En).is_err());
    assert_eq!(
        fs::read_to_string(dir.join("src/kontrol.ts"))?,
        "export const x=1"
    );
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn example_sources_match_catalog_and_never_start_workers() {
    let mut hub = Hub::new();
    for slot in 0..=crate::native::SCENES.len() {
        hub.open_example(slot, Lang::Tr);
        let w = hub
            .source
            .take()
            .unwrap_or_else(|| panic!("{slot} {:?}", hub.output.result));
        assert!(w.active().sdk() && !w.trusted && w.service.is_none());
    }
}

#[test]
#[ignore = "Native source panel, local Node and rust-analyzer"]
fn native_edit_completion_definition_and_save() -> Result<()> {
    let shots = std::env::var_os("LUMA_CODE_CAPTURE").map(PathBuf::from);
    let dir = root("language");
    let (w, h) = (2560, 1600);
    let target = support::Capture::new(w, h)?;
    let mut gui = Gui::new(&target.engine)?;
    gui.hub = Hub::new();
    gui.hub.catalog = Catalog::load(dir.join("recent.json"));
    gui.hub.parent = dir.clone();
    let draw = |gui: &mut Gui, events: Vec<Event>| -> Result<()> {
        let mut input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(w as f32 / 2., h as f32 / 2.),
            )),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&input.viewport_id)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        gui.paint(&target.engine, &target.view, 0, input, None)?;
        Ok(())
    };
    let capture = |gui: &mut Gui, tag: &str| -> Result<()> {
        for _ in 0..3 {
            draw(gui, vec![])?;
        }
        if let Some(out) = &shots {
            fs::create_dir_all(out)?;
            image::save_buffer(
                out.join(format!("{tag}.png")),
                &target.read()?,
                w,
                h,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(())
    };
    let stroke = |key, modifiers| {
        vec![true, false]
            .into_iter()
            .map(|pressed| Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            })
            .collect()
    };
    let wait = |gui: &mut Gui, done: fn(&Workspace) -> bool| -> Result<()> {
        let now = Instant::now();
        loop {
            draw(gui, vec![])?;
            let ws = gui.hub.source.as_ref().unwrap();
            if done(ws) {
                break;
            }
            assert!(
                now.elapsed() < Duration::from_secs(28),
                "server {:?} {:?} seq {} req {:?} cursor {}",
                ws.error,
                ws.message,
                ws.seq,
                ws.request,
                ws.active().cursor
            );
            std::thread::sleep(Duration::from_millis(75));
        }
        Ok(())
    };
    for (rust, title, lang) in [(false, "Kuzey", Lang::Tr), (true, "Shore", Lang::En)] {
        gui.hub.show_projects(false);
        gui.panel.layout.lang = lang;
        gui.hub.rust = rust;
        gui.hub.title = title.into();
        gui.hub.start(Task::Create, lang);
        super::super::tests::await_job(&mut gui.hub, true, false);
        let p = gui.hub.selected.clone().unwrap();
        let file = p.path.join(p.entry());
        let saved = fs::read_to_string(&file)?;
        capture(&mut gui, if rust { "rust" } else { "typescript" })?;
        let prefix = if rust {
            "fn check(scene: &mut luma_engine::game::Commands){\n    scene.lo"
        } else {
            "function check(scene: import('luma').Scene){\n    scene.lo"
        };
        draw(&mut gui, vec![Event::Text(format!("{prefix}\n}}\n"))])?;
        let ws = gui.hub.source.as_mut().unwrap();
        assert!(
            ws.active().text.starts_with(prefix),
            "{}",
            ws.active().text.chars().take(70).collect::<String>()
        );
        let end = prefix.chars().count();
        ws.reveal = Some((end, end));
        draw(&mut gui, vec![])?;
        draw(&mut gui, stroke(Key::J, Modifiers::COMMAND))?;
        wait(&mut gui, |w| w.items.iter().any(|t| t.text == "load"))?;
        capture(
            &mut gui,
            if rust {
                "rs-completion"
            } else {
                "ts-completion"
            },
        )?;
        let ws = gui.hub.source.as_mut().unwrap();
        ws.selected = ws.items.iter().position(|t| t.text == "load").unwrap();
        draw(&mut gui, stroke(Key::Enter, Modifiers::NONE))?;
        assert!(
            gui.hub
                .source
                .as_ref()
                .unwrap()
                .active()
                .text
                .contains("scene.load")
        );
        draw(&mut gui, vec![Event::Text("(\"main\");".into())])?;
        gui.hub.source.as_mut().unwrap().reveal = Some((end, end));
        draw(&mut gui, vec![])?;
        draw(&mut gui, stroke(Key::F12, Modifiers::NONE))?;
        wait(&mut gui, |w| w.active().sdk())?;
        capture(
            &mut gui,
            if rust {
                "rs-definition"
            } else {
                "ts-definition"
            },
        )?;
        assert!(gui.hub.confirm_source_quit());
        gui.hub.source.as_mut().unwrap().confirm = None;
        assert_eq!(fs::read_to_string(&file)?, saved);
        gui.hub.save_source();
        draw(&mut gui, vec![])?;
        assert!(fs::read_to_string(&file)?.contains("scene.load(\"main\");"));
        gui.hub.source = None;
    }
    gui.hub.open_example(26, Lang::Tr);
    capture(&mut gui, "example")?;
    fs::remove_dir_all(dir)?;
    Ok(())
}
