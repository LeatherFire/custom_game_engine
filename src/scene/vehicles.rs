use super::*;
use crate::{
    document::Pose,
    vehicle::{Telemetry, VehicleSpec},
};

impl Scene {
    pub(crate) fn vehicle(&self, id: u32) -> Option<&Telemetry> {
        self.physics.as_ref()?.vehicle(id)
    }
    pub(super) fn spawn_vehicle(
        &mut self,
        id: u32,
        first: u32,
        spec: VehicleSpec,
        p: Pose,
    ) -> Result<(), String> {
        spec.validate()?;
        if id == 0
            || id > 0xff_ffff
            || first == 0
            || first > 0x1000000 - spec.parts()
            || (first..first + spec.parts()).contains(&id)
            || std::iter::once(id)
                .chain(first..first + spec.parts())
                .any(|key| self.ids.contains_key(&key))
        {
            return Err("Araç kimlikleri kullanımda veya sınır dışında".into());
        }
        let mut spawn = |key: u32, obj: game::Object| -> Result<Entity, String> {
            self.execute(
                CommandSource::Rust,
                Command::Spawn(game::Id(key), obj.at(p.position.into())),
                &mut None,
            )?;
            Ok(self.ids[&key])
        };
        let chassis = spec.chassis.as_ref().map_or_else(
            || {
                game::Object::cube()
                    .color([26, 119, 174])
                    .surface(0.58, 0.23)
            },
            game::Object::model,
        );
        let root = spawn(id, chassis)?;
        let mut parts = Vec::with_capacity(spec.wheels.len());
        // Keep the historical wheel/upright slots stable when links change.
        let mut next_link = first + spec.wheels.len() as u32 * 2;
        for (i, w) in spec.wheels.iter().enumerate() {
            let key = first + i as u32 * 2;
            let rim = w.model.as_ref().or(spec.wheel_model.as_ref()).map_or_else(
                || game::Object::sphere().color([37, 38, 40]).surface(0., 0.88),
                game::Object::model,
            );
            let wheel = spawn(key, rim)?;
            let upright = w
                .upright
                .as_ref()
                .map(|path| spawn(key + 1, game::Object::model(path)))
                .transpose()?;
            let mut links = Vec::with_capacity(w.links.len());
            for link in &w.links {
                links.push(spawn(next_link, game::Object::model(&link.model))?);
                next_link += 1;
            }
            parts.push(crate::physics::WheelParts {
                wheel,
                upright,
                links,
            });
        }
        let mut panels = Vec::with_capacity(spec.panels.len());
        for p in &spec.panels {
            let mut piece = |path: &str| {
                let result = spawn(next_link, game::Object::model(path));
                next_link += 1;
                result
            };
            panels.push(crate::physics::PanelParts {
                panel: piece(&p.model)?,
                upper: p.upper_model.as_deref().map(piece).transpose()?,
            });
        }
        let mut instruments = Vec::new();
        for model in spec.instrument_models() {
            instruments.push(spawn(next_link, game::Object::model(model))?);
            next_link += 1;
        }
        debug_assert_eq!(next_link, first + spec.parts());
        if spec.lamps.is_some() {
            for entity in std::iter::once(root).chain(
                panels
                    .iter()
                    .flat_map(|p| std::iter::once(p.panel).chain(p.upper)),
            ) {
                self.world.get::<&mut Object>(entity).unwrap().lamp_owner = id;
            }
        }
        // Register once per chassis. The impact binding only preloads the file.
        for (kind, path) in spec.audio.iter().flat_map(|a| a.sources()) {
            self.add_sound(game::Sound::new(path).follow(game::Id(id)).looping(true))?;
            self.sounds.last_mut().unwrap().vehicle = Some(VehicleVoice::Layer(id, kind));
        }
        let physics = self.physics.get_or_insert_default();
        let pieces = crate::physics::VehicleParts {
            wheels: parts,
            panels,
            instruments,
        };
        physics.insert_vehicle(id, root, pieces, spec, (p.position, p.rotation));
        for entity in physics.rig_entities(id).unwrap() {
            self.world
                .insert_one(entity, Assembly(root, id))
                .expect("spawned vehicle");
        }
        physics.sync_vehicle(id, &mut self.world, self.origin);
        Ok(())
    }
    pub(super) fn reset_vehicle(&mut self, id: u32, p: Option<Pose>) -> Result<(), String> {
        let physics = self.physics.as_mut().ok_or("Araç yok")?;
        physics.reset_vehicle(id, p.map(|p| (p.position, p.rotation)))?;
        physics.sync_vehicle(id, &mut self.world, self.origin);
        let root = self.ids.get(&id).copied();
        self.sounds
            .retain(|s| s.follow != root || !matches!(s.vehicle, Some(VehicleVoice::Hit(..))));
        self.dirty = true;
        Ok(())
    }
    pub(crate) fn flush_vehicle_impacts(&mut self, active: bool) {
        let Some(physics) = self.physics.as_mut() else {
            return;
        };
        for (entity, path, rate, weight) in physics.take_impacts() {
            if !active {
                continue;
            }
            let Some(id) = self.last_sound_id.checked_add(1) else {
                continue;
            };
            self.last_sound_id = id;
            self.sounds.push(Sound {
                id,
                path: path.to_owned(),
                follow: Some(entity),
                clip: None,
                looping: false,
                resume_at: 0.,
                queued_seconds: 0.,
                sample: None,
                vehicle: Some(VehicleVoice::Hit(rate, weight)),
            });
        }
    }
    pub(super) fn remove_vehicle(&mut self, id: u32) -> Result<(), String> {
        if let Some(parts) = self.physics.as_ref().and_then(|p| p.rig_entities(id)) {
            for entity in parts {
                let key = self
                    .world
                    .get::<&Object>(entity)
                    .map_err(|_| "Eksik araç parçası")?
                    .id;
                self.ids.remove(&key);
                self.despawn(entity);
            }
            self.dirty = true;
            self.models_changed = true;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Vehicle, VehicleId, VehiclePanel};
    use glam::DQuat;

    fn panel_spec() -> VehicleSpec {
        let mut door = VehiclePanel::new("door", "assets/door.glb").hinge(
            [-0.8, 0.1, -0.9],
            [0., 2., 0.],
            -60.,
            0.5,
        );
        door.upper_model = Some("assets/sash.glb".into());
        let roof = VehiclePanel::new("roof", "assets/roof.glb");
        VehicleSpec {
            chassis: Some("assets/frame.glb".into()),
            panels: vec![door, roof],
            ..Default::default()
        }
    }
    fn check_pose(scene: &Scene, id: VehicleId, fraction: f64) {
        let root = scene.object(id.get()).unwrap();
        let q = root
            .transform
            .to_scale_rotation_translation()
            .1
            .as_dquat()
            .normalize();
        let p = root.position + q * DVec3::new(-0.8, 0.1, -0.9);
        let expected = q * DQuat::from_rotation_y(-60f64.to_radians() * fraction);
        let old = scene.object(id.get() + 9).unwrap();
        let upper = scene.object(id.get() + 10).unwrap();
        assert_eq!(old.transform, upper.transform);
        assert!(old.position.distance(p) < 1e-6);
        let (_, rotation, offset) = old.transform.to_scale_rotation_translation();
        assert!(offset.distance((p - scene.origin).as_vec3()) < 1e-5);
        assert!(rotation.as_dquat().normalize().dot(expected).abs() > 0.99999999);
    }

    #[test]
    fn vehicle_panels_share_pivots_without_cross_talk_in_distant_moving_cars() {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        let spec = panel_spec();
        let far = 100_000.000_008;
        c.camera([far, 4., 8.], [far, 0., 0.], 42.);
        let a = c
            .vehicle(Vehicle::new(spec.clone()).at([far, 5., 0.]).yaw(0.54))
            .unwrap();
        let b = c
            .vehicle(Vehicle::new(spec).at([far + 5., 5., 0.]).yaw(-1.21))
            .unwrap();
        assert_eq!(b.get(), a.get() + 12);
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..11 {
            c.panel(a, "door", 0.6);
            scene.apply_commands(&mut c).unwrap();
            scene.advance_physics(1. / 30.);
        }
        check_pose(&scene, a, 0.6);
        check_pose(&scene, b, 0.);
        c.panel(a, "door", 0.);
        scene.apply_commands(&mut c).unwrap();
        scene.advance_physics(0.1);
        // Retarget mid-stroke, keeping the displayed pose continuous.
        let prior = scene.object(a.get() + 9).unwrap().transform;
        c.panel(a, "door", 1.);
        scene.apply_commands(&mut c).unwrap();
        assert_eq!(prior, scene.object(a.get() + 9).unwrap().transform);
        for _ in 0..17 {
            scene.advance_physics(1. / 30.);
        }
        check_pose(&scene, a, 1.);
        c.reset_vehicle(a, None);
        c.remove_vehicle(b);
        scene.apply_commands(&mut c).unwrap();
        check_pose(&scene, a, 0.);
        assert!(scene.object(b.get() + 9).is_none());
        assert!(scene.object(b.get() + 10).is_none());
        for (id, key, target) in [
            (a, "roof", 1.),
            (b, "door", 1.),
            (a, "door", f64::NAN),
            (a, "door", 1.2),
            (a, "missing", 0.),
        ] {
            c.panel(id, key, target);
            assert!(scene.apply_commands(&mut c).is_err());
        }
        c.remove_vehicle(a);
        scene.apply_commands(&mut c).unwrap();
        assert_eq!(scene.world.len(), 0);
    }

    #[test]
    fn vehicle_panel_wire_is_bounded_and_unload_removes_all_models() {
        let mut c = Commands::default();
        let mut scene = Scene::default();
        let doc = serde_json::json!({"schema":1,"nodes":[{"id":"car","vehicle":panel_spec()}]});
        c.register_scene("level", &doc.to_string()).unwrap();
        let level = c.load("level").unwrap();
        let id = level.vehicle("car").unwrap();
        scene.apply_commands(&mut c).unwrap();
        let mut packet = vec![0.; 16];
        packet[0] = 66.;
        packet[1] = id.get() as f32;
        packet[2] = 0.5;
        packet[15] = 4.;
        packet.extend("door".bytes().map(f32::from));
        for (k, v) in [
            (1, 0.),
            (2, -0.1),
            (2, 1.1),
            (3, 1.),
            (15, 81.),
            (15, 5.),
            (16, 47.),
            (17, 888.),
        ] {
            let mut bad = packet.clone();
            bad[k] = v;
            assert!(scene.apply(&bad).is_err());
        }
        scene.apply(&packet).unwrap();
        for _ in 0..11 {
            scene.advance_physics(1. / 30.);
        }
        check_pose(&scene, id, 0.5);
        level.unload(&mut c);
        scene.apply_commands(&mut c).unwrap();
        assert_eq!(scene.world.len(), 0);
        assert!(scene.apply(&packet).is_err());
    }

    fn dashboard() -> game::VehicleInstruments {
        let dial = game::VehicleDial {
            model: "assets/steering.glb".into(),
            pivot: [-0.4, 0.34, -0.38],
            axis: [0., 0., 2.],
            angle_deg: -540.,
        };
        game::VehicleInstruments {
            steering_wheel: Some(dial.clone()),
            speedometer: Some(game::VehicleDial {
                model: "assets/needle.glb".into(),
                angle_deg: -225.,
                ..dial
            }),
            full_scale_mps: 3.,
            selector: Some(game::VehicleSelector {
                model: "assets/marker.glb".into(),
                reverse: [-0.01, 0.1, -0.125],
                neutral: [0., 0.1, -0.125],
                drive: [0.01, 0.1, -0.125],
            }),
        }
    }

    #[test]
    fn parked_suspension_does_not_rerender_a_stationary_studio() {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        let spec: VehicleSpec =
            serde_json::from_str(include_str!("../../scripts/vehicles/regent.json")).unwrap();
        let height = spec
            .wheels
            .iter()
            .map(|w| w.radius - w.center[1])
            .fold(0., f64::max);
        let id = c.vehicle(Vehicle::new(spec).at([0., height, 0.])).unwrap();
        c.spawn(
            game::Object::ground()
                .body(game::Body::Fixed)
                .size([220.; 3]),
        );
        c.drive_vehicle(
            id,
            game::Drive {
                handbrake: 1.,
                gear: Some(1),
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        let mut changes = [0; 12];
        let mut prev = std::collections::BTreeMap::new();
        let mut counts = std::collections::BTreeMap::new();
        for (second, dirty) in changes.iter_mut().enumerate() {
            for i in 0..60 {
                scene.dirty = false;
                scene.advance_physics([1. / 30., 1. / 120., 1. / 120.][i % 3]);
                *dirty += usize::from(scene.dirty);
                if second >= 3 {
                    for (_, o) in scene.world.query::<&Object>().iter() {
                        if let Some(old) = prev.insert(o.id, o.transform)
                            && old != o.transform
                        {
                            *counts.entry(o.id).or_insert(0) += 1;
                        }
                    }
                }
            }
        }
        assert!(
            changes[4..].iter().sum::<usize>() < 18,
            "{changes:?} {counts:?}"
        );
    }

    #[test]
    fn parked_rig_stops_invalidating_depth_and_wakes_on_commands() {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        let spec = VehicleSpec {
            instruments: Some(dashboard()),
            ..panel_spec()
        };
        let id = c.vehicle(Vehicle::new(spec).at([0., 0.61, 0.])).unwrap();
        c.spawn(
            game::Object::ground()
                .body(game::Body::Fixed)
                .size([90.; 3]),
        );
        c.vehicle_camera_horizon(id, [0., 1., 6.], [0., 1., 0.], 45., Default::default());
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..600 {
            scene.advance_physics(1. / 60.);
        }
        let mut dirty = 0;
        for _ in 0..180 {
            scene.dirty = false;
            scene.advance_physics(1. / 60.);
            dirty += u32::from(scene.dirty);
        }
        assert!(dirty < 10, "unexpected invalidations {dirty}");
        scene.dirty = false;
        c.panel(id, "door", 1.);
        scene.apply_commands(&mut c).unwrap();
        scene.advance_physics(1. / 30.);
        assert!(scene.dirty);
        let before = scene.object(id.get()).unwrap().position;
        c.drive_vehicle(
            id,
            game::Drive {
                throttle: 1.,
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..60 {
            scene.advance_physics(1. / 60.);
        }
        assert!(before.distance(scene.object(id.get()).unwrap().position) > 0.4);
    }

    #[test]
    fn vehicle_instruments_follow_engaged_gear_steering_and_road_speed() {
        let mut c = Commands::default();
        let mut scene = Scene::default();
        let far = 100_000.123;
        c.camera([far, 4., 7.], [far, 0., 0.], 48.);
        c.spawn(
            game::Object::ground()
                .body(game::Body::Fixed)
                .at([far, 0., 0.])
                .size([260.; 3]),
        );
        let spec = VehicleSpec {
            instruments: Some(dashboard()),
            ..panel_spec()
        };
        let id = c
            .vehicle(Vehicle::new(spec.clone()).at([far, 0.61, 0.]).yaw(0.33))
            .unwrap();
        let sentinel = c.spawn(game::Object::cube().at([far + 1., 0., 0.]));
        assert_eq!(sentinel.get(), id.get() + 15);
        scene.apply_commands(&mut c).unwrap();
        let verify = |scene: &Scene, rack: f64, ratio: f64, marker: f64| {
            let root = scene.object(id.get()).unwrap();
            let q = root
                .transform
                .to_scale_rotation_translation()
                .1
                .as_dquat()
                .normalize();
            for (slot, angle) in [(12, -540f64 * rack), (13, -225f64 * ratio)] {
                let dial = scene.object(id.get() + slot).unwrap();
                let r = dial
                    .transform
                    .to_scale_rotation_translation()
                    .1
                    .as_dquat()
                    .normalize();
                let pivot = root.position + q * DVec3::new(-0.4, 0.34, -0.38);
                assert!(dial.position.distance(pivot) < 1e-6);
                assert!(
                    r.dot(q * DQuat::from_rotation_z(angle.to_radians())).abs() > 0.999999,
                    "slot {slot}, angle {angle}"
                );
            }
            let centre = root.position + q * DVec3::new(marker, 0.1, -0.125);
            assert!(centre.distance(scene.object(id.get() + 14).unwrap().position) < 1e-6);
        };
        verify(&scene, 0., 0., 0.01);
        c.drive_vehicle(
            id,
            game::Drive {
                steer: 1.,
                gear: Some(-1),
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..2 {
            scene.advance_physics(1. / 60.);
        }
        assert!(scene.vehicle(id.get()).unwrap().shifting);
        assert!(scene.vehicle(id.get()).unwrap().gear > 0);
        for _ in 0..30 {
            scene.advance_physics(1. / 30.);
        }
        assert_eq!(scene.vehicle(id.get()).unwrap().gear, -1);
        verify(&scene, 1., 0., -0.01);
        c.drive_vehicle(
            id,
            game::Drive {
                gear: Some(0),
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..25 {
            scene.advance_physics(1. / 30.);
        }
        verify(&scene, 0., 0., 0.);
        c.drive_vehicle(
            id,
            game::Drive {
                throttle: 1.,
                gear: Some(1),
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        for _ in 0..65 {
            scene.advance_physics(1. / 30.);
        }
        assert!(scene.vehicle(id.get()).unwrap().speed > 3.);
        verify(&scene, 0., 1., 0.01);
        c.reset_vehicle(id, None);
        scene.apply_commands(&mut c).unwrap();
        verify(&scene, 0., 0., 0.01);
        c.remove_vehicle(id);
        scene.apply_commands(&mut c).unwrap();
        for i in 0..15 {
            assert!(scene.object(id.get() + i).is_none());
        }
        assert!(scene.object(sentinel.get()).is_some());
    }

    #[test]
    fn vehicle_instrument_validation_precedes_allocation() {
        let mut c = Commands::default();
        for condition in 0..6 {
            let mut items = dashboard();
            match condition {
                0 => items.steering_wheel.as_mut().unwrap().axis = [0.; 3],
                1 => items.full_scale_mps = f64::NAN,
                2 => items.selector.as_mut().unwrap().reverse = [f64::INFINITY; 3],
                3 => items.speedometer.as_mut().unwrap().angle_deg = 3601.,
                4 => items.selector.as_mut().unwrap().model = "assets/../selector.glb".into(),
                _ => items.steering_wheel.as_mut().unwrap().pivot[0] = 51.,
            }
            let spec = VehicleSpec {
                instruments: Some(items),
                ..Default::default()
            };
            assert!(c.vehicle(Vehicle::new(spec)).is_err());
        }
        assert_eq!(c.vehicle(Vehicle::new(panel_spec())).unwrap().get(), 1);
    }

    #[test]
    fn vehicle_panel_validation_precedes_id_allocation() {
        let mut c = Commands::default();
        for key in [
            "id", "axis", "pivot", "model", "count", "seconds", "angle", "upper",
        ] {
            let mut spec = panel_spec();
            let p = &mut spec.panels[0];
            match key {
                "id" => p.id = "roof".into(),
                "axis" => p.axis = [0.; 3],
                "pivot" => p.pivot[0] = f64::INFINITY,
                "model" => p.model = "assets/../other.glb".into(),
                "count" => {
                    spec.panels = (0..33)
                        .map(|i| VehiclePanel::new(format!("p{i}"), "assets/a.glb"))
                        .collect()
                }
                "seconds" => p.seconds = -1.,
                "angle" => p.angle_deg = 181.,
                "upper" => p.upper_model = Some("assets/other.txt".into()),
                _ => unreachable!(),
            }
            assert!(c.vehicle(Vehicle::new(spec)).is_err(), "{key}");
        }
        assert_eq!(c.vehicle(Vehicle::new(panel_spec())).unwrap().get(), 1);
    }
}
