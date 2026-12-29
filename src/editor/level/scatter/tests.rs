use super::*;
use crate::editor::{
    EXTRA_HEIGHT, EXTRA_WIDTH, Preview as Workspace, VIEW_Y, support::Capture, theme::Lang,
};
use luma_engine::document::scatter::Pattern;
use std::fs;

#[test]
fn scatter_spacing_weights_and_signed_endpoints() {
    let mut rule = Scatter {
        pattern: Pattern::Line,
        extent: [-3., 4.],
        spacing: 1.,
        jitter: 0.,
        random_yaw_deg: 0.,
        ..Default::default()
    };
    let line = points::generate(&rule).unwrap();
    assert_eq!(line.len(), 6);
    assert_eq!(line[0].xz, DVec2::ZERO);
    assert_eq!(line[5].xz, DVec2::new(-3., 4.));
    assert!((line[0].yaw.sin() - 0.6).abs() < 1e-9);
    rule.pattern = Pattern::Area;
    rule.extent = [64., -64.];
    rule.jitter = 0.8;
    rule.choices.push(Choice {
        weight: 3,
        ..Choice::new(Mesh::Sphere)
    });
    let a = points::generate(&rule).unwrap();
    let b = points::generate(&rule).unwrap();
    let mut separation = points::Distances::default();
    let mut kept: Vec<DVec2> = vec![];
    let mut spheres = 0;
    for (p, q) in a.iter().zip(&b) {
        assert_eq!(p.choice, q.choice);
        assert_eq!(p.xz, q.xz);
        assert!(p.xz.x >= 0. && p.xz.y <= 0.);
        spheres += p.choice;
        if separation.insert(p.xz, rule.spacing) {
            assert!(
                kept.iter()
                    .all(|x| p.xz.distance(*x) >= rule.spacing - 1e-9)
            );
            kept.push(p.xz);
        }
    }
    assert!((2750..3400).contains(&spheres), "{spheres}");
    assert!((1000..4096).contains(&kept.len()));
    rule.seed += 1;
    assert_ne!(a[11].xz, points::generate(&rule).unwrap()[11].xz);
    rule.extent[0] += 1.;
    assert!(points::generate(&rule).is_err());
    rule.choices[0].weight = 0;
    assert!(rule.validate().is_err());
}

fn command(level: &mut Level, e: &mut Engine, action: Command) {
    level.distribution.as_mut().unwrap().pending = Some(action);
    level.update_distribution(e);
    if let Some(error) = level.distribution.as_ref().and_then(|t| t.error.as_ref()) {
        panic!("{error}")
    }
}

#[test]
#[ignore = "requires Metal"]
fn scatter_edit_one_transaction_with_metal() -> crate::editor::Result<()> {
    use super::super::tests::{models, screenshot};
    let dir = models("pcg")?;
    let mut target = Capture::new(1216 + EXTRA_WIDTH, 720 + EXTRA_HEIGHT)?;
    let e = &mut target.engine;
    e.set_editor_viewport([0, VIEW_Y, 1216, 720]);
    let mut editor = Workspace::new(e, 0, false, false)?;
    editor.document(e, &dir, "main")?;
    let level = editor.gui.panel.level.as_mut().unwrap();
    let first = level.current.clone();
    level.distribute(None);
    level.update_distribution(e);
    let t = level.distribution.as_mut().unwrap();
    t.anchor.position = [-4., 0., -3.];
    t.rule.extent = [8., 6.];
    t.rule.scale = [1.; 2];
    t.rule.random_yaw_deg = 10.;
    t.rule.jitter = 0.;
    t.rule.choices = vec![
        Choice {
            weight: 3,
            ..Choice::new(Mesh::Model("assets/moss-chair.glb".into()))
        },
        Choice::new(Mesh::Model("assets/floor-lamp.glb".into())),
    ];
    t.rule.zones.push(Zone {
        center: [3., 3.],
        radius: 0.9,
    });
    let expected = t.rule.clone();
    command(level, e, Command::Preview);
    let candidate = level
        .distribution
        .as_ref()
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    assert_eq!((candidate.counts.kept, candidate.counts.blocked), (11, 1));
    let second = candidate.version.clone();
    assert_eq!(level.current.doc, first.doc);
    assert!(level.undo.is_empty() && !level.dirty());
    command(level, e, Command::Cancel);
    assert_eq!(level.current.doc, first.doc);
    level.distribute(None);
    level.update_distribution(e);
    let t = level.distribution.as_mut().unwrap();
    t.anchor.position = [-4., 0., -3.];
    t.rule = expected;
    command(level, e, Command::Preview);
    command(level, e, Command::Preview);
    if let Ok(out) = std::env::var("LUMA_PCG_CAPTURE") {
        fs::create_dir_all(&out)?;
        for (lang, code) in [(Lang::Tr, "tr"), (Lang::En, "en")] {
            editor.gui.panel.layout.lang = lang;
            for _ in 0..6 {
                target.engine.render(&target.view, &[], [0.; 4], 0.)?;
                editor.paint(&target.engine, &target.view, false)?;
            }
            screenshot(&target, Path::new(&out).join(format!("pcg-{code}.png")))?;
        }
    }
    let e = &mut target.engine;
    let level = editor.gui.panel.level.as_mut().unwrap();
    command(level, e, Command::Apply);
    assert_eq!(level.current.doc, second.doc);
    assert_eq!(level.undo.len(), 1);
    level.step(e, false)?;
    assert_eq!(level.current.doc, first.doc);
    level.step(e, true)?;
    level.save()?;
    let mut level = Level::open(&dir, "main")?;
    let group = "scatter-1";
    assert_eq!(level.current.doc, second.doc);
    let before = protected(&level.current, group)?;
    assert_eq!(before.len(), 11);
    level.distribute(Some(group.into()));
    level.update_distribution(e);
    level.distribution.as_mut().unwrap().rule.seed += 9;
    command(&mut level, e, Command::Preview);
    command(&mut level, e, Command::Apply);
    assert_ne!(level.current.doc, second.doc);
    assert_eq!(protected(&level.current, group)?, before);
    level.save()?;
    let mut changed = level.current.clone();
    changed.doc.nodes.last_mut().unwrap().transform.position[0] += 1.;
    level.change(e, changed, true)?;
    level.distribute(Some(group.into()));
    level.update_distribution(e);
    assert!(generate(level.distribution.as_ref().unwrap(), &level, e).is_err());
    command(&mut level, e, Command::Cancel);
    level.step(e, false)?;
    assert_eq!(protected(&level.current, group)?, before);
    let mut copy = level.current.clone();
    copy.duplicate(group)?;
    assert_eq!(
        copy.doc
            .nodes
            .iter()
            .filter(|n| n.scatter.is_some())
            .count(),
        1
    );
    fs::remove_dir_all(&dir)?;
    Ok(())
}
