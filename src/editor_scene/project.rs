//! Harici oyun dosyaları oturumla sınırlı. Editörün çalışma dizinini değiştirme.
use super::*;
use crate::{document::Document, game::Commands};
use std::path::{Path, PathBuf};

pub fn project_file(root: &Path, name: &str) -> Result<PathBuf, String> {
    let mut p = root.to_owned();
    if !root.symlink_metadata().is_ok_and(|m| m.is_dir())
        || name.contains(['\\', ':', '?', '#', '%'])
        || name.chars().any(char::is_control)
    {
        return Err(format!("Geçersiz proje yolu · {name}"));
    }
    let mut iter = name.split('/').peekable();
    while let Some(part) = iter.next() {
        if part.is_empty() || part.starts_with('.') || part.trim() != part || part.ends_with('.') {
            return Err(format!("Geçersiz proje yolu · {name}"));
        }
        p.push(part);
        let info = p.symlink_metadata().map_err(|e| format!("{name} · {e}"))?;
        if !(if iter.peek().is_some() {
            info.is_dir()
        } else {
            info.is_file()
        }) {
            return Err(format!("Dosya bağlantısı veya türü geçersiz · {name}"));
        }
    }
    Ok(p)
}

/// Pivot positions on the actual interpolated editor meshes.
pub struct WheelMeasure {
    pub wheel: usize,
    pub link: usize,
    pub center: [f64; 3],
    pub limits: [[f64; 3]; 2],
    pub compression: f64,
    pub pivots: Option<[[f64; 3]; 2]>,
}

impl Engine {
    pub fn editor_wheel_measure(
        &self,
        id: crate::vehicle::VehicleId,
        wheel: usize,
        link: usize,
    ) -> Option<WheelMeasure> {
        self.game
            .physics
            .as_ref()?
            .wheel_measure(&self.game.world, id.get(), wheel, link)
    }
    /// Tüm kaynakları önce yeni bir dünyada çöz. Bozuk bir aday son kareyi silmesin.
    pub fn editor_document(
        &mut self,
        root: &Path,
        name: &str,
        document: &Document,
        reload: bool,
        keep_view: bool,
    ) -> Result<(), String> {
        let previous = self.editor_viewpoint();
        let mut scene = Scene::default();
        let mut commands = Commands::default();
        commands.mount(name, document.clone().into())?;
        scene.apply_commands(&mut commands)?;
        scene.audio_generation = self.game.audio_generation.wrapping_add(1);
        let mut fresh = Assets::default();
        let replace = reload || self.assets.project_root.as_deref() != Some(root);
        let assets = if replace {
            fresh.project_root = Some(root.to_owned());
            fresh.full_valley = true;
            &mut fresh
        } else {
            &mut self.assets
        };
        assets.retry_failed();
        let mut seen = std::collections::HashSet::new();
        for (_, o) in scene.world.query::<&Object>().iter() {
            if seen.insert(o.shape.clone()) {
                assets.prepare(
                    &o.shape,
                    &self.device,
                    &self.queue,
                    self.renderer.pipes(),
                    true,
                )?;
            }
        }
        if replace {
            self.assets = fresh;
        }
        self.audio.project_root = Some(root.to_owned());
        self.game = scene;
        self.show_sample = false;
        if keep_view && previous.valid() {
            self.editor_set_viewpoint(previous, true)?;
        }
        self.reset_frame_history();
        Ok(())
    }
    pub fn editor_leave_document(&mut self) {
        if self.assets.project_root.is_some() {
            self.assets = Assets::default();
            self.audio.project_root = None;
            self.game = Scene::default();
            self.reset_frame_history();
        }
    }
    pub fn editor_aspect(&self) -> f32 {
        self.size.0 as f32 / self.size.1.max(1) as f32
    }
    /// Seat the tyres on the inspection floor before drawing the first
    /// turntable frame. The caller has mounted an isolated, stationary rig.
    /// No game time, GPU work, animation or audio events are advanced.
    pub fn editor_settle_vehicle(&mut self, id: crate::vehicle::VehicleId) -> Result<(), String> {
        let mut commands = Commands::default();
        commands.drive_vehicle(
            id,
            crate::vehicle::Drive {
                handbrake: 1.,
                gear: Some(1),
                ..Default::default()
            },
        );
        self.game.apply_commands(&mut commands)?;
        let mut quiet = 0;
        for _ in 0..480 {
            self.game.dirty = false;
            self.game.advance_physics(1. / 120.);
            if self.game.dirty {
                quiet = 0;
            } else {
                quiet += 1;
                if quiet >= 30 {
                    break;
                }
            }
        }
        self.game.dirty = true;
        Ok(())
    }
    pub fn editor_vehicle(&self, id: u32) -> Option<crate::vehicle::VehicleId> {
        self.game.vehicle(id).map(|_| crate::vehicle::VehicleId(id))
    }
    /// Seçilen teker ve kaliperler düzenleyicide ait oldukları araçla taşınır.
    pub fn editor_document_node(&self, id: u32) -> Option<usize> {
        let m = self.game.documents.iter().next()?;
        let index = id.checked_sub(m.base)? as usize;
        if index < m.doc.nodes.len() {
            return Some(index);
        }
        let mut start = m.doc.nodes.len();
        for (i, n) in m.doc.nodes.iter().enumerate() {
            if let Some(s) = &n.vehicle {
                start += s.parts() as usize;
                if index < start {
                    return Some(i);
                }
            }
        }
        None
    }
    pub fn editor_object_id(&self, key: u64) -> Option<u32> {
        self.editor_source()
            .world
            .get::<&Object>(Entity::from_bits(key)?)
            .ok()
            .map(|o| o.id)
    }
    /// One pass for a multi-selection, including large procedural groups.
    pub fn editor_document_keys(&self) -> std::collections::HashMap<u32, u64> {
        self.editor_source()
            .world
            .query::<&Object>()
            .iter()
            .map(|(e, o)| (o.id, e.to_bits().get()))
            .collect()
    }
    pub fn editor_object_key(&self, id: u32) -> Option<u64> {
        self.editor_source()
            .world
            .query::<&Object>()
            .iter()
            .find_map(|(e, o)| (o.id == id).then_some(e.to_bits().get()))
    }
}
