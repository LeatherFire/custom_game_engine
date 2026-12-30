//! UI11 · Seçili dallar bir belge işlemi olarak değişir.
use super::*;
use glam::{DMat4, DVec3};
use luma_engine::document::{MAX_NODES, Pose as WorldPose};

impl multi::Group<'_> {
    // Belge sırası hiyerarşi sırası olmayabilir. Her dalı en üstteki
    // seçimden başlayarak bir kez dolaş, üyeleri belge sırasıyla işaretle.
    fn branch_indices(&self, doc: &Document) -> Vec<bool> {
        let mut children = vec![Vec::new(); doc.nodes.len()];
        for (i, node) in doc.nodes.iter().enumerate() {
            if let Some(parent) = node.parent.as_deref() {
                children[self.indices[parent]].push(i);
            }
        }
        let mut members = vec![false; doc.nodes.len()];
        let mut pending = self.roots.clone();
        while let Some(i) = pending.pop() {
            members[i] = true;
            pending.extend_from_slice(&children[i]);
        }
        members
    }
}

impl Version {
    pub(super) fn selected_branch_indices(&self) -> Result<Vec<bool>, String> {
        Ok(self.group()?.branch_indices(&self.doc))
    }

    #[cfg(test)]
    pub(super) fn duplicate(&mut self, id: &str) -> Result<(), String> {
        self.select_only(Some(id.to_owned()));
        self.duplicate_selected()
    }

    pub(super) fn duplicate_selected(&mut self) -> Result<(), String> {
        let group = self.group()?;
        let members = group.branch_indices(&self.doc);
        let mut copies = self
            .doc
            .nodes
            .iter()
            .zip(members)
            .filter(|(_, included)| *included)
            .map(|(node, _)| node.clone())
            .collect::<Vec<_>>();
        if copies.iter().any(|n| n.sun.is_some() || n.camera.is_some()) {
            return Err("Tekil kamera veya güneş içeren dal çoğaltılamaz / Cannot duplicate a camera or sun".into());
        }
        if self.doc.nodes.len() + copies.len() > MAX_NODES {
            return Err("Sahne nesne sınırını aşıyor / Scene node limit exceeded".into());
        }

        // Önce bütün kimlikleri ayır. Kopya, özgün dağıtımın üyelerini
        // yeniden üretme veya değiştirme yetkisini devralmaz.
        let mut remap = HashMap::new();
        for node in &mut copies {
            node.scatter = None;
            let id = self.next_id(&node.id);
            remap.insert(std::mem::replace(&mut node.id, id.clone()), id);
        }
        for node in &mut copies {
            // Kopyadaki şablon yalnız kendi üyelerini güncelleyebilir. Silinmiş
            // veya dal dışına taşınmış üyelerin de yeni bir kimliği olmalı.
            if let Some(link) = &mut node.prefab {
                for member in link.members.values_mut() {
                    *member = remap
                        .get(member)
                        .cloned()
                        .unwrap_or_else(|| self.next_id(member));
                }
            }
            let mut delta = DVec3::X * 0.75;
            if let Some(parent) = node.parent.as_deref() {
                if let Some(id) = remap.get(parent) {
                    node.parent = Some(id.clone());
                    continue;
                }
                // Kopyalanmayan üst döndürülmüş veya ölçeklenmiş olabilir.
                let inv = group.world[group.indices[parent]].matrix().inverse();
                delta = inv.transform_vector3(delta);
            }
            let p = &mut node.transform.position;
            *p = (DVec3::from_array(*p) + delta).to_array();
        }
        let selection = self
            .selected_ids()
            .into_iter()
            .map(|id| remap[id].clone())
            .collect();
        self.doc.nodes.extend(copies);
        self.set_selection(selection);
        Ok(())
    }

    pub(super) fn delete_selected(&mut self) -> Result<(), String> {
        let group = self.group()?;
        let members = group.branch_indices(&self.doc);
        // Birincil seçimin silinmeyen en yakın üstüne dön.
        let mut selected = self.selected.as_deref();
        while let Some(id) = selected {
            let i = group.indices[id];
            if !members[i] {
                break;
            }
            selected = self.doc.nodes[i].parent.as_deref();
        }
        let selected = selected.map(str::to_owned);
        let mut removed = members.into_iter();
        self.doc.nodes.retain(|_| !removed.next().unwrap());
        self.select_only(selected);
        Ok(())
    }

    // A group is an ordinary empty D1 node. Keep a shared parent when one
    // exists, otherwise the common pivot lives directly under the scene.
    pub(super) fn group_selected(&self) -> Result<Version, String> {
        let group = self.group()?;
        let parent = self.doc.nodes[group.roots[0]].parent.as_ref().filter(|p| {
            group
                .roots
                .iter()
                .all(|&i| self.doc.nodes[i].parent.as_ref() == Some(p))
        });
        let mut node = Node {
            parent: parent.cloned(),
            ..Default::default()
        };
        let center = DVec3::from_array(self.pivot()?.position);
        node.transform.position = parent
            .map_or(center, |p| {
                group.world[group.indices[p.as_str()]]
                    .matrix()
                    .inverse()
                    .transform_point3(center)
            })
            .to_array();
        let mut next = self.clone();
        node.id = next.next_id("group");
        let id = node.id.clone();
        next.doc.nodes.push(node);
        next.reparent_selected(Some(&id))?;
        next.select_only(Some(id));
        Ok(next)
    }

    pub(super) fn reparent_selected(&mut self, parent: Option<&str>) -> Result<(), String> {
        let group = self.group()?;
        let inverse = match parent {
            Some(id) => group.world[self.doc.index(id)?].matrix().inverse(),
            None => DMat4::IDENTITY,
        };
        let mut next = self.doc.clone();
        for i in group.roots {
            let node = &mut next.nodes[i];
            if node.parent.as_deref() == parent {
                continue;
            }
            node.transform = WorldPose::decompose(inverse * group.world[i].matrix())
                .map_err(|e| format!("{} · {e}", node.id))?
                .local();
            node.parent = parent.map(str::to_owned);
        }
        // Döngü, derinlik ve dinamik gövde kuralları tüm dallar için geçerli.
        next.resolve()?;
        self.doc = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Alt nesne ve seçilmemiş ara grup, üstlerinden önce kaydedilebiliyor.
    fn scene() -> Version {
        let mut v = Version {
            doc: Document::parse(r#"{"schema":1,"nodes":[
                {"id":"leaf","parent":"middle","mesh":"box","body":{}},
                {"id":"box","mesh":"box","transform":{"position":[6,0,0]}},
                {"id":"frame","parent":"outside","transform":{"position":[1,2,3]}},
                {"id":"middle","parent":"frame","transform":{"position":[2,0,0]}},
                {"id":"outside","transform":{"position":[100000,0,0],"rotation":[0,0.5,0],"scale":[2,1,0.5]}},
                {"id":"target","transform":{"rotation":[0,0,0.2],"scale":[3,3,3]}}
            ]}"#).unwrap(),
            selected: None,
            others: vec![],
            serials: Default::default(),
        };
        v.set_selection(vec!["frame".into(), "box".into(), "leaf".into()]);
        v
    }

    #[test]
    fn new_group_keeps_hierarchy_and_world_poses() {
        let mut start = scene();
        for selection in [vec!["frame", "box", "leaf"], vec!["leaf", "middle"]] {
            start.set_selection(selection.into_iter().map(String::from).collect());
            let v = start.group_selected().unwrap();
            let last = v.doc.nodes.last().unwrap();
            assert_eq!(v.selected_ids(), [last.id.as_str()]);
            assert_eq!(
                last.parent.as_deref(),
                if start.roots().len() == 1 {
                    Some("frame")
                } else {
                    None
                }
            );
            let after = v.doc.resolve().unwrap();
            for (i, before) in start.doc.resolve().unwrap().iter().enumerate() {
                assert!(before.matrix().abs_diff_eq(after[i].matrix(), 1e-8));
            }
            assert_eq!(v.doc.nodes[0].parent.as_deref(), Some("middle"));
        }
    }

    #[test]
    fn copies_once_in_world_space_and_preserves_primary_and_indirect_children() {
        let mut v = scene();
        v.doc.nodes[2].scatter = Some(Default::default());
        let before = v.doc.clone();
        assert_eq!(
            v.selected_branch_indices().unwrap(),
            [true, true, true, true, false, false]
        );
        v.duplicate_selected().unwrap();
        assert_eq!(v.selected_ids(), ["frame-1", "box-1", "leaf-1"]);
        assert_eq!(v.doc.nodes.len(), 10);
        assert_eq!(&v.doc.nodes[..6], before.nodes.as_slice());
        let world = v.doc.resolve().unwrap();
        let shift = DMat4::from_translation(DVec3::X * 0.75);
        for i in 0..4 {
            assert!(
                world[i + 6]
                    .matrix()
                    .abs_diff_eq(shift * world[i].matrix(), 1e-9)
            );
        }
        let copies = &v.doc.nodes[6..];
        assert_eq!(copies[0].parent.as_deref(), Some("middle-1"));
        assert_eq!(copies[0].body, Some(Body::default()));
        assert!(copies[1].body.is_none());
        assert_eq!(copies[2].parent.as_deref(), Some("outside"));
        assert!(copies[2].scatter.is_none());
        assert_eq!(copies[3].parent.as_deref(), Some("frame-1"));
        v.delete_selected().unwrap();
        assert_eq!(v.doc, before);
        assert_eq!(v.selected_ids(), ["outside"]);
        v.delete_selected().unwrap();
        assert!(v.selected_ids().is_empty());
    }

    #[test]
    fn prefab_duplicate_remaps_children_and_reserves_deleted_and_moved_members() {
        let mut v = scene();
        v.doc = Document::parse(
            r#"{"schema":1,"nodes":[
            {"id":"seat","parent":"frame","mesh":"box"},
            {"id":"frame","prefab":{"schema":1,"source":"desk",
                "members":{"base":"frame","a":"seat","b":"lamp","c":"cup"},
                "base":[{"id":"base"},{"id":"a","parent":"base","mesh":"box"},
                        {"id":"b","parent":"base"},{"id":"c","parent":"base"}]}},
            {"id":"cup"}
        ]}"#,
        )
        .unwrap();
        let original = v.doc.clone();
        v.duplicate("frame").unwrap();
        let copy = &v.doc.nodes[v.doc.index("frame-1").unwrap()];
        let link = copy.prefab.as_ref().unwrap();
        assert_eq!(link.members["base"], "frame-1");
        assert_eq!(link.members["a"], "seat-1");
        assert_eq!(link.members["b"], "lamp-1");
        assert_eq!(link.members["c"], "cup-1");
        assert_eq!(v.next_id("lamp"), "lamp-2");
        assert_eq!(v.next_id("cup"), "cup-2");
        assert_eq!(link.base, original.nodes[1].prefab.as_ref().unwrap().base);
        assert_eq!(v.doc.nodes.len(), 5);
        Document::parse(&serde_json::to_string(&v.doc).unwrap()).unwrap();
        v.delete_selected().unwrap();
        assert_eq!(v.doc, original);
    }

    #[test]
    fn singleton_in_unselected_descendant_rejects_all_copies_before_id_allocation() {
        let mut v = scene();
        v.doc.nodes[3].camera = Some(Default::default());
        let before = v.clone();
        assert!(v.duplicate_selected().is_err());
        assert!(v == before);
        assert!(v.serials.borrow().next.is_empty());
    }

    #[test]
    fn reparent_then_detach_preserves_all_world_poses_and_local_child_values() {
        let mut v = scene();
        let before = v.doc.clone();
        for parent in [Some("target"), None] {
            v.reparent_selected(parent).unwrap();
            assert_eq!(v.selected_ids(), ["frame", "box", "leaf"]);
            for i in [1, 2] {
                assert_eq!(v.doc.nodes[i].parent.as_deref(), parent);
            }
            for i in [0, 3, 4, 5] {
                assert_eq!(v.doc.nodes[i], before.nodes[i]);
            }
            for (a, b) in before
                .resolve()
                .unwrap()
                .iter()
                .zip(v.doc.resolve().unwrap())
            {
                assert!(a.matrix().abs_diff_eq(b.matrix(), 1e-9));
            }
            let once = v.doc.clone();
            v.reparent_selected(parent).unwrap();
            assert_eq!(v.doc, once);
        }
    }

    #[test]
    fn reparent_rejects_cycles_physics_and_shear_without_moving_first_root() {
        let mut v = scene();
        let before = v.clone();
        for id in ["frame", "middle", "leaf", "missing"] {
            assert!(v.reparent_selected(Some(id)).is_err());
            assert!(v == before);
        }
        let target = &mut v.doc.nodes[5];
        target.transform = Local::default();
        target.mesh = Some(Mesh::Box);
        target.body = Some(Body {
            dynamic: true,
            ..Default::default()
        });
        let before = v.clone();
        assert!(
            v.reparent_selected(Some("target"))
                .unwrap_err()
                .contains("Dinamik")
        );
        assert!(v == before);
        v.doc.nodes[5].body = None;
        v.doc.nodes[5].transform.scale = [2., 1., 1.];
        let before = v.clone();
        assert!(
            v.reparent_selected(Some("target"))
                .unwrap_err()
                .contains("frame")
        );
        assert!(v == before);
    }

    #[test]
    fn stale_selection_cannot_apply_a_subset() {
        let mut v = scene();
        v.doc.nodes.remove(1);
        let before = v.clone();
        assert!(v.delete_selected().is_err());
        assert!(v.duplicate_selected().is_err());
        assert!(v.reparent_selected(None).is_err());
        assert!(v == before);
    }
}
