use super::*;
use crate::editor::{Gui, Result};
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};
use std::{
    fs,
    io::{Read, Write},
    time::Instant,
};

use crate::editor::support;

pub(super) fn sample(dir: &Path, title: &str) -> Project {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join("Game.json"),
        serde_json::json!({
            "schema":1,"id":"test-game","language":"ts","title":title,"assets":[],
        })
        .to_string(),
    )
    .unwrap();
    Project::open(dir, Lang::Tr).unwrap()
}
pub(super) fn root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("luma-hub-{}-{tag}", std::process::id()));
    fs::create_dir(&root).unwrap();
    root.canonicalize().unwrap()
}

#[test]
fn mcp_follows_the_selected_sdk_and_never_falls_back_to_the_working_directory() {
    let base = root("mcp-path");
    let sdk = base.join("İkinci Motor");
    let mut hub = Hub::new();
    hub.engine = sdk.clone();
    hub.candidate = Some(base.join("unconfirmed"));
    assert!(mcp_path(hub.engine_dir(), Lang::En).is_err());
    for file in ["Cargo.lock", "scripts/luma.mjs", "scripts/projects/hub.mjs"] {
        let path = sdk.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
        sdk.join("Cargo.toml"),
    )
    .unwrap();
    assert!(
        mcp_path(hub.engine_dir(), Lang::Tr)
            .unwrap_err()
            .contains("MCP")
    );
    let js = sdk.join("scripts/mcp/server.mjs");
    fs::create_dir_all(js.parent().unwrap()).unwrap();
    fs::write(&js, "").unwrap();
    assert_eq!(mcp_path(hub.engine_dir(), Lang::Tr).unwrap(), js);
    assert!(!mcp_installed(hub.engine_dir()));
    for package in ["@modelcontextprotocol/server", "zod"] {
        let path = sdk.join("node_modules").join(package);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("package.json"), "{}").unwrap();
    }
    assert!(mcp_installed(hub.engine_dir()));
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn engine_lookup_only_uses_known_app_layouts() {
    let package = Path::new("/Studio/My Kit/Mac/Luma Editor.app/Contents/Resources");
    assert_eq!(
        catalog::engine_for(package),
        Some(PathBuf::from("/Studio/My Kit/Engine"))
    );
    assert_eq!(
        catalog::engine_for(Path::new("/Repo/output/Luma Editor.app/Contents/Resources")),
        Some(PathBuf::from("/Repo"))
    );
    assert_eq!(
        catalog::engine_for(Path::new(
            "/Applications/Luma Editor.app/Contents/Resources"
        )),
        None
    );
}

#[test]
fn recents_keep_schema_conflicts_and_source_code_safe() {
    let dir = root("paths");
    let file = dir.join("recent.json");
    let p = sample(&dir.join("Yeni Oyun"), "Yeni Oyun");
    let q = sample(&dir.join("Örnek"), "Örnek");
    assert_eq!(
        Project::open(&p.path.join("Game.json"), Lang::En).unwrap(),
        p
    );
    fs::write(p.path.join("luma.mjs"), "throw Error('do not load')").unwrap();
    let mut one = Catalog::load(file.clone());
    let mut two = Catalog::load(file.clone());
    one.add(p.clone());
    one.add(q.clone());
    one.add(p.clone());
    one.save();
    assert!(!one.conflict);
    two.add(q.clone());
    two.save();
    assert!(two.conflict);
    let read = Catalog::load(file.clone());
    assert_eq!(read.items.len(), 2);
    assert_eq!(read.items[0].project, p);
    fs::write(&file, "broken").unwrap();
    let mut broken = Catalog::load(file.clone());
    broken.add(q.clone());
    broken.save();
    assert_eq!(fs::read_to_string(&file).unwrap(), "broken");
    let replaced = sample(&p.path, "Other");
    assert_ne!(p, replaced);
    assert!(p.current(Lang::Tr).is_err());
    for title in [
        "",
        "../Kayıt",
        " Dizin",
        "abc/def",
        "a\nb",
        "a\\b",
        ".",
        "..",
        "Kötü; touch",
    ] {
        assert!(!catalog::valid_name(title));
    }
    let manifest = q.path.join("Game.json");
    let changed = fs::read_to_string(&manifest)
        .unwrap()
        .replace("\"schema\":1", "\"schema\":2");
    fs::write(&manifest, &changed).unwrap();
    assert!(Project::open(&q.path, Lang::Tr).is_err());
    assert_eq!(fs::read_to_string(&manifest).unwrap(), changed);
    std::os::unix::fs::symlink(&p.path, dir.join("link")).unwrap();
    assert!(Project::open(&dir.join("link"), Lang::En).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn moved_projects_keep_the_pin_and_forget_clears_the_list() {
    let dir = root("locate");
    let file = dir.join("recent.json");
    let old = sample(&dir.join("Game"), "First Light");
    let mut hub = Hub::new();
    hub.catalog = Catalog::load(file.clone());
    assert!(hub.catalog.first_launch());
    hub.select(old.clone(), true);
    hub.remember();
    hub.catalog.items[0].pinned = true;
    hub.frame_gen = true;
    let path = dir.join("Moved");
    fs::rename(&old.path, &path).unwrap();
    hub.locate(&old, &path, Lang::Tr);
    let moved = Project::open(&path, Lang::Tr).unwrap();
    assert_eq!(hub.selected.as_ref(), Some(&moved));
    assert!(!hub.trusted() && !hub.frame_gen);
    let saved = Catalog::load(file.clone());
    assert_eq!(saved.items.len(), 1);
    assert!(saved.items[0].pinned);
    assert_eq!(saved.items[0].project, moved);
    let different = sample(&dir.join("Other"), "Other");
    fs::write(
        different.path.join("Game.json"),
        r#"{"schema":1,"id":"other","language":"ts","title":"Other","assets":[]}"#,
    )
    .unwrap();
    hub.locate(&moved, &different.path, Lang::Tr);
    assert_eq!(hub.selected.as_ref(), Some(&moved));
    assert!(matches!(hub.output.result, Some((false, _))));
    hub.forget(&moved);
    let empty = Catalog::load(file);
    assert!(empty.items.is_empty());
    assert!(!empty.first_launch());
    assert!(moved.current(Lang::Tr).is_ok());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn project_hub_needs_fresh_trust_and_exclusive_access() {
    let dir = root("lock");
    let project = sample(&dir.join("Game"), "My Game");
    let mut hub = Hub::new();
    hub.catalog = Catalog::load(dir.join("recents.json"));
    hub.select(project.clone(), false);
    assert!(!hub.trusted());
    hub.start(Task::Run, Lang::En);
    assert!(!hub.busy());
    assert!(hub.output.result.as_ref().unwrap().1.contains("Trust"));
    hub.trusted = Some(project.clone());
    let lock = fs::File::open(project.path.join("Game.json")).unwrap();
    lock.try_lock().unwrap();
    hub.start(Task::Diagnose, Lang::En);
    assert!(!hub.busy());
    assert!(
        hub.output
            .result
            .as_ref()
            .unwrap()
            .1
            .contains("Another editor")
    );
    drop(lock);
    hub.trusted = Some(project.clone());
    sample(&project.path, "Replacement");
    hub.start(Task::Package, Lang::En);
    assert!(!hub.busy());
    assert!(!hub.trusted());
    assert!(!project.path.join("dist").exists());
    assert!(!project.path.join(".luma").exists());
    assert!(catalog::validate_engine(&dir, Lang::En).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requires Metal"]
fn project_center_reacts_to_pointer_and_renders_in_both_languages() -> Result<()> {
    let dir = root("visual");
    let shots = std::env::var_os("LUMA_HUB_CAPTURE").map(PathBuf::from);
    for (w, h, scale) in [(2560, 1600, 2.), (1280, 760, 2.)] {
        let target = support::Capture::new(w, h)?;
        let mut gui = Gui::new(&target.engine)?;
        gui.hub = Hub::new();
        gui.hub.catalog = Catalog::load(dir.join("recent.json"));
        gui.hub.selected = None;
        gui.hub.show_projects(false);
        let draw = |gui: &mut Gui, events: Vec<Event>| -> Result<Option<Action>> {
            let mut input = RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    vec2(w as f32 / scale, h as f32 / scale),
                )),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&input.viewport_id)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            Ok(gui.paint(&target.engine, &target.view, 0, input, None)?.0)
        };
        let save = |gui: &mut Gui, tag: &str| -> Result<()> {
            for _ in 0..3 {
                draw(gui, vec![])?;
            }
            let pixels = target.read()?;
            assert!(pixels.chunks_exact(4).all(|pixel| pixel[3] == 255));
            if let Some(out) = &shots {
                fs::create_dir_all(out)?;
                image::save_buffer(
                    out.join(format!("{tag}-{w}.png")),
                    &pixels,
                    w,
                    h,
                    image::ColorType::Rgba8,
                )?;
            }
            Ok(())
        };
        let click = |gui: &mut Gui, x, y| -> Result<Option<Action>> {
            let pos = pos2(x, y);
            let event = |pressed| Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            };
            draw(gui, vec![Event::PointerMoved(pos), event(true)])?;
            draw(gui, vec![event(false)])
        };
        // These buttons open the saved project directly, unlike the template
        // tiles above them. Check both layouts without accessing real samples.
        gui.hub.samples = dir.join(format!("samples-{w}"));
        let name = Template::Regent.name(Lang::En);
        let regent = sample(&gui.hub.samples.join(name), name);
        crate::editor::level::files::create(&regent.path, "main")?;
        gui.hub.catalog = Catalog::load(dir.join(format!("shortcuts-{w}.json")));
        save(&mut gui, "welcome")?;
        let (x, y) = if w == 2560 {
            (320., 332.)
        } else {
            (160., 305.)
        };
        assert_eq!(click(&mut gui, x, y)?, Some(Action::OpenDocument));
        assert_eq!(
            gui.hub.open_scene.take(),
            Some((regent.path, "main".into()))
        );
        assert!(!gui.hub.trusted());
        gui.hub = Hub::new();
        gui.hub.samples = dir.join(format!("samples-{w}"));
        gui.hub.catalog = Catalog::load(dir.join("recent.json"));
        gui.hub.selected = None;
        gui.hub.show_projects(false);
        for _ in 0..3 {
            draw(&mut gui, vec![])?;
        }
        if w == 2560 {
            for (x, name) in [(320., "night"), (590., "loft"), (860., "listening")] {
                let Some(Action::Select(slot)) = click(&mut gui, x, 413.)? else {
                    panic!("Missing welcome card for {name}");
                };
                assert_eq!(crate::native::SCENES[slot], name);
            }
            click(&mut gui, 416., 191.)?;
            assert_eq!(gui.hub.page, Page::Create);
            assert_eq!(gui.hub.template, Template::Lamp);
        } else {
            click(&mut gui, 566., 29.)?;
            assert_eq!(gui.hub.page, Page::Create);
        }
        // Reach every document template without scrolling. Switch back to the
        // legacy Rooms form to check that languages and paths still fit.
        for _ in 0..3 {
            draw(&mut gui, vec![])?;
        }
        let choices = if w == 2560 {
            [
                (742., 176., Template::Circuit),
                (855., 176., Template::Regent),
                (968., 176., Template::Playground),
                (1081., 176., Template::Studio),
                (1194., 176., Template::Pier),
                (629., 176., Template::Rooms),
            ]
        } else {
            [
                (566., 91., Template::Circuit),
                (148., 141., Template::Regent),
                (283., 141., Template::Playground),
                (438., 141., Template::Studio),
                (552., 141., Template::Pier),
                (458., 91., Template::Rooms),
            ]
        };
        for (x, y, template) in choices {
            click(&mut gui, x, y)?;
            assert_eq!(gui.hub.page, Page::Create);
            assert_eq!(gui.hub.template, template);
            for _ in 0..3 {
                draw(&mut gui, vec![])?;
            }
        }
        assert_eq!(gui.hub.page, Page::Create);
        assert_eq!(gui.hub.template, Template::Rooms);
        gui.hub.title = "Gece Yolculuğu".into();
        gui.hub.parent = catalog::home().join("Games");
        gui.hub.rust = true;
        save(&mut gui, "create")?;
        gui.panel.layout.lang = Lang::En;
        save(&mut gui, "create-en")?;
        if w == 1280 {
            // The language choices stay above the fold in both locales.
            click(&mut gui, 234., 210.)?;
            assert!(!gui.hub.rust);
            click(&mut gui, 330., 210.)?;
            assert!(gui.hub.rust);
            gui.hub.title.clear();
            save(&mut gui, "empty-name")?;
            click(&mut gui, 132., 333.)?;
            assert!(!gui.hub.busy());
        }
        gui.hub.page = Page::Scenes;
        save(&mut gui, "scenes")?;
        gui.panel.layout.lang = Lang::Tr;
        save(&mut gui, "scenes-tr")?;
        gui.panel.layout.lang = Lang::En;
        if w == 2560 {
            for search in ["Gece", "night shift"] {
                gui.hub.search = search.into();
                draw(&mut gui, vec![])?;
                let Some(Action::Select(slot)) = click(&mut gui, 320., 216.)? else {
                    panic!("Missing featured room for search {search}");
                };
                assert_eq!(crate::native::SCENES[slot], "night");
            }
            let name = Template::Playground.name(Lang::En);
            let lab = sample(&gui.hub.samples.join(name), name);
            crate::editor::level::files::create(&lab.path, "main")?;
            gui.hub.search = "Hasar Alanı".into();
            for _ in 0..3 {
                draw(&mut gui, vec![])?;
            }
            assert_eq!(click(&mut gui, 320., 216.)?, Some(Action::OpenDocument));
            assert_eq!(gui.hub.open_scene.take(), Some((lab.path, "main".into())));
            assert!(!gui.hub.trusted());
            gui.hub.selected = None;
            gui.hub.catalog = Catalog::load(dir.join("empty.json"));
        }
        gui.hub.page = Page::Settings;
        save(&mut gui, "settings")?;
        let first = sample(&dir.join("Kuzey Işığı"), "Kuzey Işığı");
        let second = sample(&dir.join("Okyanus"), "Okyanus");
        gui.hub.catalog.add(first.clone());
        gui.hub.catalog.add(second);
        gui.hub.show_projects(false);
        gui.hub.select(first.clone(), false);
        save(&mut gui, "trust")?;
        assert!(!gui.hub.trusted());
        if w == 2560 {
            click(&mut gui, 1010., 307.)?;
            assert!(
                gui.hub.trusted(),
                "The trust action must be reachable in the inspector"
            );
        } else {
            gui.hub.trusted = Some(first);
        }
        gui.panel.layout.lang = Lang::Tr;
        save(&mut gui, "actions")?;
        if w == 2560 {
            click(&mut gui, 500., 203.)?;
            assert_eq!(gui.hub.selected.as_ref().unwrap().title, "Okyanus");
            assert!(!gui.hub.trusted());
            click(&mut gui, 500., 279.)?;
            assert_eq!(gui.hub.selected.as_ref().unwrap().title, "Kuzey Işığı");
        }
        // Use a separate generated document. Open it through the real hub,
        // not a standalone mock of the binding widget.
        let path = dir.join(format!("sürüş-{w}"));
        sample(&path, "Regent LX");
        let manifest = path.join("Game.json");
        let mut game: serde_json::Value = serde_json::from_slice(&fs::read(&manifest)?)?;
        game["input"] = serde_json::json!({
            "brake":[{"source":"ArrowDown"},{"source":"PadLeftTrigger","deadZone":0.04}],
            "reset":[{"source":"KeyU"},{"source":"PadY"}],
            "steer":[{"source":"KeyJ","scale":-1},{"source":"KeyL"},{"source":"PadLeftX","deadZone":0.13}],
            "throttle":[{"source":"KeyI"},{"source":"KeyK","scale":-1},{"source":"PadRightTrigger","deadZone":0.04}]
        });
        fs::write(&manifest, serde_json::to_vec_pretty(&game)?)?;
        gui.hub.selected = Some(Project::open(&path, Lang::Tr)?);
        gui.hub.open_mapping(Lang::Tr, false);
        assert!(gui.hub.mapping());
        save(&mut gui, "bindings-tr")?;
        gui.panel.layout.lang = Lang::En;
        save(&mut gui, "bindings")?;
        // Exercise both compact and regular layouts through actual pointer
        // events, then feed the same physical code as WindowEvent does.
        let (x, y) = if w == 2560 {
            (385., 193.)
        } else {
            (291., 193.)
        };
        click(&mut gui, x, y)?;
        gui.hub
            .bindings
            .as_mut()
            .unwrap()
            .record(winit::keyboard::KeyCode::KeyB, Lang::En);
        draw(&mut gui, vec![])?;
        click(&mut gui, w as f32 / scale - 55., 33.)?;
        if gui.hub.mapping() {
            save(&mut gui, "binding-problem")?;
            panic!("mapping failed to close after saving");
        }
        let edited: serde_json::Value = serde_json::from_slice(&fs::read(&manifest)?)?;
        game["input"]["brake"][0]["source"] = "KeyB".into();
        assert_eq!(
            luma_engine::actions::read(&edited)?,
            luma_engine::actions::read(&game)?,
            "only the chosen key should change"
        );
        assert_eq!(gui.hub.binding_edits.len(), 1);
        // The one-click preset fills only missing actions. Exercise the
        // real compact and regular layouts after changing a physical key.
        gui.hub.open_mapping(Lang::En, false);
        draw(&mut gui, vec![])?;
        click(&mut gui, if w == 2560 { 430. } else { 353. }, 72.)?;
        save(&mut gui, "driving")?;
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(&manifest)?)?,
            edited
        );
        click(&mut gui, w as f32 / scale - 55., 33.)?;
        assert!(!gui.hub.mapping());
        let data = serde_json::from_slice(&fs::read(&manifest)?)?;
        let mapped = luma_engine::actions::read(&data)?;
        assert_eq!(mapped.len(), 9);
        for (name, keys) in luma_engine::actions::read(&edited)? {
            assert_eq!(mapped[&name], keys, "preserve {name}");
        }
        assert_eq!(mapped["camera"][0].source, "KeyC");
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}

fn capture_job(hub: &mut Hub, tag: &str) -> Result<()> {
    let Some(dir) = std::env::var_os("LUMA_HUB_CAPTURE") else {
        return Ok(());
    };
    let (w, h) = (2560, 1970);
    let target = support::Capture::new(w, h)?;
    let mut gui = Gui::new(&target.engine)?;
    hub.active = true;
    gui.panel.layout.lang = Lang::En;
    std::mem::swap(&mut gui.hub, hub);
    for _ in 0..3 {
        let mut input = RawInput {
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
    }
    std::mem::swap(&mut gui.hub, hub);
    let file = PathBuf::from(dir).join(format!("{tag}.png"));
    image::save_buffer(file, &target.read()?, w, h, image::ColorType::Rgba8)?;
    Ok(())
}

pub(super) fn await_job(hub: &mut Hub, expect_success: bool, stop: bool) {
    let start = Instant::now();
    assert!(hub.busy(), "{:?}", hub.output.result);
    let mut ready = None;
    while hub.busy() {
        hub.poll(Lang::En);
        if stop && ready.is_none() {
            if let Some(url) = &hub.output.url {
                let port = url
                    .strip_prefix("http://127.0.0.1:")
                    .unwrap()
                    .trim_end_matches('/');
                let host = format!("127.0.0.1:{port}");
                let mut client = std::net::TcpStream::connect(&host).unwrap();
                client
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                write!(
                    client,
                    "GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
                )
                .unwrap();
                let mut s = String::new();
                client.read_to_string(&mut s).unwrap();
                assert!(s.starts_with("HTTP/1.1 200") && s.contains("player.js"));
                ready = Some(Instant::now());
            } else if hub
                .output
                .lines
                .iter()
                .any(|line| line.contains("Luma | Metal |"))
            {
                ready = Some(Instant::now());
            }
        }
        if ready.is_some_and(|t| t.elapsed() > Duration::from_secs(1)) {
            hub.cancel()
        }
        assert!(
            start.elapsed() < Duration::from_secs(900),
            "{:?}",
            hub.output.lines
        );
        std::thread::sleep(Duration::from_millis(40));
    }
    if stop {
        assert!(ready.is_some(), "{:?}", hub.output.lines)
    }
    assert_eq!(
        hub.output.result.as_ref().unwrap().0,
        expect_success,
        "{:?} {:?}",
        hub.output.result,
        hub.output.lines
    );
}

#[test]
#[ignore = "J06 · set LUMA_HUB_E2E to a new empty work directory, requires Mac, Chrome, npm and both Rust targets"]
fn project_jobs_use_real_cli_and_keep_sources() -> Result<()> {
    let Some(root) = std::env::var_os("LUMA_HUB_E2E") else {
        return Ok(());
    };
    let dir = PathBuf::from(root).canonicalize()?;
    assert_eq!(fs::read_dir(&dir)?.count(), 0);
    let mut hub = Hub::new();
    hub.catalog = Catalog::load(dir.join("recents.json"));
    hub.parent = dir.clone();
    hub.start(Task::Doctor, Lang::En);
    await_job(&mut hub, true, false);
    eprintln!("doctor {:?}", hub.output.lines);
    // Race a second creator. A nonempty destination and its user file survive.
    hub.title = "Kaydımı Koru".into();
    hub.start(Task::Create, Lang::En);
    fs::create_dir(dir.join(&hub.title))?;
    let kept = dir.join(&hub.title).join("keep");
    fs::write(&kept, "do not touch")?;
    await_job(&mut hub, false, false);
    assert_eq!(fs::read_to_string(kept)?, "do not touch");
    hub.title = "Cancelled".into();
    hub.start(Task::Create, Lang::En);
    hub.cancel();
    await_job(&mut hub, false, false);
    assert!(!dir.join("Cancelled").exists());
    assert!(
        !fs::read_dir(&dir)?
            .flatten()
            .any(|p| p.file_name().to_string_lossy().starts_with(".luma-create-"))
    );
    eprintln!("exclusive create and cancellation OK");

    for (rust, title) in [(false, "Kuzey Işığı"), (true, "Bakır Ada")] {
        hub.rust = rust;
        hub.title = title.into();
        hub.start(Task::Create, Lang::En);
        await_job(&mut hub, true, false);
        assert!(hub.trusted());
        assert!(hub.coding());
        hub.source = None;
        let p = hub.selected.clone().unwrap();
        assert_eq!(p.title, title);
        let path = p.path.join(p.entry());
        let saved = fs::read(&path)?;
        let manifest = fs::read(p.path.join("Game.json"))?;
        // All operations go through the trusted engine, never project JS.
        let wrapper = p.path.join("luma.mjs");
        let original = fs::read(&wrapper)?;
        fs::write(&wrapper, "throw Error('must never be imported')")?;
        for platform in [Platform::Metal, Platform::Web] {
            hub.platform = platform;
            hub.frame_gen = true;
            hub.start(Task::Run, Lang::En);
            await_job(&mut hub, false, true);
            eprintln!("{title} · {} started and stopped", platform.name());
        }
        hub.platform = Platform::Both;
        hub.start(Task::Diagnose, Lang::En);
        await_job(&mut hub, true, false);
        eprintln!("{title} · diagnostics {:?}", hub.output.lines);
        assert_eq!(hub.output.reports.len(), 2, "{:?}", hub.output.lines);
        assert_eq!(hub.output.previews.len(), if rust { 0 } else { 2 });
        for (desc, file) in &hub.output.reports {
            assert!(desc.contains("ok") || desc.contains("warning"));
            let report: serde_json::Value = serde_json::from_slice(&fs::read(file)?)?;
            assert_eq!(report["projectId"], p.id);
            if rust {
                assert_eq!(report["kind"], "cargo-check");
            } else {
                assert!(report["displayed"]["png"].is_string());
            }
        }
        capture_job(&mut hub, if rust { "rust-check" } else { "ts-frames" })?;
        hub.start(Task::Package, Lang::En);
        await_job(&mut hub, true, false);
        let mac = p.path.join(format!("dist/{title}.app"));
        assert!(
            Command::new("codesign")
                .args(["--verify", "--strict"])
                .arg(&mac)
                .status()?
                .success()
        );
        assert!(p.path.join("dist/web/index.html").is_file());
        assert_eq!(fs::read(path)?, saved);
        assert_eq!(fs::read(p.path.join("Game.json"))?, manifest);
        fs::write(wrapper, original)?;
        capture_job(&mut hub, if rust { "rust-package" } else { "ts-package" })?;
        eprintln!("{title} · signed Mac + WebGPU packages OK, sources preserved");
    }
    let recent = Catalog::load(dir.join("recents.json"));
    assert_eq!(recent.items.len(), 2);
    assert_eq!(recent.items[0].project.title, "Bakır Ada");
    Ok(())
}

#[test]
#[ignore = "Editable sample projects via Node"]
fn editable_sample_cards_publish_once_and_reopen_without_trust() -> Result<()> {
    let dir = root("sample-cards");
    let mut hub = Hub::new();
    hub.catalog = Catalog::load(dir.join("recent.json"));
    hub.selected = None;
    hub.title = "Oyun Taslağım".into();
    hub.samples = dir.clone();
    for template in Template::EDITABLE {
        hub.page = Page::Scenes;
        hub.sample_project(template, Lang::Tr)?;
        await_job(&mut hub, true, false);
        let p = hub.selected.clone().unwrap();
        assert_eq!(hub.open_scene.take(), Some((p.path.clone(), "main".into())));
        assert_eq!(hub.title, "Oyun Taslağım");
        let scene = p.path.join("scenes/main.luma.scene.json");
        let mut edited = fs::read(&scene)?;
        edited.extend_from_slice(b"\n  ");
        fs::write(&scene, &edited)?;
        hub.sample_project(template, Lang::En)?;
        assert!(!hub.busy() && !hub.trusted());
        assert_eq!(hub.open_scene.take(), Some((p.path.clone(), "main".into())));
        assert_eq!(fs::read(&scene)?, edited);
        let source = crate::editor::level::files::Source::open(&p.path, "main")?;
        assert_eq!(source.title, p.title);
        if template == Template::Playground {
            let keys = crate::editor::level::files::list(&p.path)?;
            assert_eq!(keys.len(), 21);
            for name in keys {
                let station = crate::editor::level::files::Source::open(&p.path, &name)?;
                assert_eq!(station.title, p.title);
            }
        }
    }
    fs::remove_dir_all(dir)?;
    Ok(())
}
