//! Native placement tool. The tentative document, selection, serial numbers
//! and authoring rule belong to the preview until the single Apply action.
use super::*;
use glam::{DVec2, DVec3};
use luma_engine::{
    document::scatter::{Choice, Scatter, Zone},
    editor_scene::revision,
};
mod points;
#[cfg(test)]
mod tests;
mod view;

#[derive(PartialEq, Copy, Clone)]
enum PointEdit {
    Start,
    End,
    Zone,
}
enum Command {
    Start,
    Place([f32; 2]),
    Preview,
    Apply,
    Cancel,
}
#[derive(Default)]
struct Counts {
    total: usize,
    kept: usize,
    blocked: usize,
    slope: usize,
    near: usize,
    outside: usize,
}
struct Preview {
    version: Version,
    counts: Counts,
}
pub(super) struct Tool {
    group: Option<String>,
    rule: Scatter,
    anchor: Local,
    preview: Option<Preview>,
    pending: Option<Command>,
    dirty: bool,
    error: Option<String>,
    pick: Option<PointEdit>,
    query: String,
}
impl Tool {
    fn open(v: &Version, group: Option<String>) -> Self {
        let n = group
            .as_ref()
            .and_then(|id| v.doc.nodes.iter().find(|n| &n.id == id));
        Self {
            group,
            rule: n
                .and_then(|n| n.scatter.as_deref())
                .cloned()
                .unwrap_or_default(),
            anchor: n.map_or_else(Local::default, |n| n.transform),
            preview: None,
            pending: Some(Command::Start),
            dirty: true,
            error: None,
            pick: None,
            query: String::new(),
        }
    }
    fn initialize(&mut self, level: &Level, engine: &Engine) {
        if self.group.is_some() {
            return;
        }
        let center = engine.editor_viewpoint().target;
        self.anchor.position = [
            center[0] - self.rule.extent[0] * 0.5,
            0.,
            center[2] - self.rule.extent[1] * 0.5,
        ];
        let nodes = &level.current.doc.nodes;
        let selected = nodes.iter().find(|n| {
            Some(&n.id) == level.current.selected.as_ref()
                && n.mesh.is_some()
                && n.animation.is_none()
                && !n.body.is_some_and(|b| b.dynamic)
        });
        self.rule.surface = selected
            .or_else(|| nodes.iter().find(|n| n.mesh == Some(Mesh::Ground)))
            .map(|n| n.id.clone());
    }

    fn place(&mut self, p: [f64; 3]) -> Result<(), String> {
        let Some(edit) = self.pick.take() else {
            return Ok(());
        };
        let local = self
            .anchor
            .matrix()?
            .inverse()
            .transform_point3(DVec3::from_array(p));
        let xz = [local.x, local.z];
        match edit {
            PointEdit::Start => self.anchor.position = p,
            PointEdit::End => self.rule.extent = xz,
            PointEdit::Zone => self.rule.zones.push(Zone {
                center: xz,
                radius: self.rule.spacing,
            }),
        }
        self.dirty = true;
        self.error = None;
        Ok(())
    }
}

fn digest(nodes: &[Node], id: &str) -> String {
    let mut children = nodes
        .iter()
        .filter(|n| n.parent.as_deref() == Some(id))
        .collect::<Vec<_>>();
    children.sort_by(|a, b| a.id.cmp(&b.id));
    revision(&serde_json::to_vec(&children).expect("valid document"))
}

// A modified member, child attachment, or imported recipe may not overwrite
// authored work. The user can undo, move the edit out, or keep the baked nodes.
fn protected(v: &Version, group: &str) -> Result<HashSet<String>, String> {
    let i = v.doc.index(group)?;
    let r = v.doc.nodes[i]
        .scatter
        .as_ref()
        .ok_or("Dağıtım kuralı bulunamadı / Missing recipe")?;
    let members: HashSet<_> = r.members.iter().map(|(_, id)| id.clone()).collect();
    if r.revision != digest(&v.doc.nodes, group)
        || members.len() + 1 != v.branch(group).len()
        || v.doc.nodes.iter().any(|n| {
            (n.parent.as_deref() == Some(group)) != members.contains(&n.id)
                || n.parent.as_ref().is_some_and(|p| members.contains(p))
        })
    {
        return Err("Alt nesneler değişti. Elle düzenlemeler korunuyor. İşlemi geri al veya grubu ayır. / Children changed. Undo edits or detach the rule.".into());
    }
    Ok(members)
}
fn generate(tool: &Tool, level: &Level, engine: &mut Engine) -> Result<Preview, String> {
    let mut v = level.current.clone();
    v.serials = Rc::new(RefCell::new(level.current.serials.borrow().clone()));
    let (group, old) = if let Some(id) = &tool.group {
        let n = &v.doc.nodes[v.doc.index(id)?];
        if n.parent.is_some() {
            return Err("Önce grubu köke taşı / Move this group to the root first".into());
        }
        (id.clone(), protected(&v, id)?)
    } else {
        let id = v.next_id("scatter");
        v.doc.nodes.push(Node {
            id: id.clone(),
            ..Default::default()
        });
        (id, HashSet::new())
    };
    // Restrict authoring to a horizontal, uniformly scaled coordinate frame.
    // Baking always preserves the complete original transformation.
    let Local {
        rotation: [rx, _, rz],
        scale: [sx, sy, sz],
        ..
    } = tool.anchor;
    if rx.abs() > 1e-10 || rz.abs() > 1e-10 || (sx - sy).abs() > 1e-10 || (sx - sz).abs() > 1e-10 {
        return Err("Düz grup ve eş ölçek gerekli / Use yaw and uniform scale on the group".into());
    }
    let anchor = tool.anchor.matrix()?;
    let mut rule = tool.rule.clone();
    let points = points::generate(&rule)?;
    let mut counts = Counts {
        total: points.len(),
        ..Default::default()
    };
    let screen = tool
        .preview
        .as_ref()
        .map_or(&level.current.doc, |p| &p.version.doc);
    let surface = if let Some(id) = &rule.surface {
        if old.contains(id) {
            return Err("Kendi yüzeyini kullanamaz / Cannot use a member as surface".into());
        }
        let i = screen.index(id)?;
        if screen.nodes[i].mesh.is_none() {
            return Err("Yüzey bulunamadı / No surface".into());
        }
        Some(i as u32 + 1)
    } else {
        None
    };
    let abs: Vec<[f64; 2]> = points
        .iter()
        .map(|p| {
            let q = anchor.transform_point3(DVec3::new(p.xz.x, 0., p.xz.y));
            [q.x, q.z]
        })
        .collect();
    let hits = if let Some(id) = surface {
        engine.editor_scatter_surface(
            engine
                .editor_object_key(id)
                .ok_or("Yüzey yüklenemedi / Missing surface")?,
            &abs,
        )?
    } else {
        vec![Some((tool.anchor.position[1], 0.)); points.len()]
    };
    let obstacles = if rule.avoid_existing {
        engine
            .editor_scatter_bounds()
            .into_iter()
            .filter_map(|(key, bounds)| {
                let n = screen.nodes.get(engine.editor_document_node(key)?)?;
                if n.parent.as_deref() == Some(&group)
                    || Some(&n.id) == rule.surface.as_ref()
                    || n.mesh == Some(Mesh::Ground)
                {
                    return None;
                }
                let [lo, hi] = bounds.map(|p| DVec2::new(p[0], p[2]));
                Some((lo, hi))
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let bottoms = rule
        .choices
        .iter()
        .map(|c| {
            if let Mesh::Model(path) = &c.mesh
                && !level.source.models.contains(path)
            {
                return Err(format!(
                    "Proje modeli bulunamadı / Missing project model   ·   {path}"
                ));
            }
            engine.editor_scatter_bottom(&c.mesh)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let bindings: HashMap<_, _> = rule.members.drain(..).collect();
    let mut distance = points::Distances::default();
    v.doc.nodes.retain(|n| !old.contains(&n.id));
    for ((p, xz), hit) in points.into_iter().zip(abs).zip(hits) {
        let Some((height, slope)) = hit else {
            counts.outside += 1;
            continue;
        };
        if slope > rule.max_slope_deg + 1e-8 {
            counts.slope += 1;
            continue;
        }
        let at = DVec2::from_array(xz);
        if rule
            .zones
            .iter()
            .any(|z| p.xz.distance_squared(z.center.into()) <= (z.radius + rule.padding).powi(2))
            || obstacles.iter().any(|&(lo, hi)| {
                at.distance_squared(at.clamp(lo, hi)) <= (rule.padding * sx).powi(2)
            })
        {
            counts.blocked += 1;
            continue;
        }
        if !distance.insert(p.xz, rule.spacing) {
            counts.near += 1;
            continue;
        }
        let choice = &rule.choices[p.choice];
        let y = (height - tool.anchor.position[1]) / sy - bottoms[p.choice] * p.scale + choice.lift;
        let id = bindings
            .get(&p.slot)
            .cloned()
            .unwrap_or_else(|| v.next_id("instance"));
        rule.members.push((p.slot, id.clone()));
        v.doc.nodes.push(Node {
            id,
            mesh: Some(choice.mesh.clone()),
            parent: Some(group.clone()),
            transform: Local {
                position: [p.xz.x, y, p.xz.y],
                scale: [p.scale; 3],
                rotation: [0., p.yaw, 0.],
            },
            ..Default::default()
        });
        counts.kept += 1;
    }
    rule.revision = digest(&v.doc.nodes, &group);
    let i = v.doc.index(&group)?;
    v.doc.nodes[i].scatter = Some(Box::new(rule));
    v.doc.nodes[i].transform = tool.anchor;
    v.select_only(Some(group));
    Ok(Preview { version: v, counts })
}

impl Level {
    pub(in crate::editor) fn distributing(&self) -> bool {
        self.distribution.is_some()
    }
    pub(in crate::editor) fn cancel_distribution(&mut self) {
        if let Some(t) = &mut self.distribution {
            t.pending = Some(Command::Cancel);
        }
    }
    pub(super) fn distribute(&mut self, group: Option<String>) {
        self.finish();
        self.distribution = Some(Tool::open(&self.current, group));
    }
    pub(super) fn update_distribution(&mut self, engine: &mut Engine) {
        let Some(mut t) = self.distribution.take() else {
            return;
        };
        let action = t.pending.take();
        let result = (|| -> Result<bool, String> {
            match action {
                Some(Command::Start) => t.initialize(self, engine),
                Some(Command::Place(uv)) => {
                    let p = engine
                        .editor_place_point(uv[0], uv[1])
                        .ok_or("Konum bulunamadı / No point found")?;
                    t.place(p)?;
                }
                Some(Command::Preview) => {
                    let next = generate(&t, self, engine)?;
                    self.source.check(&next.version.doc, false)?;
                    // Check the exact pretty-printed representation before a
                    // large preview, including the combined D1 byte limit.
                    self.source.encoded(&next.version.doc)?;
                    engine.editor_document(
                        &self.source.root,
                        &self.source.key,
                        &next.version.doc,
                        false,
                        true,
                    )?;
                    t.preview = Some(next);
                    t.dirty = false;
                    t.error = None;
                    t.pick = None;
                }
                Some(Command::Cancel) => {
                    if t.preview.is_some() {
                        engine.editor_document(
                            &self.source.root,
                            &self.source.key,
                            &self.current.doc,
                            false,
                            true,
                        )?;
                        // The preview replaced the world, including its lock set.
                        self.visibility.sync(engine);
                    }
                    return Ok(true);
                }
                Some(Command::Apply) if !t.dirty => {
                    let Some(candidate) = &t.preview else {
                        return Ok(false);
                    };
                    if candidate.counts.kept == 0 {
                        return Err("Önizleme boş / Empty preview".into());
                    }
                    let mut v = candidate.version.clone();
                    let ids = v.serials.borrow().clone();
                    v.serials = self.current.serials.clone();
                    self.change(engine, v, true)?;
                    *self.current.serials.borrow_mut() = ids;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        })();
        match result {
            Ok(true) => return,
            Err(e) => t.error = Some(e),
            Ok(false) => {}
        }
        self.distribution = Some(t);
    }
}
