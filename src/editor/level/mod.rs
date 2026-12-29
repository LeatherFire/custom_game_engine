//! UI07 · Proje belgesi. UI03'ün kişisel kayıtlarının dışındadır.
mod collision;
mod controller;
pub(super) mod files;
mod scatter;
mod thumbnails;
mod vehicle;
mod view;
mod write;
use super::{Action, content::PlaceKind};
use files::Source;
use luma_engine::{
    Engine,
    document::{Body, Document, Light, Local, Mesh, Node},
    editor_scene::{Pose, SpawnKind, Viewpoint},
    game::LightKind,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
    rc::Rc,
};

// Apply placement defaults only to new geometry. Loading or duplicating a
// decorative primitive must preserve its explicit lack of a collider.
fn set_new_geometry(node: &mut Node, mesh: Mesh) {
    node.body = matches!(mesh, Mesh::Box | Mesh::Sphere).then(Body::default);
    node.mesh = Some(mesh);
}

#[derive(Clone, Default, PartialEq)]
struct Ids {
    existing: HashSet<String>,
    next: HashMap<String, usize>,
}

#[derive(Clone, PartialEq)]
pub(super) struct Version {
    pub doc: Document,
    pub selected: Option<String>,
    // Undo and redo share the allocator. Deleting a node must not silently
    // redirect an existing code reference to the next node of the same kind.
    serials: Rc<RefCell<Ids>>,
}
impl Version {
    fn branch(&self, id: &str) -> HashSet<String> {
        let mut members = HashSet::from([id.to_string()]);
        loop {
            let count = members.len();
            for n in &self.doc.nodes {
                if n.parent.as_ref().is_some_and(|p| members.contains(p)) {
                    members.insert(n.id.clone());
                }
            }
            if count == members.len() {
                return members;
            }
        }
    }
    fn next_id(&self, prefix: &str) -> String {
        let stem = prefix.split('-').next().unwrap_or("node");
        let stem = &stem[..stem.len().min(60)];
        let mut serials = self.serials.borrow_mut();
        let Ids { existing, next } = &mut *serials;
        let value = next.entry(stem.to_owned()).or_default();
        loop {
            *value += 1;
            let id = format!("{stem}-{value}");
            if !existing.contains(&id) {
                return id;
            }
        }
    }
    fn add(&mut self, stem: &str, mut node: Node) {
        node.id = self.next_id(stem);
        self.selected = Some(node.id.clone());
        self.doc.nodes.push(node)
    }
    fn duplicate(&mut self, id: &str) -> Result<(), String> {
        let members = self.branch(id);
        let mut copies = self
            .doc
            .nodes
            .iter()
            .filter(|n| members.contains(&n.id))
            .cloned()
            .collect::<Vec<_>>();
        if copies.iter().any(|n| n.sun.is_some() || n.camera.is_some()) {
            return Err("Tekil kamera veya güneş içeren dal çoğaltılamaz".into());
        }
        let start = self.doc.nodes.len();
        let mut remap = HashMap::new();
        for n in &mut copies {
            // Duplicated nodes are independent. A copy cannot own the
            // original group's source IDs or replace its children.
            n.scatter = None;
            let next = self.next_id(&n.id);
            remap.insert(n.id.clone(), next.clone());
            if n.id == id {
                n.transform.position[0] += 0.75;
                self.selected = Some(next.clone());
            }
            n.id = next;
            self.doc.nodes.push(n.clone());
        }
        for n in &mut self.doc.nodes[start..] {
            if let Some(parent) = n.parent.as_ref().and_then(|p| remap.get(p)) {
                n.parent = Some(parent.clone());
            }
        }
        Ok(())
    }
    fn move_world(&mut self, id: &str, pose: Pose) -> Result<(), String> {
        let i = self.doc.index(id)?;
        let current = self.doc.resolve()?;
        let node = &self.doc.nodes[i];
        let sphere = node.body.is_some() && node.mesh == Some(Mesh::Sphere);
        // The collider must be spherical in world space. A scaled parent
        // can require three different local scale components.
        let scale = if sphere {
            super::edit::sphere_scale(pose.scale)?
        } else {
            pose.scale
        };
        let mut local = Local {
            position: pose.position,
            rotation: pose.rotation.map(|a| f64::from(a).to_radians()),
            scale: scale.map(f64::from),
        };
        if let Some(parent) = &node.parent {
            let inv = current[self.doc.index(parent)?].matrix().inverse();
            // Rounding an unchanged rotation to editor degrees can introduce
            // apparent shear when undoing a non-uniform parent scale.
            let world = current[i].local();
            if pose.rotation == editor_pose(world).rotation {
                local.rotation = world.rotation;
            }
            local = luma_engine::document::Pose::decompose(inv * local.matrix()?)?.local();
        }
        let prev = &node.transform;
        let resizing_sphere = sphere && scale != current[i].scale.as_vec3().to_array();
        for axis in 0..3 {
            if !resizing_sphere && (prev.scale[axis] - local.scale[axis]).abs() < 1e-6 {
                local.scale[axis] = prev.scale[axis]
            }
            if (prev.rotation[axis] - local.rotation[axis]).abs() < 1e-6 {
                local.rotation[axis] = prev.rotation[axis]
            }
        }
        self.doc.nodes[i].transform = local;
        Ok(())
    }
}

pub(super) struct Level {
    pub source: Source,
    pub current: Version,
    undo: VecDeque<Version>,
    redo: Vec<Version>,
    gesture: Option<Version>,
    next: Option<Version>,
    pub reviewing: bool,
    pub message: Option<String>,
    pub focus: bool,
    pub query: String,
    thumbnails: thumbnails::Cache,
    folded: HashSet<String>,
    reveal_node: bool,
    tree_filter: Option<bool>,
    show_details: bool,
    pub(in crate::editor) colliders: bool,
    pub filter: String,
    pub find_model: bool,
    pub simulation: bool,
    pub(in crate::editor) studio_requested: bool,
    ride: vehicle::Preview,
    distribution: Option<scatter::Tool>,
    pub switch: Option<String>,
    pub view: Option<Viewpoint>,
    pub rename: bool,
    pub revision: String,
}

impl Level {
    pub fn open(root: &Path, key: &str) -> Result<Self, String> {
        let source = Source::open(root, key)?;
        let selected = source
            .baseline
            .nodes
            .iter()
            .find(|n| n.vehicle.is_some())
            .map(|n| n.id.clone());
        // Readable, deterministic suffixes without a full scan per new node.
        let serials = Ids {
            existing: source.baseline.nodes.iter().map(|n| n.id.clone()).collect(),
            ..Default::default()
        };
        let current = Version {
            doc: source.baseline.clone(),
            selected,
            serials: Rc::new(RefCell::new(serials)),
        };
        Ok(Self {
            source,
            current,
            undo: VecDeque::new(),
            redo: Vec::new(),
            gesture: None,
            next: None,
            reviewing: false,
            message: None,
            focus: false,
            query: String::new(),
            folded: HashSet::new(),
            thumbnails: Default::default(),
            reveal_node: false,
            tree_filter: None,
            show_details: false,
            colliders: false,
            filter: String::new(),
            find_model: false,
            simulation: false,
            studio_requested: false,
            ride: vehicle::Preview::default(),
            distribution: None,
            switch: None,
            view: None,
            rename: false,
            revision: String::new(),
        })
    }
    pub fn dirty(&self) -> bool {
        self.current.doc != self.source.baseline || self.next.is_some()
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn selection(&self) -> Option<usize> {
        self.current
            .selected
            .as_ref()
            .and_then(|id| self.current.doc.index(id).ok())
    }
    fn diff(&self) -> Vec<String> {
        let saved = &self.source.baseline;
        let mut rows = Vec::new();
        if self.current.doc.fog != saved.fog {
            let value = |fog| match fog {
                Some(true) => "true",
                Some(false) => "false",
                None => "—",
            };
            rows.push(format!(
                "~  /fog    {} → {}",
                value(saved.fog),
                value(self.current.doc.fog)
            ));
        }
        let mut previous = saved
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n))
            .collect::<HashMap<_, _>>();
        for n in &self.current.doc.nodes {
            match previous.remove(n.id.as_str()) {
                None => rows.push(format!("+  {}", n.id)),
                Some(old) if old != n => {
                    let before = serde_json::to_value(old).unwrap();
                    let after = serde_json::to_value(n).unwrap();
                    let fields = [
                        "name",
                        "parent",
                        "transform",
                        "mesh",
                        "material",
                        "body",
                        "light",
                        "camera",
                        "sun",
                        "animation",
                        "sound",
                        "vehicle",
                        "scatter",
                    ];
                    let changed = fields
                        .into_iter()
                        .filter(|k| before[*k] != after[*k])
                        .collect::<Vec<_>>();
                    rows.push(format!("~  {}    {}", n.id, changed.join(", ")));
                }
                _ => (),
            }
        }
        for n in &saved.nodes {
            if previous.contains_key(n.id.as_str()) {
                rows.push(format!("−  {}", n.id))
            }
        }
        rows
    }
    pub(super) fn apply(
        &mut self,
        engine: &mut Engine,
        v: Version,
        reload: bool,
        keep_view: bool,
    ) -> Result<(), String> {
        self.source.check(&v.doc, false)?;
        engine.editor_document(
            &self.source.root,
            &self.source.key,
            &v.doc,
            reload,
            keep_view,
        )?;
        self.revision = luma_engine::editor_scene::revision(&serde_json::to_vec(&v.doc).unwrap());
        self.reveal_node |= v.selected != self.current.selected && v.selected.is_some();
        self.current = v;
        self.message = None;
        Ok(())
    }
    fn finish(&mut self) {
        if let Some(start) = self.gesture.take()
            && start.doc != self.current.doc
        {
            self.redo.clear();
            if self.undo.len() >= 64 {
                self.undo.pop_front();
            }
            self.undo.push_back(start);
        }
    }
    fn change(&mut self, engine: &mut Engine, next: Version, finished: bool) -> Result<(), String> {
        if self.current.doc != next.doc {
            let previous = self.current.clone();
            self.apply(engine, next, false, true)?;
            self.gesture.get_or_insert(previous);
        }
        if finished {
            self.finish();
        }
        Ok(())
    }
    fn step(&mut self, engine: &mut Engine, redo: bool) -> Result<(), String> {
        self.finish();
        let Some(next) = (if redo {
            self.redo.last()
        } else {
            self.undo.back()
        })
        .cloned() else {
            return Ok(());
        };
        let old = self.current.clone();
        self.apply(engine, next, false, true)?;
        if redo {
            self.redo.pop();
            self.undo.push_back(old);
        } else {
            self.undo.pop_back();
            self.redo.push(old);
        }
        Ok(())
    }
    // Use the same world ray and dragged preview as the built-in editor.
    // Only the final drop is a document transaction. Check the model before
    // allocating an ID so a failed drop does not disturb undo history.
    fn place(
        &mut self,
        engine: &mut Engine,
        item: PlaceKind,
        at: Option<[f32; 2]>,
    ) -> Result<(), String> {
        let [x, y] = at.unwrap_or([0.5, 0.5]);
        let mut node = Node::default();
        node.transform.position = engine
            .editor_place_point(x, y)
            .ok_or("Yerleştirme alanı yok / No drop position")?;
        let stem = match item {
            PlaceKind::Light(kind) => {
                node.light = Some(Light {
                    kind,
                    ..Default::default()
                });
                node.transform.rotation[0] = -std::f64::consts::FRAC_PI_2;
                node.transform.position[1] += 1.5;
                "light"
            }
            PlaceKind::Object(shape) => {
                let (stem, mesh) = match shape {
                    SpawnKind::Box => ("box", Mesh::Box),
                    SpawnKind::Sphere => ("sphere", Mesh::Sphere),
                    SpawnKind::Model { path } => {
                        if !self.source.models.contains(&path) {
                            return Err(format!(
                                "Proje modeli bulunamadı / Missing project model   ·   {path}"
                            ));
                        }
                        node.name = path
                            .rsplit('/')
                            .next()
                            .unwrap_or(&path)
                            .chars()
                            .take(80)
                            .collect();
                        ("model", Mesh::Model(path))
                    }
                };
                node.transform.position[1] -= engine.editor_scatter_bottom(&mesh)?;
                set_new_geometry(&mut node, mesh);
                stem
            }
        };
        self.finish();
        let mut v = self.current.clone();
        v.add(stem, node);
        self.change(engine, v, true)
    }
    fn act(&mut self, engine: &mut Engine, a: Action) -> Result<(), String> {
        self.finish();
        let mut v = self.current.clone();
        match a {
            Action::Save => {
                self.reviewing = self.dirty();
                return Ok(());
            }
            Action::Undo | Action::Redo => return self.step(engine, a == Action::Redo),
            Action::Delete | Action::Duplicate | Action::Revert | Action::Ground => {
                let Some(id) = v.selected.clone() else {
                    return Ok(());
                };
                let idx = v.doc.index(&id)?;
                match a {
                    Action::Delete => {
                        let branch = v.branch(&id);
                        v.selected = v.doc.nodes[idx].parent.clone();
                        v.doc.nodes.retain(|n| !branch.contains(&n.id));
                    }
                    Action::Duplicate => v.duplicate(&id)?,
                    Action::Revert => {
                        v.doc.nodes[idx].transform = self
                            .source
                            .baseline
                            .nodes
                            .iter()
                            .find(|n| n.id == id)
                            .map(|n| n.transform)
                            .unwrap_or_default()
                    }
                    _ => {
                        let p = v.doc.resolve()?[idx].local();
                        let mut pose = editor_pose(p);
                        if let Some(spec) = &v.doc.nodes[idx].vehicle {
                            let q = p.rotation;
                            let rotation =
                                glam::DQuat::from_euler(glam::EulerRot::YXZ, q[1], q[0], q[2]);
                            pose.position[1] = spec
                                .wheels
                                .iter()
                                .map(|w| {
                                    w.radius - (rotation * glam::DVec3::from_array(w.center)).y
                                })
                                .fold(f64::NEG_INFINITY, f64::max);
                            v.move_world(&id, pose)?;
                            return self.change(engine, v, true);
                        }
                        let key = engine
                            .editor_object_key(idx as u32 + 1)
                            .ok_or("Zemine indirmek için bir şekil seçin")?;
                        let bounds = engine.editor_bounds(key).ok_or("Sınır kutusu bulunamadı")?;
                        let bottom = bounds.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
                        pose.position[1] -= f64::from(bottom) + engine.editor_camera().1[1];
                        v.move_world(&id, pose)?;
                    }
                }
            }
            Action::AddBox | Action::AddSphere | Action::AddPointLight | Action::AddSpotLight => {
                let item = match a {
                    Action::AddBox => PlaceKind::Object(SpawnKind::Box),
                    Action::AddSphere => PlaceKind::Object(SpawnKind::Sphere),
                    Action::AddPointLight => PlaceKind::Light(LightKind::Point),
                    _ => PlaceKind::Light(LightKind::Spot),
                };
                return self.place(engine, item, None);
            }
            _ => return Ok(()),
        }
        self.change(engine, v, true)
    }
    fn save(&mut self) -> Result<(), String> {
        self.finish();
        self.source.save(&self.current.doc)?;
        self.reviewing = false;
        self.message = None;
        Ok(())
    }
}

fn editor_pose(p: Local) -> Pose {
    Pose {
        position: p.position,
        scale: p.scale.map(|x| x as f32),
        rotation: p.rotation.map(|r| r.to_degrees() as f32),
    }
}

#[cfg(test)]
mod tests;
