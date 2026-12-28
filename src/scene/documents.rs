//! Tek kurulum yolu. Oyun komutları, proje önizlemesi ve TS ayrıştırıcısı
//! aynı dönüşüm, malzeme, ışık, gövde ve yaşam döngüsü kodunu kullanır.
use super::*;
use crate::document::{Local, Node, Pose};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Documents {
    loaded: BTreeMap<u32, Live>,
    pub(super) camera: Option<(u32, View)>,
    pub(super) sun: Option<(u32, Vec3, f32)>,
}
struct Live {
    mount: game::Mount,
    poses: Vec<Pose>,
}

impl Documents {
    /// Use the last explicit setting in mount order, like the active sun.
    pub(crate) fn fog_enabled(&self) -> bool {
        self.loaded
            .values()
            .rev()
            .find_map(|live| live.mount.doc.fog)
            .unwrap_or(true)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &game::Mount> {
        self.loaded.values().map(|x| &x.mount)
    }
}

impl Scene {
    pub(super) fn load_scene(
        &mut self,
        m: game::Mount,
        view: &mut Option<View>,
    ) -> Result<(), String> {
        let resolved = m.doc.resolve()?;
        let count = m.doc.slots();
        let overlap = |a: u32, b: u32, len: u32| a < b + len && b < a + count;
        if self.documents.iter().any(|other| {
            overlap(m.base, other.base, other.doc.slots())
                || overlap(m.lights, other.lights, other.doc.slots())
        }) || (0..count)
            .any(|i| self.ids.contains_key(&(m.base + i)) || self.light(m.lights + i).is_some())
        {
            return Err("Sahne kimlik aralığı kullanımda".into());
        }
        for (i, n) in m.doc.nodes.iter().enumerate() {
            self.sync_node(&m, i, n, resolved[i], true, view)?;
        }
        let fog = self.documents.fog_enabled();
        self.documents.loaded.insert(
            m.base,
            Live {
                mount: m,
                poses: resolved,
            },
        );
        self.dirty |= self.documents.fog_enabled() != fog;
        Ok(())
    }
    pub(super) fn set_local(
        &mut self,
        base: u32,
        index: usize,
        local: Local,
        view: &mut Option<View>,
    ) -> Result<(), String> {
        let Some(live) = self.documents.loaded.get(&base) else {
            return Err("Sahne artık yüklü değil".into());
        };
        let mut next = live.mount.clone();
        let nodes = &mut std::sync::Arc::make_mut(&mut next.doc).nodes;
        nodes
            .get_mut(index)
            .ok_or("Geçersiz nesne sırası")?
            .transform = local;
        let poses = next.doc.resolve()?;
        let changes: Vec<_> = poses
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                (*p != live.poses[i]
                    || (index == i
                        && (next.doc.nodes[i].vehicle.is_some()
                            || next.doc.nodes[i].body.is_some_and(|b| b.dynamic))))
                .then_some(i)
            })
            .collect();
        for i in changes {
            self.sync_node(&next, i, &next.doc.nodes[i], poses[i], false, view)?;
        }
        self.documents
            .loaded
            .insert(base, Live { mount: next, poses });
        Ok(())
    }

    fn sync_node(
        &mut self,
        m: &game::Mount,
        i: usize,
        n: &Node,
        p: Pose,
        spawn: bool,
        view: &mut Option<View>,
    ) -> Result<(), String> {
        let id = game::Id(m.base + i as u32);
        let source = CommandSource::Rust;
        if let Some(spec) = &n.vehicle {
            if spawn {
                self.spawn_vehicle(id.get(), m.base + m.doc.wheel_offset(i), spec.clone(), p)?;
            } else {
                self.reset_vehicle(id.get(), Some(p))?;
            }
        }
        if let Some(object) = n.object(p)? {
            if spawn {
                self.execute(source, Command::Spawn(id, object), view)?;
            }
            if let Some(&entity) = self.ids.get(&id.get()) {
                let mut obj = self.world.get::<&mut Object>(entity).unwrap();
                obj.position = p.position;
                obj.transform = Mat4::from_scale_rotation_translation(
                    p.scale.as_vec3(),
                    p.rotation.as_quat(),
                    (p.position - self.origin).as_vec3(),
                );
                if spawn {
                    obj.previous = obj.transform;
                }
                self.dirty = true;
                if let Some(b) = n.body {
                    let phys = self.physics.get_or_insert_default();
                    let spec = b.shape(&obj.shape, p.scale)?;
                    if !spawn {
                        phys.remove(entity);
                    }
                    phys.insert_oriented(entity, spec, p.position, p.rotation);
                }
            }
            if spawn && let Some(a) = &n.animation {
                self.execute(
                    source,
                    Command::Animate(
                        id,
                        game::Animation {
                            clip: a.clip.clone(),
                            speed: a.speed,
                            start: 0.,
                            looping: a.looping,
                        },
                    ),
                    view,
                )?;
            }
            if spawn && let Some(s) = &n.sound {
                self.add_sound(game::Sound::new(&s.path).follow(id).looping(s.looping))?;
            }
        }
        if let Some(l) = &n.light {
            let light_id = m.lights + i as u32;
            if spawn || self.light(light_id).is_some() {
                let settings = l.settings(p)?;
                if !spawn && let Some(old) = self.light(light_id) {
                    // Oyun ışığın rengini veya şiddetini değiştirmiş olabilir.
                    let position = settings.light.position;
                    let direction = settings.light.direction;
                    let mut updated = *old;
                    updated.position = position.into();
                    if updated.kind == LightKind::Spot {
                        updated.direction = Vec3::from_array(direction).normalize()
                    }
                    if *old != updated {
                        *self.lights.iter_mut().find(|x| x.id == light_id).unwrap() = updated;
                        self.lights_dirty = true;
                    }
                } else {
                    self.upsert_light(source, light_id, settings, true)?;
                }
            }
        }
        if let Some(c) = &n.camera
            && (spawn
                || self
                    .documents
                    .camera
                    .is_some_and(|(owner, _)| owner == m.base))
        {
            let restore = self
                .documents
                .camera
                .map(|(_, original)| original)
                .or(*view)
                .unwrap_or_else(|| self.current_view());
            self.documents.camera = Some((m.base, restore));
            *view = Some(View::world(
                p.position,
                p.position - p.rotation * DVec3::Z * c.distance,
                c.fov,
                c.settings(),
            ));
        }
        if let Some(s) = &n.sun
            && (spawn
                || self
                    .documents
                    .sun
                    .is_some_and(|(owner, _, _)| owner == m.base))
        {
            let (_, direction, power) = self.documents.sun.unwrap_or((0, self.sun, self.power));
            self.documents.sun = Some((m.base, direction, power));
            self.sun = (p.rotation * DVec3::Z).as_vec3();
            self.power = s.intensity;
        }
        Ok(())
    }

    pub(super) fn unload_scene(&mut self, key: u32, view: &mut Option<View>) -> Result<(), String> {
        let fog = self.documents.fog_enabled();
        let current = self
            .documents
            .loaded
            .remove(&key)
            .ok_or("Sahne artık yüklü değil")?;
        self.dirty |= self.documents.fog_enabled() != fog;
        let m = current.mount;
        for (i, n) in m.doc.nodes.iter().enumerate() {
            if n.vehicle.is_some() {
                self.remove_vehicle(m.base + i as u32)?;
            }
            if n.mesh.is_some() {
                self.execute(
                    CommandSource::Rust,
                    Command::Remove(game::Id(m.base + i as u32)),
                    view,
                )?;
            }
            if n.light.is_some() {
                self.execute(
                    CommandSource::Rust,
                    Command::RemoveLight(game::LightId(m.lights + i as u32)),
                    view,
                )?;
            }
        }
        if let Some((owner, restore)) = self.documents.camera
            && owner == key
        {
            *view = Some(restore);
            self.documents.camera = None;
            for (&k, live) in self.documents.loaded.iter().rev() {
                if let Some((i, c)) = live
                    .mount
                    .doc
                    .nodes
                    .iter()
                    .enumerate()
                    .find_map(|(i, n)| n.camera.as_ref().map(|c| (i, c)))
                {
                    let p = live.poses[i];
                    *view = Some(View::world(
                        p.position,
                        p.position - p.rotation * DVec3::Z * c.distance,
                        c.fov,
                        c.settings(),
                    ));
                    self.documents.camera = Some((k, restore));
                    break;
                }
            }
        }
        if let Some((owner, direction, power)) = self.documents.sun
            && owner == key
        {
            self.sun = direction;
            self.power = power;
            self.documents.sun = None;
            for (&k, live) in self.documents.loaded.iter().rev() {
                if let Some((i, s)) = live
                    .mount
                    .doc
                    .nodes
                    .iter()
                    .enumerate()
                    .find_map(|(i, n)| n.sun.as_ref().map(|s| (i, s)))
                {
                    self.sun = (live.poses[i].rotation * DVec3::Z).as_vec3();
                    self.power = s.intensity;
                    self.documents.sun = Some((k, direction, power));
                    break;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
