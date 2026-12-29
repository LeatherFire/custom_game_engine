//! UI11 · Her önizleme, sürüklemenin başladığı belgeden hesaplanır.
use super::*;
use glam::{DMat4, DQuat, DVec3, EulerRot};
use luma_engine::document::Pose as WorldPose;

pub(super) struct Group<'a> {
    pub(super) world: Vec<WorldPose>,
    pub(super) indices: HashMap<&'a str, usize>,
    pub(super) roots: Vec<usize>,
    center: DVec3,
}

impl Version {
    pub(super) fn group(&self) -> Result<Group<'_>, String> {
        let world = self.doc.resolve()?;
        let indices: HashMap<_, _> = self
            .doc
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id.as_str(), i))
            .collect();
        for id in self.selected_ids() {
            if !indices.contains_key(id) {
                return Err(format!("Nesne bulunamadı / Missing node · {id}"));
            }
        }
        let roots = self.roots();
        let &first = roots.first().ok_or("Seçim boş / Empty selection")?;
        // Uzak konumlarda küçük farkları topla. Seçili altlar üstlerinden
        // zaten etkilendiği için ortak merkeze ikinci kez ağırlık katmaz.
        let origin = world[first].position;
        let offsets: DVec3 = roots.iter().map(|&i| world[i].position - origin).sum();
        let center = origin + offsets / roots.len() as f64;
        Ok(Group {
            world,
            indices,
            roots,
            center,
        })
    }

    pub(super) fn pivot(&self) -> Result<Pose, String> {
        let id = self
            .selected
            .as_deref()
            .ok_or("Seçim boş / Empty selection")?;
        if !self.multiple() {
            let i = self.doc.index(id)?;
            return Ok(editor_pose(self.doc.resolve()?[i].local()));
        }
        Ok(Pose {
            position: self.group()?.center.to_array(),
            rotation: [0.; 3],
            scale: [1.; 3],
        })
    }

    pub(super) fn transform_selection(&self, pose: Pose) -> Result<Version, String> {
        let id = self
            .selected
            .as_deref()
            .ok_or("Seçim boş / Empty selection")?;
        let mut next = self.clone();
        if !self.multiple() {
            next.move_world(id, pose)?;
        } else {
            self.group()?.apply(&mut next.doc, pose)?;
        }
        // Seçilmemiş altlardaki araç ve fizik kısıtlarını da topluca denetle.
        next.doc.resolve()?;
        Ok(next)
    }
}

impl Group<'_> {
    fn apply(&self, doc: &mut Document, pose: Pose) -> Result<(), String> {
        if !pose.valid() {
            return Err("Geçersiz dönüşüm / Invalid transform".into());
        }
        // Ortadaki tutamaç üç ekseni, eksen tutamacı yalnız birini değiştirir.
        // İki durumda da katsayı boyutlara ve merkezden uzaklığa uygulanır.
        let factor = f64::from(match pose.scale {
            [x, y, z] if x == y && y == z => x,
            [s, 1., 1.] | [1., s, 1.] | [1., 1., s] => s,
            _ => return Err("Tek ölçek katsayısı kullanın / Use one scale factor".into()),
        });
        let [x, y, z] = pose.rotation.map(|a| f64::from(a).to_radians());
        let turn = DQuat::from_euler(EulerRot::YXZ, y, x, z);
        let target = DVec3::from_array(pose.position);
        for &i in &self.roots {
            let node = &mut doc.nodes[i];
            let inv = match node.parent.as_deref() {
                Some(id) => self.world[self.indices[id]].matrix().inverse(),
                None => DMat4::IDENTITY,
            };
            let start = self.world[i];
            let offset = start.position - self.center;
            if pose.rotation == [0.; 3] {
                // Açıları yeniden ayrıştırmadan taşı. Eşit katsayı, üst
                // düğümün ölçeği farklı olsa da yerel eksenlere uygulanabilir.
                let delta = (target - self.center) + offset * (factor - 1.);
                let t = &mut node.transform;
                t.position =
                    (DVec3::from_array(t.position) + inv.transform_vector3(delta)).to_array();
                t.scale = t.scale.map(|s| s * factor);
            } else {
                let end = WorldPose {
                    position: target + turn * (offset * factor),
                    rotation: turn * start.rotation,
                    scale: start.scale * factor,
                };
                node.transform = WorldPose::decompose(inv * end.matrix())
                    .map_err(|e| format!("{} · {e}", node.id))?
                    .local();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(nodes: &str, selected: &[&str]) -> Version {
        let mut v = Version {
            doc: Document::parse(&format!(r#"{{"schema":1,"nodes":[{nodes}]}}"#)).unwrap(),
            selected: None,
            others: vec![],
            serials: Default::default(),
        };
        v.set_selection(selected.iter().map(|id| id.to_string()).collect());
        v
    }

    #[test]
    fn one_box_keeps_the_world_gizmo_and_independent_axis_scale() {
        let start = scene(
            r#"{"id":"parent","transform":{"scale":[2,2,2],"rotation":[0.3,0.4,0.2]}},
               {"id":"box","parent":"parent","mesh":"box","transform":{"position":[1,0,0]}}"#,
            &["box"],
        );
        let mut pose = start.pivot().unwrap();
        assert_eq!(pose, editor_pose(start.doc.resolve().unwrap()[1].local()));
        pose.scale[0] = 3.;
        pose.position[2] += 1.;
        let mut expected = start.clone();
        expected.move_world("box", pose).unwrap();
        assert_eq!(start.transform_selection(pose).unwrap().doc, expected.doc);
    }

    #[test]
    fn selected_grandchild_keeps_its_local_pose_and_does_not_bias_the_center() {
        let mut start = scene(
            r#"{"id":"leaf","parent":"middle","transform":{"position":[1,0,0]}},
               {"id":"middle","parent":"top","transform":{"position":[0,2,0]}},
               {"id":"top","transform":{"position":[1,0,0],"scale":[2,2,2]}},
               {"id":"other","transform":{"position":[5,0,0]}}"#,
            &["top", "other", "leaf"],
        );
        let mut pose = start.pivot().unwrap();
        assert_eq!(pose.position, [3., 0., 0.]);
        assert_eq!(pose.rotation, [0.; 3]);
        assert_eq!(pose.scale, [1.; 3]);
        pose.position = [10., 0., 0.];
        pose.rotation[1] = 90.;
        pose.scale = [2.; 3];
        let next = start.transform_selection(pose).unwrap();
        assert_eq!(next.selected_ids(), start.selected_ids());
        assert_eq!(next.doc.nodes[..2], start.doc.nodes[..2]);
        let world = next.doc.resolve().unwrap();
        assert!(
            world[0]
                .position
                .abs_diff_eq(DVec3::new(10., 8., 0.), 1e-12)
        );
        assert!(
            world[2]
                .position
                .abs_diff_eq(DVec3::new(10., 0., 4.), 1e-12)
        );
        assert!(
            world[3]
                .position
                .abs_diff_eq(DVec3::new(10., 0., -4.), 1e-12)
        );
        start.set_selection(vec!["leaf".into(), "top".into()]);
        let single_root = start.pivot().unwrap();
        assert_eq!(single_root.position, [1., 0., 0.]);
        assert_eq!(single_root.scale, [1.; 3]);
        assert_eq!(
            start.transform_selection(single_root).unwrap().doc,
            start.doc
        );
    }

    #[test]
    fn world_turn_precedes_each_objects_rotation_under_different_parents() {
        let start = scene(
            r#"{"id":"a","transform":{"scale":[2,2,2],"rotation":[0.6,0.1,0]}},
               {"id":"b","transform":{"position":[7,2,0],"rotation":[0,-0.2,0.8]}},
               {"id":"left","parent":"a","transform":{"position":[1,0,0],"rotation":[0,1,0]}},
               {"id":"right","parent":"b","transform":{"position":[2,1,0],"scale":[1,2,3]}}"#,
            &["left", "right"],
        );
        let before = start.doc.resolve().unwrap();
        let center = (before[2].position + before[3].position) / 2.;
        let pose = Pose {
            position: [-4., 2., 1.],
            rotation: [30., -15., 55.],
            scale: [0.75; 3],
        };
        let next = start.transform_selection(pose).unwrap();
        assert_eq!(next.doc.nodes[..2], start.doc.nodes[..2]);
        let after = next.doc.resolve().unwrap();
        let transform = Local {
            position: pose.position,
            rotation: pose.rotation.map(|a| f64::from(a).to_radians()),
            scale: [0.75; 3],
        }
        .matrix()
        .unwrap()
            * DMat4::from_translation(-center);
        for i in [2, 3] {
            assert!(
                after[i]
                    .matrix()
                    .abs_diff_eq(transform * before[i].matrix(), 1e-12)
            );
        }
    }

    #[test]
    fn gizmo_axes_and_center_scale_world_spheres_uniformly() {
        let start = scene(
            r#"{"id":"frame","transform":{"scale":[2,1,0.5],"rotation":[0.173,1.713,0.286]}},
               {"id":"ball","parent":"frame","mesh":"sphere","body":{},
                "transform":{"scale":[0.5,1,2]}},
               {"id":"other","mesh":"sphere","body":{"dynamic":true},
                "transform":{"position":[4,0,0],"scale":[2,2,2]}}"#,
            &["ball", "other"],
        );
        let pivot = start.pivot().unwrap();
        for scale in [[1.5, 1., 1.], [1., 1.5, 1.], [1., 1., 1.5], [1.5; 3]] {
            let next = start.transform_selection(Pose { scale, ..pivot }).unwrap();
            let world = next.doc.resolve().unwrap();
            assert_eq!(world[1].scale.as_vec3().to_array(), [1.5; 3]);
            assert_eq!(world[2].scale.as_vec3().to_array(), [3.; 3]);
            assert!(world[1].position.abs_diff_eq(-DVec3::X, 1e-12));
            assert_eq!(world[2].position, DVec3::X * 5.);
            assert_eq!(next.doc.nodes[1].transform.scale, [0.75, 1.5, 3.]);
        }
    }

    #[test]
    fn vehicle_can_turn_but_rejects_scaling_its_branch_or_itself() {
        let mut start = scene(
            r#"{"id":"box","mesh":"box"},{"id":"group"},
               {"id":"car","parent":"group","vehicle":{},"transform":{"position":[4,0,0]}}"#,
            &["box", "group"],
        );
        let before = start.doc.clone();
        for id in ["group", "car"] {
            start.set_selection(vec!["box".into(), id.into()]);
            let mut pose = start.pivot().unwrap();
            pose.rotation[1] = 60.;
            let turned = start.transform_selection(pose).unwrap();
            assert!(
                turned.doc.resolve().unwrap()[2]
                    .scale
                    .abs_diff_eq(DVec3::ONE, 1e-12)
            );
            pose.scale = [1.2; 3];
            let err = start.transform_selection(pose).err().unwrap();
            assert!(err.contains("car"), "{err}");
            assert_eq!(start.doc, before);
        }
    }

    #[test]
    fn unrepresentable_local_shear_rejects_the_whole_drag() {
        let start = scene(
            r#"{"id":"first"},{"id":"parent","transform":{"scale":[2,1,1]}},
               {"id":"child","parent":"parent","transform":{"position":[3,1,0]}}"#,
            &["first", "child"],
        );
        let before = start.doc.clone();
        let mut pose = start.pivot().unwrap();
        pose.rotation[2] = 45.;
        let err = start.transform_selection(pose).err().unwrap();
        assert!(err.contains("child") && err.contains("eksen"), "{err}");
        assert_eq!(start.doc, before);
        pose.rotation[2] = 90.;
        assert!(start.transform_selection(pose).is_ok());
    }

    #[test]
    fn submillimeter_previews_at_100_km_preserve_local_rotation() {
        let start = scene(
            r#"{"id":"frame","transform":{"position":[100000,0,0],"scale":[2,2,2]}},
               {"id":"a","parent":"frame","transform":{"position":[0.0005,0,0],"rotation":[0,7.234567891,0]}},
               {"id":"b","transform":{"position":[100000.003,0,0]}}"#,
            &["a", "b"],
        );
        let pivot = start.pivot().unwrap();
        assert!((pivot.position[0] - 100000.002).abs() < 1e-10);
        for shift in [0.0002, -0.0001, 0.] {
            let mut pose = pivot;
            pose.position[0] += shift;
            let next = start.transform_selection(pose).unwrap();
            let after = next.doc.resolve().unwrap();
            assert!((after[1].position.x - (100000.001 + shift)).abs() < 1e-10);
            assert!((after[2].position.x - (100000.003 + shift)).abs() < 1e-10);
            assert_eq!(
                next.doc.nodes[1].transform.rotation,
                start.doc.nodes[1].transform.rotation
            );
            if shift == 0. {
                assert_eq!(next.doc, start.doc);
            }
        }
    }

    #[test]
    fn invalid_pose_and_empty_or_stale_selection_have_no_preview() {
        let mut start = scene(r#"{"id":"a"},{"id":"b"}"#, &["a", "b"]);
        let pivot = start.pivot().unwrap();
        for scale in [[0.; 3], [-1.; 3], [1., 2., 3.], [2., 2., 1.], [f32::NAN; 3]] {
            assert!(start.transform_selection(Pose { scale, ..pivot }).is_err());
        }
        let mut bad = pivot;
        bad.position[2] = f64::INFINITY;
        assert!(start.transform_selection(bad).is_err());
        start.doc.nodes.remove(0);
        assert!(start.pivot().is_err());
        assert!(start.transform_selection(pivot).is_err());
        start.set_selection(vec![]);
        assert!(start.pivot().is_err());
        assert!(start.transform_selection(pivot).is_err());
    }
}
