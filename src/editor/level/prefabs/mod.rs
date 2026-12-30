//! UI16 · D1'de her zaman çalışan nesneler kalır. Dosya erişimi yalnız açık
//! editör komutlarındadır. Aday sürüm, onaydan önce kimlik bile tüketmez.
use super::*;
use luma_engine::document::PrefabLink;
use std::collections::BTreeMap;

mod merge;
mod review;
mod store;
mod ui;

#[derive(Default)]
pub(super) struct Panel {
    pub(super) controls: ui::Controls,
    pub(super) keys: Vec<String>,
    pub(super) error: Option<String>,
    pub(super) request: Option<Request>,
    review: Option<Review>,
}

pub(super) enum Request {
    Refresh,
    Create(String),
    Publish(String),
    Update(String),
    Detach(String),
    Scope(bool),
    Apply,
}

struct Review {
    root: String,
    key: String,
    all: bool,
    previous: Vec<u8>,
    publish: Option<Document>,
    next: Version,
    revision: String,
    changes: Vec<merge::Row>,
}

fn root(nodes: &[Node]) -> Result<&Node, String> {
    nodes
        .iter()
        .find(|n| n.parent.is_none())
        .ok_or_else(|| "Şablon kökü yok / Missing prefab root".into())
}

fn bind(
    v: &mut Version,
    id: &str,
    key: &str,
    source: &Document,
    members: BTreeMap<String, String>,
) -> Result<(), String> {
    let at = v.doc.index(id)?;
    let link = PrefabLink {
        schema: 1,
        source: key.into(),
        base: source.nodes.clone(),
        members,
    };
    link.validate(id)?;
    v.doc.nodes[at].prefab = Some(Box::new(link));
    Ok(())
}

fn fork(current: &Version) -> Version {
    Version {
        serials: Rc::new(RefCell::new(current.serials.borrow().clone())),
        ..current.clone()
    }
}

// Çıkarılan kökün yerleşimi şablondaki iç parçaları kaydırmamalı.
// Yayımlamada ilk kaynağın yerel kimliklerini ve kök pozunu koru.
fn extract(
    v: &mut Version,
    id: &str,
    key: &str,
    prev: Option<&PrefabLink>,
) -> Result<Document, String> {
    let branch = v.branch(id);
    let mut local = HashMap::new();
    let mut used = HashSet::new();
    if let Some(link) = prev {
        for (source, scene) in &link.members {
            local.insert(scene.clone(), source.clone());
            used.insert(source.clone());
        }
    }
    for n in &v.doc.nodes {
        if let Some(p) = &n.prefab {
            if n.id == id && prev.is_some() {
                if p.members
                    .values()
                    .any(|m| !branch.contains(m) && v.doc.index(m).is_ok())
                {
                    return Err(
                        "Dal dışına taşınan üye var / A member was moved outside the branch".into(),
                    );
                }
            } else if branch.contains(&n.id) || p.members.values().any(|x| branch.contains(x)) {
                return Err(
                    "Önce mevcut şablon bağlantısını kopar / Detach the existing prefab first"
                        .into(),
                );
            }
        }
        if branch.contains(&n.id) && !local.contains_key(&n.id) {
            let mut name = n.id.clone();
            let mut suffix = 0;
            while !used.insert(name.clone()) {
                suffix += 1;
                name = format!("part-{suffix}");
            }
            local.insert(n.id.clone(), name);
        }
    }
    let first = if let Some(p) = prev {
        root(&p.base)?.transform
    } else {
        let mut pose = v.doc.resolve()?[v.doc.index(id)?].local();
        pose.position = [0.; 3];
        pose
    };
    let mut members = BTreeMap::new();
    let mut nodes = Vec::new();
    for item in v.doc.nodes.iter().filter(|n| branch.contains(&n.id)) {
        let mut part = item.clone();
        part.id = local[&item.id].clone();
        if item.id == id {
            part.prefab = None;
            part.transform = first;
            part.parent = None;
        } else {
            part.parent = item.parent.as_ref().map(|p| local[p].clone());
        }
        members.insert(part.id.clone(), item.id.clone());
        nodes.push(part);
    }
    let source = Document {
        schema: 1,
        fog: None,
        nodes,
    };
    bind(v, id, key, &source, members)?;
    Ok(source)
}

fn instantiate(
    v: &mut Version,
    key: &str,
    doc: &Document,
    position: [f64; 3],
) -> Result<(), String> {
    let ids: BTreeMap<_, _> = doc
        .nodes
        .iter()
        .map(|n| (n.id.clone(), v.next_id(&n.id)))
        .collect();
    let id = ids[&root(&doc.nodes)?.id].clone();
    for n in &doc.nodes {
        let mut item = n.clone();
        item.id = ids[&n.id].clone();
        item.parent = n.parent.as_ref().map(|p| ids[p].clone());
        if item.parent.is_none() {
            item.transform.position = position;
        }
        v.doc.nodes.push(item);
    }
    bind(v, &id, key, doc, ids)?;
    v.select_only(Some(id));
    Ok(())
}

impl Level {
    pub(in crate::editor) fn prefab_reviewing(&self) -> bool {
        self.prefabs.review.is_some()
    }
    pub(super) fn prefab_pending(&self) -> bool {
        self.prefabs.request.is_some()
    }
    pub(super) fn prefab_root(&self) -> Option<&Node> {
        let mut id = self.current.selected.as_deref()?;
        loop {
            let n = &self.current.doc.nodes[self.current.doc.index(id).ok()?];
            if n.prefab.is_some() {
                return Some(n);
            }
            id = n.parent.as_deref()?;
        }
    }

    fn writable_branch(&self, id: &str) -> Result<(), String> {
        let branch = self.current.branch(id);
        if self
            .current
            .doc
            .nodes
            .iter()
            .enumerate()
            .any(|(i, n)| branch.contains(&n.id) && !self.selectable(i))
        {
            return Err(format!(
                "{id} · Gizli, kilitli veya yalıtım dışında üye var / Hidden, locked or isolated member"
            ));
        }
        Ok(())
    }

    fn check_candidate(&self, v: &Version) -> Result<(), String> {
        self.source.check(&v.doc, true)?;
        self.source.encoded(&v.doc)?;
        Ok(())
    }
    fn commit_prefab(&mut self, engine: &mut Engine, mut v: Version) -> Result<(), String> {
        let ids = v.serials.borrow().clone();
        v.serials = self.current.serials.clone();
        self.change(engine, v, true)?;
        *self.current.serials.borrow_mut() = ids;
        self.show_details = true;
        Ok(())
    }
    pub(super) fn place_prefab(
        &mut self,
        engine: &mut Engine,
        key: &str,
        mut position: [f64; 3],
    ) -> Result<(), String> {
        self.finish();
        let (doc, _) = store::read(&self.source, key)?;
        let mut bottom = f64::INFINITY;
        let world = doc.resolve()?;
        for (n, p) in doc.nodes.iter().zip(&world) {
            let vertical = (p.rotation.inverse() * glam::DVec3::Y) * p.scale;
            if let Some(mesh) = &n.mesh {
                let dy = if *mesh == Mesh::Ground {
                    0.
                } else {
                    engine.editor_mesh_bottom(mesh, vertical)?
                };
                bottom = bottom.min(p.position.y + dy);
            }
            if let Some(spec) = &n.vehicle {
                for w in &spec.wheels {
                    bottom = bottom.min(p.position.y + vertical.dot(w.center.into()) - w.radius);
                }
            }
        }
        if bottom.is_finite() {
            position[1] += world[doc.index(&root(&doc.nodes)?.id)?].position.y - bottom;
        }
        let mut next = fork(&self.current);
        instantiate(&mut next, key, &doc, position)?;
        self.check_candidate(&next)?;
        self.commit_prefab(engine, next)
    }

    fn prepare(&self, id: String, publishing: bool, all: bool) -> Result<Review, String> {
        let n = &self.current.doc.nodes[self.current.doc.index(&id)?];
        let link = n.prefab.as_deref().ok_or("Şablon bağı yok / Not linked")?;
        let key = link.source.clone();
        let (doc, previous) = store::read(&self.source, &key)?;
        let mut next = fork(&self.current);
        let mut changes = vec![];
        let publish = if publishing {
            self.writable_branch(&id)?;
            if link.base != doc.nodes {
                return Err("Kaynak değişti. Önce örneği güncelle. / Source changed. Update the instance first.".into());
            }
            let out = extract(&mut next, &id, &key, Some(link))?;
            store::validate(&self.source, &out)?;
            merge::describe(&doc, &out, &mut changes);
            Some(out)
        } else {
            let count = self
                .current
                .doc
                .nodes
                .iter()
                .filter(|n| {
                    (all || n.id == id) && n.prefab.as_ref().is_some_and(|p| p.source == key)
                })
                .count();
            if serde_json::to_vec(&doc.nodes)
                .unwrap()
                .len()
                .saturating_mul(count)
                > luma_engine::document::MAX_BYTES
            {
                return Err(
                    "Şablonlar sahne boyutu sınırını aşıyor / Prefabs exceed scene size limit"
                        .into(),
                );
            }
            for item in &self.current.doc.nodes {
                if (item.id == id || all)
                    && let Some(p) = item.prefab.as_deref().filter(|p| p.source == key)
                {
                    self.writable_branch(&item.id)?;
                    merge::update(&mut next, &item.id, p, &doc, &mut changes)?;
                    if next.doc.nodes.len() > luma_engine::document::MAX_NODES {
                        return Err(
                            "Sahne nesne sınırını aşıyor / Scene node limit exceeded".into()
                        );
                    }
                }
            }
            None
        };
        next.select_only(Some(id.clone()));
        self.check_candidate(&next)?;
        Ok(Review {
            root: id,
            key,
            all,
            previous,
            publish,
            next,
            revision: self.revision.clone(),
            changes,
        })
    }

    fn perform(&mut self, engine: &mut Engine, request: Request) -> Result<(), String> {
        match request {
            Request::Refresh => self.prefabs.keys = store::list(&self.source)?,
            Request::Create(key) => {
                let mut v = fork(&self.current);
                let roots = v.roots();
                let id = if roots.len() == 1 {
                    v.doc.nodes[roots[0]].id.clone()
                } else {
                    v = v.group_selected()?;
                    let group = v.selected.clone().ok_or("Seçim boş / Empty selection")?;
                    let i = v.doc.index(&group)?;
                    v.doc.nodes[i].name = key.clone();
                    group
                };
                for i in roots {
                    self.writable_branch(&self.current.doc.nodes[i].id)?;
                }
                let out = extract(&mut v, &id, &key, None)?;
                v.select_only(Some(id));
                self.check_candidate(&v)?;
                store::write(&self.source, &key, &out, None)?;
                self.prefabs.keys.push(key);
                self.prefabs.keys.sort_unstable();
                self.prefabs.controls.created();
                self.commit_prefab(engine, v).map_err(source_written)?;
            }
            Request::Detach(id) => {
                self.writable_branch(&id)?;
                let mut v = fork(&self.current);
                let at = v.doc.index(&id)?;
                v.doc.nodes[at].prefab = None;
                self.commit_prefab(engine, v)?;
            }
            Request::Publish(id) => self.prefabs.review = Some(self.prepare(id, true, false)?),
            Request::Update(id) => self.prefabs.review = Some(self.prepare(id, false, false)?),
            Request::Scope(all) => {
                let review = self
                    .prefabs
                    .review
                    .as_ref()
                    .ok_or("Önizleme kapalı / Preview closed")?;
                self.prefabs.review = Some(self.prepare(review.root.clone(), false, all)?);
            }
            Request::Apply => {
                let review = self
                    .prefabs
                    .review
                    .take()
                    .ok_or("Önizleme kapalı / Preview closed")?;
                if review.revision != self.revision {
                    return Err("Sahne değişti / Scene changed".into());
                }
                if let Some(doc) = &review.publish {
                    store::write(&self.source, &review.key, doc, Some(&review.previous))?;
                } else if store::read(&self.source, &review.key)?.1 != review.previous {
                    return Err(
                        "Kaynak değişti. Önizlemeyi yenile / Source changed. Review again.".into(),
                    );
                }
                let result = self.commit_prefab(engine, review.next);
                if review.publish.is_some() {
                    result.map_err(source_written)?;
                } else {
                    result?;
                }
            }
        }
        Ok(())
    }
    pub(super) fn process_prefab(&mut self, engine: &mut Engine) {
        let Some(req) = self.prefabs.request.take() else {
            return;
        };
        if self.simulation || self.distributing() || self.in_studio() || self.reviewing {
            return;
        }
        self.finish();
        self.prefabs.error = None;
        let catalog = matches!(req, Request::Create(_) | Request::Refresh);
        if let Err(e) = self.perform(engine, req) {
            if catalog {
                self.prefabs.error = Some(e);
            } else {
                self.prefabs.review = None;
                self.message = Some(e);
            }
        }
    }
}

fn source_written(e: String) -> String {
    format!("Kaynak kaydedildi, sahneye uygulanamadı / Source saved, scene update failed · {e}")
}

#[cfg(test)]
mod tests;
