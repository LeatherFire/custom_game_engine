//! Native editörün son çizilen sahneye salt okunur bakışı.
//! Oyunun kimliği sahneye aittir. Aynı kimliğin yeniden kullanımını hecs nesli ayırır.
use crate::{
    Engine,
    assets::Assets,
    scene::{Object, Playback, Scene, Shape},
};
use glam::{EulerRot, Mat4};
use hecs::Entity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ground,
    Box,
    Sphere,
    Model,
    Character,
}

pub struct Instance {
    entity: Entity,
    pub id: u32,
    pub kind: Kind,
    pub path: Option<String>,
    pub position: [f64; 3],
    transform: Mat4,
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub lod: usize,
    pub dynamic: bool,
    pub animated: bool,
    pub loaded: bool,
}

impl Instance {
    pub fn key(&self) -> u64 {
        self.entity.to_bits().get()
    }

    /// Y-X-Z bileşimi. Saf Y dönüşü 90 dereceyi geçse de X ve Z sıfır kalır.
    pub fn rotation_and_scale(&self) -> ([f32; 3], [f32; 3]) {
        let (scale, rotation, _) = self.transform.to_scale_rotation_translation();
        let (y, x, z) = rotation.to_euler(EulerRot::YXZ);
        ([x, y, z].map(f32::to_degrees), scale.to_array())
    }

    fn new(scene: &Scene, entity: Entity, obj: &Object) -> Self {
        let (kind, path) = match &obj.shape {
            Shape::Ground => (Kind::Ground, None),
            Shape::Box => (Kind::Box, None),
            Shape::Sphere => (Kind::Sphere, None),
            Shape::Model(path) => (Kind::Model, Some(path.clone())),
            Shape::Lantern => (Kind::Model, Some("assets/sample.glb".into())),
        };
        Self {
            entity,
            id: obj.id,
            kind: if Some(entity) == scene.controlled_avatar() {
                Kind::Character
            } else {
                kind
            },
            path,
            position: obj.position.to_array(),
            transform: obj.transform,
            color: obj.color.to_array(),
            metallic: obj.metallic,
            roughness: obj.roughness,
            lod: obj.lod,
            dynamic: scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity)),
            animated: false,
            loaded: false,
        }
    }
}

pub struct Sound {
    pub id: u32,
    pub path: String,
    pub follow: Option<u32>,
    pub clip: Option<String>,
    pub looping: bool,
}

#[derive(Default)]
pub struct Snapshot {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub fov: f32,
    pub sun: [f32; 3],
    pub intensity: f32,
    pub objects: Vec<Instance>,
    pub sounds: Vec<Sound>,
    generation: Option<(bool, u64)>,
}

impl Engine {
    fn editor_source(&self) -> &Scene {
        if self.show_sample {
            &self.sample
        } else {
            &self.game
        }
    }

    /// Kameranın geçmişi yenilendiğinde sahne kimliği korunur.
    pub fn editor_scene_key(&self) -> (bool, u64, u32) {
        let s = self.editor_source();
        (self.show_sample, s.audio_generation, s.world.len())
    }
}

impl Snapshot {
    /// Yeni sahneye geçildiyse eski seçimi bırakmak için true döner.
    pub fn sync(&mut self, engine: &Engine) -> bool {
        self.read(engine.editor_source(), engine.show_sample, &engine.assets)
    }

    fn read(&mut self, scene: &Scene, sample: bool, assets: &Assets) -> bool {
        let generation = (sample, scene.audio_generation);
        let changed = self.generation != Some(generation);
        self.generation = Some(generation);
        self.eye = (scene.origin + scene.camera.eye.as_dvec3()).to_array();
        self.target = (scene.origin + scene.camera.focus.as_dvec3()).to_array();
        self.fov = scene.camera.fov;
        self.sun = scene.sun.to_array();
        self.intensity = scene.power;

        // Salt kamera hareketinde binlerce model yolunu yeniden kopyalama.
        // Örnek fener sahnesinin ids dizini boş, asıl kaynak hecs dünyası.
        if changed
            || self.objects.len() != scene.world.len() as usize
            || self
                .objects
                .iter()
                .any(|item| !scene.world.contains(item.entity))
        {
            self.objects.clear();
            for (entity, obj) in scene.world.query::<&Object>().iter() {
                self.objects.push(Instance::new(scene, entity, obj));
            }
            self.objects.sort_unstable_by_key(|i| i.id);
        }
        for item in &mut self.objects {
            let obj = scene
                .world
                .get::<&Object>(item.entity)
                .expect("live scene object");
            item.position = obj.position.to_array();
            item.transform = obj.transform;
            item.lod = obj.lod;
            if item.path.is_some() {
                item.animated = scene
                    .world
                    .satisfies::<&Playback>(item.entity)
                    .unwrap_or(false);
                item.loaded = assets.meshes.contains_key(&obj.shape);
            }
        }
        self.sounds.clear();
        self.sounds.extend(scene.sounds.iter().map(|s| {
            Sound {
                id: s.id,
                path: s.path.clone(),
                clip: s.clip.clone(),
                looping: s.looping,
                follow: s
                    .follow
                    .and_then(|e| scene.world.get::<&Object>(e).ok().map(|o| o.id)),
            }
        }));
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Commands, Object as GameObject, Sound as GameSound, Transform};

    #[test]
    fn inspection_tracks_absolute_coordinates_and_scene_identity() {
        let mut scene = Scene::default();
        let mut snapshot = Snapshot::default();
        let assets = Assets::default();
        let mut commands = Commands::default();
        let id = commands.spawn(
            GameObject::cube()
                .at([100_000.125, 0., 0.])
                .size([1., 2., 3.])
                .yaw(2.),
        );
        commands.camera([100_000., 2., 7.], [100_000., 1., 0.], 40.);
        commands.sound(GameSound::new("wings.wav").follow(id));
        scene.apply_commands(&mut commands).unwrap();
        assert!(snapshot.read(&scene, false, &assets));
        assert_eq!(snapshot.eye, [100_000., 2., 7.]);
        assert_eq!(snapshot.target, [100_000., 1., 0.]);
        assert_eq!(snapshot.sounds[0].follow, Some(id.get()));
        let object = &snapshot.objects[0];
        assert_eq!(object.position[0], 100_000.125);
        let (rotation, scale) = object.rotation_and_scale();
        assert!((rotation[1] - 2_f32.to_degrees()).abs() < 0.001);
        assert!((scale[2] - 3.).abs() < 0.001);
        let key = object.key();
        commands.set(
            id,
            Transform {
                position: [4., 5., 6.],
                ..Default::default()
            },
        );
        scene.apply_commands(&mut commands).unwrap();
        assert!(!snapshot.read(&scene, false, &assets));
        assert_eq!(snapshot.objects[0].position, [4., 5., 6.]);
        assert_eq!(snapshot.objects[0].key(), key);
        commands.remove(id);
        commands.spawn(GameObject::sphere());
        scene.apply_commands(&mut commands).unwrap();
        assert!(!snapshot.read(&scene, false, &assets));
        assert_ne!(snapshot.objects[0].key(), key);
        assert_eq!(snapshot.objects[0].kind, Kind::Sphere);
        assert!(snapshot.sounds.is_empty());
        commands.reset();
        commands.spawn(GameObject::ground());
        scene.apply_commands(&mut commands).unwrap();
        assert!(snapshot.read(&scene, false, &assets));
        assert_eq!(snapshot.objects[0].kind, Kind::Ground);
        assert!(snapshot.read(&Scene::sample(), true, &assets));
        assert_eq!(snapshot.objects.len(), 2);
        assert_eq!(
            snapshot.objects[1].path.as_deref(),
            Some("assets/sample.glb")
        );
    }
}
