//! Real editor placement, disk round trip and two drives against the same cube.
use super::*;
use crate::editor::{EXTRA_HEIGHT, EXTRA_WIDTH, Preview, VIEW_Y, dock::Tab, theme::Lang};

#[test]
#[ignore = "requires Metal and a disposable copy of the Regent project"]
fn project_obstacle_with_metal() -> crate::editor::Result<()> {
    let root = std::path::PathBuf::from(std::env::var("LUMA_OBSTACLE_TEST")?).canonicalize()?;
    let out = root.join("metal");
    fs::create_dir_all(&out)?;
    let dir = root.join("regent");
    let path = dir.join("scenes/main.luma.scene.json");
    // Only write to the explicitly prepared test fixture.
    assert_eq!(fs::read(root.join("fixture.json"))?, fs::read(&path)?);
    let mut target = Capture::new(1920 + EXTRA_WIDTH, 1080 + EXTRA_HEIGHT)?;
    target.engine.set_editor_viewport([0, VIEW_Y, 1920, 1080]);
    let mut preview = Preview::new(&target.engine, 0, false, false)?;
    preview.document(&mut target.engine, &dir, "main")?;
    let p = &mut preview.gui.panel;
    p.layout.lang = Lang::Tr;
    p.tab(Tab::Content);
    p.tab(Tab::Tree);
    p.tab(Tab::World);
    p.document_action(&mut target.engine, Action::AddBox);
    let level = p.level.as_mut().unwrap();
    let mut v = level.current.clone();
    let i = level.selection().unwrap();
    let car = v.doc.index("regent")?;
    assert_eq!(i, 4);
    let x = v.doc.nodes[car].transform.position[0];
    let n = &mut v.doc.nodes[i];
    assert_eq!(n.mesh, Some(Mesh::Box));
    assert_eq!(n.body, Some(Body::default()));
    n.transform.position = [x, 0.5, -5.];
    level.change(&mut target.engine, v.clone(), true)?;
    level.step(&mut target.engine, false)?;
    level.step(&mut target.engine, true)?;
    assert_eq!(level.current.doc, v.doc);
    level.save()?;
    preview.document(&mut target.engine, &dir, "main")?;
    let saved = fs::read(&path)?;
    let level = preview.gui.panel.level.as_mut().unwrap();
    assert_eq!(level.current.doc, v.doc);
    level.current.selected = v.selected.clone();
    let inspect = Viewpoint {
        eye: [-14., 5.4, -4.6],
        target: [x, 0.48, 0.35],
        fov: 36.,
    };
    let mut samples = Vec::new();
    for fixed in [true, false] {
        let panel = &mut preview.gui.panel;
        let level = panel.level.as_mut().unwrap();
        let tag = if fixed { "fixed" } else { "off" };
        if !fixed {
            let mut next = v.clone();
            next.doc.nodes[i].body = None;
            level.change(&mut target.engine, next, true)?;
            panel.layout.lang = Lang::En;
        }
        level.colliders = true;
        level.reveal_node = true;
        target.engine.editor_set_viewpoint(inspect, true)?;
        for _ in 0..18 {
            target.engine.render(&target.view, &[], [0.; 4], 0.)?;
            preview.paint(&target.engine, &target.view, false)?;
        }
        screenshot(&target, out.join(format!("{tag}.png")))?;
        let panel = &mut preview.gui.panel;
        let level = panel.level.as_mut().unwrap();
        assert_eq!(level.dirty(), !fixed);
        level.set_running(&mut target.engine, true)?;
        panel.tools.editing = false;
        level.ride.camera = 4;
        let id = target.engine.editor_vehicle(car as u32 + 1).unwrap();
        let mut min_z = f64::INFINITY;
        let mut max_speed = 0_f64;
        let mut rows = vec![];
        assert!(target.engine.action_key("KeyW", true));
        for frame in 1..=120 {
            let dt = 1. / 30.;
            let level = preview.gui.panel.level.as_mut().unwrap();
            level.drive(&mut target.engine, [0.; 4], [0.; 4], dt)?;
            target.engine.render(&target.view, &[], [0.; 4], dt)?;
            let world = target.engine.world();
            let t = world.vehicle(id).unwrap();
            min_z = min_z.min(t.position[2]);
            max_speed = max_speed.max(t.speed);
            rows.push([frame as f64, t.position[0], t.position[2], t.speed]);
            preview.paint(&target.engine, &target.view, false)?;
            if (fixed && frame == 120) || (!fixed && frame == 70) {
                screenshot(&target, out.join(format!("{tag}-drive.png")))?;
            }
        }
        target.engine.action_key("KeyW", false);
        let speed = rows.last().unwrap()[3];
        let end_z = rows.last().unwrap()[2];
        eprintln!(
            "Metal · {tag} · min Z {min_z:.3} m · final Z {end_z:.3} m · peak {max_speed:.3} m/s · final {speed:.3} m/s"
        );
        assert!(max_speed > 4.);
        if fixed {
            let car_size = v.doc.nodes[car].vehicle.as_ref().unwrap().size[2];
            let stop_z = -5. + (car_size + 1.) / 2.;
            assert!((min_z - stop_z).abs() < 0.10 && speed.abs() < 0.15);
            assert!(
                rows[105..]
                    .iter()
                    .all(|s| s[3].abs() < 0.15 && (s[2] - stop_z).abs() < 0.10)
            );
        } else {
            assert!(min_z < -12. && speed > 8.);
        }
        samples.push(serde_json::json!({"collision":tag,"minZ":min_z,"peakSpeed":max_speed,"speed":speed,"frames":rows}));
        let panel = &mut preview.gui.panel;
        panel
            .level
            .as_mut()
            .unwrap()
            .set_running(&mut target.engine, false)?;
        panel.tools.editing = true;
        assert_eq!(panel.level.as_ref().unwrap().current.selected, v.selected);
        assert_eq!(fs::read(&path)?, saved);
    }
    let level = preview.gui.panel.level.as_mut().unwrap();
    level.step(&mut target.engine, false)?;
    assert_eq!(level.current.doc, v.doc);
    assert!(!level.dirty());
    fs::write(
        out.join("motion.json"),
        serde_json::to_vec_pretty(&samples)?,
    )?;
    Ok(())
}
