//! U03 ile aynı ışın ve üçgenler. Editör malzeme/düğüm yerine hecs neslini
//! döndürür. Oyun tarafındaki parça boyama ve örtme davranışı değişmez.
use super::{Indices, Nearest, Part, Ray, Surface};
#[path = "editor_area.rs"]
mod area;
#[path = "editor_scatter.rs"]
mod scatter;
use crate::{
    Engine,
    assets::Geometry,
    mesh::Mesh,
    renderer::perspective,
    scene::{Camera, Object, Playback},
};
use glam::{DVec3, Mat3, Mat4, Vec3};
use hecs::Entity;

impl Surface {
    // Bölgesel arazide GLB parça aralıkları yeniden üretilmiş indisleri
    // tanımlamaz. Yalnız editör için tutulan yüzeyleri kısa aralıklara böl.
    pub(crate) fn editor_only(mesh: &mut Mesh, compact: Option<Vec<u16>>, count: u32) -> Box<Self> {
        const GROUP: u32 = 512 * 3;
        mesh.parts = (0..count)
            .step_by(GROUP as usize)
            .map(|i| Part::new(0, String::new(), i..i.saturating_add(GROUP).min(count)))
            .collect();
        Box::new(Self::new(mesh, compact, count))
    }

    // Dönmüş nesnenin sınır kutusu tabanın altına inebilir. Gerçekte
    // çizilen köşeleri kullan. Tek bir tıklama için, kare başına değil.
    fn bottom(&self, vertical: DVec3) -> f64 {
        let y = |i: u32| vertical.dot(self.positions[i as usize].as_dvec3());
        match &self.indices {
            Indices::Narrow(data) => data
                .iter()
                .map(|&i| y(i.into()))
                .fold(f64::INFINITY, f64::min),
            Indices::Wide(data) => data.iter().map(|&i| y(i)).fold(f64::INFINITY, f64::min),
        }
    }
}

fn triangles(mesh: &Geometry) -> Option<&Surface> {
    mesh.pick.as_deref().or(mesh.editor_pick.as_deref())
}

fn bounds(meshes: &[Geometry]) -> Option<(Vec3, Vec3)> {
    meshes
        .iter()
        .map(|m| (m.min, m.max))
        .reduce(|(a, b), (c, d)| (a.min(c), b.max(d)))
}

fn corners(transform: Mat4, min: Vec3, max: Vec3) -> [[f32; 3]; 8] {
    std::array::from_fn(|i| {
        let point = Vec3::from_array(std::array::from_fn(|axis| {
            if i & (1 << axis) == 0 {
                min[axis]
            } else {
                max[axis]
            }
        }));
        transform.transform_point3(point).to_array()
    })
}

fn clip(camera: Camera, aspect: f32) -> Mat4 {
    let dir = (camera.focus - camera.eye).normalize();
    perspective(camera.fov.to_radians(), aspect) * Mat4::look_to_rh(camera.eye, dir, camera.up(dir))
}

impl Engine {
    /// Editör ve seçim için fiziksel görüş alanı. TAA örnek kayması yok.
    pub fn editor_camera(&self) -> (Mat4, [f64; 3]) {
        let scene = self.editor_source();
        (
            clip(scene.camera, self.size.0 as f32 / self.size.1 as f32),
            scene.origin.to_array(),
        )
    }

    /// Sol üst (0,0), sağ alt (1,1). Panel alanı çağıran tarafından çıkarılır.
    pub fn editor_pick(&self, x: f32, y: f32) -> Option<u64> {
        let scene = self.editor_source();
        let aspect = self.size.0 as f32 / self.size.1 as f32;
        let (ray, far) = Ray::view(scene.camera, aspect, [x, y])?;
        let (entity, _) = self.editor_trace(ray, far, None)?;
        // En yakın yüzey kilitliyse arkasındaki nesneye tıklanamaz.
        let hit = entity.to_bits().get();
        if !scene.editor_pick_locked.is_empty()
            && scene
                .editor_pick_locked
                .contains(&self.editor_object_id(hit)?)
        {
            return None;
        }
        Some(hit)
    }

    /// Yeni eklenen bir nesne için 3B yerleştirme noktası. Önce ışın temasıyla
    /// yüzey arar, boşlukta yatay zemin düzlemini veya kamera önünü seçer.
    pub fn editor_place_point(&self, x: f32, y: f32) -> Option<[f64; 3]> {
        let scene = self.editor_source();
        let aspect = self.size.0 as f32 / self.size.1 as f32;
        let (ray, far) = Ray::view(scene.camera, aspect, [x, y])?;
        let origin = ray.origin;
        let direction = ray.direction;
        let local = if let Some((_, depth)) = self.editor_trace(ray, far, None) {
            origin + direction * depth
        } else {
            let plane_y = -scene.origin.y;
            let t = if direction.y.abs() > 1e-4 {
                (plane_y - origin.y) / direction.y
            } else {
                -1.
            };
            if t > 0.3 && t < 60. {
                origin + direction * t
            } else {
                origin + direction * 5.
            }
        };
        let world = scene.origin + local;
        world.is_finite().then_some(world.to_array())
    }

    /// Nesnenin yerel taban yüksekliğini (pivot → en alt nokta) döndürür.
    /// Yeni eklenen nesnenin altını doğrudan bırakılan yüzeye oturtmak için kullanılır.
    pub fn editor_bottom_offset(&self, key: u64) -> Option<f64> {
        let scene = self.editor_source();
        let entity = Entity::from_bits(key)?;
        let object = scene.world.get::<&Object>(entity).ok()?;
        let meshes = self.assets.meshes.get(&object.shape)?;
        let basis = Mat3::from_mat4(object.transform).as_dmat3();
        let vertical = basis.row(1);
        let bottom = meshes
            .iter()
            .filter_map(triangles)
            .map(|s| s.bottom(vertical))
            .reduce(f64::min)?;
        bottom.is_finite().then_some(bottom)
    }

    // `drop` varsa yalnız sabit, bitki olmayan, kendisi dışındaki yüzeylere otur.
    fn editor_trace(&self, view: Ray, depth: f64, drop: Option<Entity>) -> Option<(Entity, f64)> {
        let scene = self.editor_source();
        let mut nearest = Nearest { depth, part: None };
        let mut hit = None;
        for (entity, object) in scene.world.query::<&Object>().iter() {
            if Some(entity) == scene.hidden_avatar
                || Some(entity) == drop
                || scene.editor_hidden.contains(&object.id)
            {
                continue;
            }
            let Some(meshes) = self.assets.meshes.get(&object.shape) else {
                continue;
            };
            if drop.is_some()
                && (meshes.iter().any(|mesh| mesh.plant.is_some())
                    || scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity))
                    || scene.world.satisfies::<&Playback>(entity).unwrap_or(false))
            {
                continue;
            }
            let Some(ray) = view.local(object.transform, object.position - scene.origin) else {
                continue;
            };
            // Yerleşik küp, küre ve zemin bir parçaya ait değildir. En yakın
            // uzaklığın değişmesi, bu üç nesnede de geçerli bir isabettir.
            let before = nearest.depth;
            for mesh in meshes {
                if let Some(surface) = triangles(mesh)
                    && ray.overlaps(mesh.min, mesh.max, nearest.depth)
                {
                    surface.intersect(&ray, object.id, &mut nearest);
                }
            }
            if nearest.depth < before {
                hit = Some(entity);
            }
        }
        hit.map(|entity| (entity, nearest.depth))
    }

    /// Her köşe kameranın yerel başlangıcına göre. Bitler 0/1/2 → X/Y/Z.
    pub fn editor_bounds(&self, key: u64) -> Option<[[f32; 3]; 8]> {
        let scene = self.editor_source();
        let object = scene.world.get::<&Object>(Entity::from_bits(key)?).ok()?;
        let (min, max) = bounds(self.assets.meshes.get(&object.shape)?)?;
        Some(corners(object.transform, min, max))
    }

    /// Smallest translation between the eight oriented bounding corners of
    /// each object. Work in absolute f64, never in the rebased GPU matrices.
    /// This joins bounds, not arbitrary vertices, unrounded edges or pivots.
    pub fn editor_corner_offset(&self, source: u64, target: u64) -> Option<[f64; 3]> {
        if source == target {
            return None;
        }
        let scene = self.editor_source();
        let points = |key| -> Option<[DVec3; 8]> {
            let entity = Entity::from_bits(key)?;
            let object = scene.world.get::<&Object>(entity).ok()?;
            if scene.editor_hidden.contains(&object.id)
                || matches!(object.shape, crate::scene::Shape::Ground)
                || scene.controlled_avatar() == Some(entity)
                || scene.world.satisfies::<&Playback>(entity).unwrap_or(false)
                || scene.physics.as_ref().is_some_and(|p| p.is_dynamic(entity))
            {
                return None;
            }
            let (min, max) = bounds(self.assets.meshes.get(&object.shape)?)?;
            let basis = Mat3::from_mat4(object.transform).as_dmat3();
            Some(std::array::from_fn(|bits| {
                let local = Vec3::from_array(std::array::from_fn(|axis| {
                    if bits & (1 << axis) == 0 {
                        min[axis]
                    } else {
                        max[axis]
                    }
                }));
                object.position + basis * local.as_dvec3()
            }))
        };
        let a = points(source)?;
        let b = points(target)?;
        a.iter()
            .flat_map(|from| b.iter().map(move |to| *to - *from))
            .filter(|v| v.is_finite())
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .map(|d| d.to_array())
    }

    /// Merkezin altındaki ilk sabit üçgene tabanı getir. Sonuç mutlak
    /// koordinatta yeni Y'dir. Eğimli zeminde bu tek bir temas örneğidir.
    pub fn editor_ground_y(&self, key: u64) -> Option<f64> {
        let scene = self.editor_source();
        let entity = Entity::from_bits(key)?;
        let object = scene.world.get::<&Object>(entity).ok()?;
        let meshes = self.assets.meshes.get(&object.shape)?;
        let (min, max) = bounds(meshes)?;
        let basis = Mat3::from_mat4(object.transform).as_dmat3();
        let vertical = basis.row(1);
        let bottom = meshes
            .iter()
            .filter_map(triangles)
            .map(|s| s.bottom(vertical))
            .reduce(f64::min)?;
        let half = (max.as_dvec3() - min.as_dvec3()) * 0.5;
        let mut start = object.position - scene.origin + basis * (min.as_dvec3() + half);
        start.y += vertical.abs().dot(half);
        let ray = Ray {
            origin: start,
            direction: DVec3::NEG_Y,
            mirrored: false,
            near: 0.,
        };
        let (_, distance) = self.editor_trace(ray, f64::INFINITY, Some(entity))?;
        let y = scene.origin.y + (start.y - distance - bottom);
        y.is_finite().then_some(y)
    }
}

#[cfg(test)]
#[path = "editor_pick_tests.rs"]
mod tests;
