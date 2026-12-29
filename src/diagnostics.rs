//! AI02-B · Yalnız istek üzerine, son çizilen sahnenin canlı nesnelerini okur.
//! Bir nesnenin kayıtta bulunması ekranda göründüğü anlamına gelmez.
use crate::{
    Engine,
    assets::Assets,
    scene::{Object, Playback, Scene, Shape},
};
use gltf::json::Value;
use std::collections::BTreeMap;

impl Engine {
    /// Yeni denemeden önce çağrılır. Aynı yoldaki değişen veya artık bulunmayan
    /// doku önceki GPU verisiyle örtülmesin. Oyun paketinin ayarlarını koru.
    #[cfg(feature = "diagnostics")]
    pub fn diagnostic_begin(&mut self) {
        let full_valley = self.assets.full_valley;
        let skip_static_lod = self.assets.skip_static_lod;
        self.assets = Assets::default();
        self.assets.full_valley = full_valley;
        self.assets.skip_static_lod = skip_static_lod;
        // Penceresiz Metal de bir model hatasında kalan sahneyi çizebilmeli.
        self.renderer.strict_assets = false;
        for scene in [&mut self.game, &mut self.sample] {
            scene.reset = true;
            scene.dirty = true;
            for (_, playback) in scene.world.query_mut::<&mut Playback>() {
                playback.diagnostic_error = None;
            }
        }
    }

    /// One-shot sounds may have stopped by the time an inventory is taken.
    #[cfg(feature = "diagnostics")]
    pub fn diagnostic_sound_count(&self) -> u32 {
        self.game.last_sound_id
    }

    #[cfg(feature = "diagnostics")]
    pub fn diagnostic_inventory(&self) -> String {
        self.diagnostic_data().to_string()
    }

    pub(crate) fn diagnostic_data(&self) -> Value {
        let scene = if self.show_sample {
            &self.sample
        } else {
            &self.game
        };
        let mut data = inventory(scene, &self.assets);
        if !scene.lights.is_empty() {
            data["lightLimit"] = crate::scene::MAX_LIGHTS.into();
            data["shadowFaceLimit"] = crate::renderer::SHADOW_FACES.into();
            data["lights"] = scene
                .lights
                .iter()
                .map(|lamp| {
                    let (faces, drawn) = self.renderer.shadow_usage(lamp.id);
                    let mut item = serde_json::json!({
                        "shadow":lamp.shadow,"shadowFaces":faces,"shadowFacesUpdated":drawn,
                        "id":lamp.id,"kind":lamp.kind,"position":lamp.position.to_array(),
                        "linearColor":lamp.color.to_array(),"intensity":lamp.intensity,
                        "range":lamp.range,"active":self.renderer.last_lights.contains(&lamp.id),
                    });
                    if lamp.kind == crate::scene::LightKind::Spot {
                        item["direction"] = lamp.direction.to_array().into();
                        item["angleDegrees"] = lamp.outer_angle.to_degrees().into();
                        item["penumbra"] = lamp.penumbra.into();
                    }
                    item
                })
                .collect();
        }
        if self.ui_active() {
            data["ui"] = self.ui.inventory(&scene.ui);
        }
        data
    }
}

fn inventory(scene: &Scene, assets: &Assets) -> Value {
    let mut data = Value::Null;
    data["schema"] = 1.into();
    let documents: Vec<_> = scene
        .documents
        .iter()
        .map(|m| {
            let nodes: Vec<_> = m
                .doc
                .nodes
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    serde_json::json!({
                        "id":n.id,"parent":n.parent,
                        "object":n.mesh.as_ref().map(|_|m.base+i as u32),
                        "light":n.light.as_ref().map(|_|m.lights+i as u32),
                        "vehicle":n.vehicle.as_ref().map(|_|m.base+i as u32),
                    })
                })
                .collect();
            serde_json::json!({"name":m.name,"schema":m.doc.schema,"instance":m.base,"nodes":nodes})
        })
        .collect();
    if !documents.is_empty() {
        data["documents"] = documents.into();
    }
    if let Some(p) = scene.physics.as_ref() {
        for (id, state) in p.telemetry() {
            data["vehicles"][id.to_string()] = serde_json::to_value(state).unwrap_or_default();
        }
    }
    // Kamera hücreye göre saklanır. Raporda tüm konumlar dünya metreleridir.
    let world = |p: glam::Vec3| Value::from((scene.origin + p.as_dvec3()).to_array());
    data["camera"]["position"] = world(scene.camera.eye);
    data["camera"]["target"] = world(scene.camera.focus);
    data["camera"]["fov"] = scene.camera.fov.into();
    if let Some(mount) = scene.camera.mount
        && let Ok(root) = scene.world.get::<&Object>(mount.root)
    {
        data["camera"]["vehicle"] = root.id.into();
        if mount.horizon {
            data["camera"]["horizon"] = true.into();
        }
        data["camera"]["up"] = mount.up.to_array().into();
    }
    // Only the game-owned lens belongs in the game inventory. Viewer
    // overrides (e.g. the editor's DOF switch) remain independent.
    let optics = scene.camera_settings;
    if optics.manual {
        data["camera"]["controls"] = "manual".into();
    }
    if let Some(style) = optics.style() {
        data["camera"]["style"] = serde_json::json!(style);
    }
    if optics.natural() {
        data["camera"]["look"] = "natural".into();
    }
    if optics.exposure_ev != 0. {
        data["camera"]["exposureEV"] = optics.exposure_ev.into();
    }
    if let Some(focus) = optics.focus(scene.camera.eye.distance(scene.camera.focus), false) {
        data["camera"]["focusDistance"] = focus.into();
        data["camera"]["fStop"] = optics.f_stop.unwrap_or(1.2).into();
    }
    data["sun"]["direction"] = scene.sun.to_array().into();
    data["sun"]["intensity"] = scene.power.into();

    let mut query = scene.world.query::<&Object>();
    let mut live: Vec<_> = query.iter().collect();
    live.sort_unstable_by_key(|(_, o)| o.id);
    let mut models = BTreeMap::new();
    let mut objects = Vec::with_capacity(live.len());
    for (entity, o) in live {
        let mut row = Value::Null;
        row["id"] = o.id.into();
        row["position"] = o.position.to_array().into();
        if scene.controlled_avatar() == Some(entity) {
            row["internal"] = true.into();
        }
        let kind = match &o.shape {
            Shape::Box => "box",
            Shape::Sphere => "sphere",
            Shape::Ground => "ground",
            Shape::Model(_) | Shape::Lantern => {
                let path = match &o.shape {
                    Shape::Model(path) => path.as_str(),
                    _ => "assets/sample.glb",
                };
                row["path"] = path.into();
                if let Some(meshes) = assets.meshes.get(&o.shape) {
                    let mut total = 0;
                    let mut anchored = 0;
                    for map in meshes.iter().filter_map(|m| m.chart.as_deref()) {
                        total += 1;
                        anchored += usize::from(map.applies(o.transform, scene.origin));
                    }
                    if total > 0 {
                        row["lightmap"]["parts"] = total.into();
                        row["lightmap"]["anchored"] = anchored.into();
                    }
                }
                if let Ok(playback) = scene.world.get::<&Playback>(entity)
                    && let Some(message) = playback.diagnostic_error.as_deref()
                {
                    row["animationError"] = message.into();
                }
                let (_, ids) = models
                    .entry(path)
                    .or_insert_with(|| (assets.meshes.contains_key(&o.shape), Vec::new()));
                ids.push(o.id);
                "model"
            }
        };
        row["kind"] = kind.into();
        objects.push(row);
    }
    data["objects"] = objects.into();
    data["models"] = models
        .into_iter()
        .map(|(path, (loaded, ids))| {
            let mut row = Value::Null;
            row["path"] = path.into();
            row["objectIds"] = ids.into();
            row["loaded"] = loaded.into();
            row["inputs"] = assets.model_inputs.get(path).cloned().into();
            row["report"] = assets.reports.get(path).cloned().unwrap_or(Value::Null);
            row
        })
        .collect();
    data["sounds"] = scene
        .sounds
        .iter()
        .map(|sound| {
            let mut row = Value::Null;
            row["id"] = sound.id.into();
            row["path"] = sound.path.as_str().into();
            row["follow"] = sound
                .follow
                .and_then(|e| scene.world.get::<&Object>(e).ok().map(|object| object.id))
                .into();
            row["clip"] = sound.clip.as_deref().into();
            row["loop"] = sound.looping.into();
            row
        })
        .collect();
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Animation, Commands, Object, Sound};

    #[test]
    fn animation_error_belongs_to_the_instance_and_ends_on_removal() {
        let mut scene = Scene::default();
        let assets = Assets::default();
        let mut c = Commands::default();
        let path = "assets/animation/crane.glb";
        let a = c.spawn(Object::model(path));
        let b = c.spawn(Object::model(path));
        c.animate(a, Animation::new("Flight"));
        c.animate(b, Animation::new("Missing"));
        scene.apply_commands(&mut c).unwrap();
        for (_, playback) in scene.world.query_mut::<&mut Playback>() {
            if playback.target() == Some("Missing") {
                playback.diagnostic_error = Some("Unknown glTF clip 'Missing'".into());
            }
        }
        let data = inventory(&scene, &assets);
        assert!(data["objects"][0].get("animationError").is_none());
        assert_eq!(
            data["objects"][1]["animationError"],
            "Unknown glTF clip 'Missing'"
        );
        c.remove(b);
        scene.apply_commands(&mut c).unwrap();
        let data = inventory(&scene, &assets);
        assert_eq!(data["objects"].as_array().unwrap().len(), 1);
        assert!(data["objects"][0].get("animationError").is_none());
    }

    #[test]
    fn vehicle_camera_reports_live_owner_and_world_coordinates() {
        let mut scene = Scene::default();
        let assets = Assets::default();
        let mut c = Commands::default();
        let id = c
            .vehicle(crate::vehicle::Vehicle::default().at([100_000., 2., 0.]))
            .unwrap();
        c.vehicle_camera(
            id,
            [-0.5, 0.5, 0.],
            [-0.5, 0.5, -1.],
            62.,
            Default::default(),
        );
        scene.apply_commands(&mut c).unwrap();
        let lens = &inventory(&scene, &assets)["camera"];
        assert_eq!(lens["controls"], "manual");
        assert_eq!(lens["vehicle"], id.get());
        assert_eq!(lens["up"], serde_json::json!([0., 1., 0.]));
        assert_eq!(lens["position"], serde_json::json!([99999.5, 2.5, 0.]));
        c.remove_vehicle(id);
        scene.apply_commands(&mut c).unwrap();
        let detached = &inventory(&scene, &assets)["camera"];
        assert!(detached.get("vehicle").is_none() && detached.get("up").is_none());
        assert_eq!(detached["position"], lens["position"]);
    }

    #[test]
    fn lens_inventory_uses_the_implicit_focus_and_clears_with_plain_cameras() {
        use crate::game::{CameraLook, CameraSettings};
        let mut scene = Scene::default();
        let assets = Assets::default();
        let mut c = Commands::default();
        c.camera_with(
            [0., 3., 4.],
            [0.; 3],
            41.,
            CameraSettings {
                manual: true,
                look: CameraLook::Natural,
                f_stop: Some(2.5),
                exposure_ev: -0.5,
                ..Default::default()
            },
        );
        scene.apply_commands(&mut c).unwrap();
        let data = inventory(&scene, &assets);
        let lens = &data["camera"];
        assert_eq!(lens["look"], "natural");
        assert_eq!(lens["controls"], "manual");
        assert_eq!(lens["exposureEV"], -0.5);
        assert_eq!(lens["focusDistance"], 5.);
        assert_eq!(lens["fStop"], 2.5);
        c.camera([0., 1., 4.], [0.; 3], 45.);
        scene.apply_commands(&mut c).unwrap();
        assert_eq!(
            inventory(&scene, &assets)["camera"]
                .as_object()
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn live_inventory_groups_shared_models_and_drops_stale_reports() {
        let mut scene = Scene::default();
        let mut assets = Assets::default();
        let path = "assets/bird.glb";
        let mut report = Value::Null;
        report["status"] = "error".into();
        assets.reports.insert(path.into(), report.clone());
        assets
            .model_inputs
            .insert(path.into(), vec![path.into(), "assets/wing.png".into()]);
        let mut commands = Commands::default();
        let a = commands.spawn(Object::model(path));
        let b = commands.spawn(Object::model(path).at([100_000.125, 2., 4.]));
        commands.sound(Sound::new("wings.wav").follow(b));
        commands.camera([100_000., 3., 8.], [100_000., 2., 0.], 40.);
        scene.apply_commands(&mut commands).unwrap();
        let data = inventory(&scene, &assets);
        assert_eq!(data["camera"]["position"][0], 100_000.);
        assert_eq!(data["objects"][1]["position"][0], 100_000.125);
        assert_eq!(
            data["models"][0]["objectIds"],
            Value::from([a.get(), b.get()])
        );
        assert_eq!(data["models"][0]["report"], report);
        assert_eq!(data["models"][0]["inputs"][1], "assets/wing.png");
        assert_eq!(data["sounds"][0]["follow"], b.get());
        commands.remove(a);
        commands.remove(b);
        commands.spawn(Object::sphere());
        scene.apply_commands(&mut commands).unwrap();
        let data = inventory(&scene, &assets);
        assert_eq!(data["objects"][0]["kind"], "sphere");
        assert!(data["models"].as_array().unwrap().is_empty());
        assert!(data["sounds"].as_array().unwrap().is_empty());
    }
}
