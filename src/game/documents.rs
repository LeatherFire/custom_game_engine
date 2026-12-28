//! Kalıcı belge kimliğinden bu kurulumun çalışma zamanı kimliğine geçiş.
use super::{Command, Commands, Id, LightId};
use crate::document::{Document, Local, Node, valid_id};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Mount {
    pub name: String,
    pub base: u32,
    pub lights: u32,
    pub doc: Arc<Document>,
}
impl Mount {
    pub(crate) fn new(
        name: &str,
        base: u32,
        lights: u32,
        doc: Arc<Document>,
    ) -> Result<Self, String> {
        let count = doc.slots();
        if !valid_id(name)
            || [base, lights]
                .into_iter()
                .any(|n| n == 0 || n > 0x1000000 - count)
        {
            return Err("Sahne adı veya kimlik aralığı geçersiz".into());
        }
        Ok(Self {
            name: name.to_owned(),
            base,
            lights,
            doc,
        })
    }
}

/// Kurulumda bağlanır. Kaynak belge salt okunur. Aynı kaynağın başka
/// bir yüklemesinin nesnelerini etkilemez.
pub struct LoadedScene(pub(crate) Mount);
impl LoadedScene {
    pub fn name(&self) -> &str {
        &self.0.name
    }
    pub fn node(&self, key: &str) -> Result<&Node, String> {
        Ok(&self.0.doc.nodes[self.0.doc.index(key)?])
    }
    pub fn object(&self, key: &str) -> Result<Id, String> {
        let i = self.0.doc.index(key)?;
        if self.0.doc.nodes[i].mesh.is_none() {
            return Err(format!("Şekil yok · {key}"));
        }
        Ok(Id(self.0.base + i as u32))
    }
    pub fn vehicle(&self, key: &str) -> Result<super::VehicleId, String> {
        let i = self.0.doc.index(key)?;
        if self.0.doc.nodes[i].vehicle.is_none() {
            return Err(format!("Araç yok · {key}"));
        }
        Ok(super::VehicleId(self.0.base + i as u32))
    }
    pub fn light(&self, key: &str) -> Result<LightId, String> {
        let i = self.0.doc.index(key)?;
        if self.0.doc.nodes[i].light.is_none() {
            return Err(format!("Işık yok · {key}"));
        }
        Ok(LightId(self.0.lights + i as u32))
    }
    /// Tüm alt dalın pozunu aynı karede güncelle.
    pub fn set(&self, commands: &mut Commands, key: &str, local: Local) -> Result<(), String> {
        let i = self.0.doc.index(key)?;
        local.matrix()?;
        commands.pending.push(Command::Local(self.0.base, i, local));
        Ok(())
    }
    /// Sahneye ait gövdeler, sesler, ışıklar ve nesneler birlikte biter.
    pub fn unload(self, commands: &mut Commands) {
        commands.pending.push(Command::Unload(self.0.base))
    }
}

impl Commands {
    /// Özel oynatıcılar için. J01 oyuncuları Game.json içindeki belgeleri hazırlar.
    pub fn register_scene(&mut self, name: &str, text: &str) -> Result<(), String> {
        if !valid_id(name) || self.documents.contains_key(name) {
            return Err(format!("Geçersiz veya yinelenen sahne · {name}"));
        }
        let doc = Document::parse(text).map_err(|e| format!("{name}.luma.scene.json · {e}"))?;
        self.documents.insert(name.to_owned(), Arc::new(doc));
        Ok(())
    }
    pub fn load(&mut self, name: &str) -> Result<LoadedScene, String> {
        if self.setup_complete {
            return Err("Sahneyi Game::start sırasında yükleyin".into());
        }
        let doc = self
            .documents
            .get(name)
            .ok_or_else(|| format!("Sahne Game.json içinde bulunamadı · {name}"))?
            .clone();
        self.mount(name, doc)
    }
    pub(crate) fn mount(&mut self, name: &str, doc: Arc<Document>) -> Result<LoadedScene, String> {
        let mount = Mount::new(
            name,
            self.last_id.saturating_add(1),
            self.last_light_id.saturating_add(1),
            doc,
        )?;
        self.last_id += mount.doc.slots();
        self.last_light_id += mount.doc.slots();
        self.pending.push(Command::Load(mount.clone()));
        Ok(LoadedScene(mount))
    }
}
