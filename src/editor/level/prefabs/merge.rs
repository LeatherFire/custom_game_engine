//! Taban, sahne ve kaynak arasındaki farklar. Kimlik ve üst bağlantıları
//! yalnız aynı örneğin ad alanında karşılaştırılır.
use super::*;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Incoming,
    Local,
    Conflict,
}
use Kind::*;

pub(super) struct Row {
    pub kind: Kind,
    pub path: String,
    pub value: String,
}
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "—".into(),
        Value::Number(n) if n.is_f64() => {
            let x = n.as_f64().unwrap();
            if x.abs() > 0. && x.abs() < 1e-5 {
                format!("{x:.3e}")
            } else {
                format!("{x:.6}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            }
        }
        Value::Object(_) => "{…}".into(),
        Value::Array(a) if a.len() > 4 => format!("[{}]", a.len()),
        Value::String(s) => s.chars().take(72).collect(),
        _ => value.to_string().chars().take(72).collect(),
    }
}

fn note(rows: &mut Vec<Row>, kind: Kind, path: &str, value: &str) {
    rows.push(Row {
        kind,
        path: path.into(),
        value: value.into(),
    });
}

// Sayısal vektörler eksen eksen, nesneler alan alan birleşir. Sıralı
// bileşen listelerinin üyeleri indis üzerinden yanlış eşlenmemeli.
fn combine(path: &str, old: &Value, local: &Value, new: &Value, rows: &mut Vec<Row>) -> Value {
    if old == local && old == new {
        return old.clone();
    }
    if let (Value::Object(o), Value::Object(l), Value::Object(n)) = (old, local, new) {
        let mut merged = serde_json::Map::new();
        let keys: std::collections::BTreeSet<_> =
            o.keys().chain(l.keys()).chain(n.keys()).collect();
        for key in keys {
            let field = combine(
                &format!("{path}.{key}"),
                &old[key],
                &local[key],
                &new[key],
                rows,
            );
            if !field.is_null() {
                merged.insert(key.clone(), field);
            }
        }
        return Value::Object(merged);
    }
    if let (Value::Array(o), Value::Array(l), Value::Array(n)) = (old, local, new)
        && o.len() == l.len()
        && o.len() == n.len()
        && o.iter().all(Value::is_number)
        && o.len() == 3
        && matches!(
            path.rsplit('.').next(),
            Some("position" | "rotation" | "scale" | "boxSize")
        )
    {
        return Value::Array(
            (0..3)
                .map(|i| {
                    combine(
                        &format!("{path}.{}", ["x", "y", "z"][i]),
                        &o[i],
                        &l[i],
                        &n[i],
                        rows,
                    )
                })
                .collect(),
        );
    }
    let kind = if local == old || local == new {
        Incoming
    } else if new == old {
        Local
    } else {
        Conflict
    };
    let value = match kind {
        Incoming => format!("{} → {}", shown(old), shown(new)),
        Local => shown(local),
        Conflict => format!("{}  ←  {}", shown(local), shown(new)),
    };
    note(rows, kind, path, &value);
    if kind == Incoming {
        new.clone()
    } else {
        local.clone()
    }
}

pub(super) fn describe(doc: &Document, next: &Document, rows: &mut Vec<Row>) {
    let mut before: BTreeMap<_, _> = doc.nodes.iter().map(|n| (&n.id, n)).collect();
    for node in &next.nodes {
        if let Some(old) = before.remove(&node.id) {
            let a = serde_json::to_value(old).unwrap();
            combine(&node.id, &a, &a, &serde_json::to_value(node).unwrap(), rows);
        } else {
            note(rows, Incoming, &node.id, "+");
        }
    }
    for key in before.keys() {
        note(rows, Incoming, key, "−");
    }
}

fn mapped(node: &Node, map: &BTreeMap<String, String>, owner: &Node) -> Node {
    let mut n = node.clone();
    n.id = map[&node.id].clone();
    if let Some(parent) = &n.parent {
        n.parent = Some(map[parent].clone());
    } else {
        n.parent = owner.parent.clone();
        n.transform = owner.transform;
    }
    n
}

pub(super) fn update(
    v: &mut Version,
    id: &str,
    link: &PrefabLink,
    source: &Document,
    rows: &mut Vec<Row>,
) -> Result<(), String> {
    if root(&source.nodes)?.id != root(&link.base)?.id {
        return Err("Kaynak kök kimliği değişti / Source root ID changed".into());
    }
    let owner = v.doc.nodes[v.doc.index(id)?].clone();
    let mut map = link.members.clone();
    let old: HashMap<_, _> = link.base.iter().map(|n| (&n.id, n)).collect();
    let new: HashMap<_, _> = source.nodes.iter().map(|n| (&n.id, n)).collect();
    let current: HashMap<_, _> = v
        .doc
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.clone(), i))
        .collect();
    let branch = v.branch(id);
    let mut absent = HashSet::new();
    for n in &source.nodes {
        let sid = map.entry(n.id.clone()).or_insert_with(|| v.next_id(&n.id));
        if old.contains_key(&n.id) && !branch.contains(sid) {
            absent.insert(sid.clone());
        }
    }
    // Yerelde silinmiş bir üst varsa onun yeni altları da yerleştirilemez.
    // Üstler dosyada çocuklardan sonra gelebilir.
    while !absent.is_empty() {
        let before = absent.len();
        for n in &source.nodes {
            if !old.contains_key(&n.id)
                && n.parent.as_ref().is_some_and(|p| absent.contains(&map[p]))
            {
                absent.insert(map[&n.id].clone());
            }
        }
        if before == absent.len() {
            break;
        }
    }
    let mut removed = HashSet::new();
    for prev in &link.base {
        if new.contains_key(&prev.id) {
            continue;
        }
        let sid = map.remove(&prev.id).unwrap();
        if let Some(i) = current.get(&sid) {
            if branch.contains(&sid) && v.doc.nodes[*i] == mapped(prev, &link.members, &owner) {
                removed.insert(sid);
            } else {
                note(rows, Conflict, &sid, "✎  ←  −");
            }
        }
    }
    let mut added = HashSet::new();
    for n in &source.nodes {
        let incoming = mapped(n, &map, &owner);
        let sid = &incoming.id;
        if let Some(prev) = old.get(&n.id) {
            if absent.contains(sid) {
                let marker = if current.contains_key(sid) {
                    "↗"
                } else {
                    "−"
                };
                note(rows, if *prev != n { Conflict } else { Local }, sid, marker);
                continue;
            }
            let target = &mut v.doc.nodes[current[sid]];
            let mut local = target.clone();
            local.prefab = None;
            let base = mapped(prev, &link.members, &owner);
            if incoming == base && local == base {
                continue;
            }
            // Üst değişince iki dönüşümün koordinat sistemleri farklıdır.
            // Çatışan iki pozu eksen eksen birleştirmek nesneyi sıçratır.
            let mut candidate = incoming.clone();
            let changed = |n: &Node| n.parent != base.parent || n.transform != base.transform;
            if (local.parent != incoming.parent && changed(&local) && changed(&incoming))
                || incoming.parent.as_ref().is_some_and(|p| absent.contains(p))
            {
                candidate.parent = base.parent.clone();
                candidate.transform = base.transform;
                note(
                    rows,
                    Conflict,
                    &format!("{sid}.parent + transform"),
                    &format!(
                        "{} ← {}",
                        local.parent.as_deref().unwrap_or("—"),
                        incoming.parent.as_deref().unwrap_or("—")
                    ),
                );
            }
            let merged = combine(
                sid,
                &serde_json::to_value(base).unwrap(),
                &serde_json::to_value(&local).unwrap(),
                &serde_json::to_value(&candidate).unwrap(),
                rows,
            );
            *target = serde_json::from_value(merged).map_err(|e| format!("{sid} · {e}"))?;
        } else {
            added.insert(sid.clone());
            v.doc.nodes.push(incoming);
        }
    }

    // Bir silme alt nesneleri de silecekse, yerel eklerin ve düzenlemelerin
    // ihtiyaç duyduğu üstleri koru. D1 sırası serbest, derinlik en çok 64.
    loop {
        let before = removed.len();
        for n in &v.doc.nodes {
            let Some(p) = &n.parent else {
                continue;
            };
            if removed.contains(&n.id) {
                continue;
            }
            if removed.remove(p) {
                note(rows, Conflict, p, "+  ←  −");
            }
        }
        if before == removed.len() {
            break;
        }
    }
    v.doc.nodes.retain(|n| {
        if removed.contains(&n.id) {
            note(rows, Incoming, &n.id, "−");
            return false;
        }
        if added.contains(&n.id) {
            if absent.contains(&n.id) {
                note(rows, Conflict, &n.id, "−  ←  +");
                return false;
            }
            note(rows, Incoming, &n.id, "+");
        }
        true
    });
    let tracked: HashSet<_> = link.members.values().collect();
    for n in &v.doc.nodes {
        if branch.contains(&n.id) && !tracked.contains(&n.id) {
            note(rows, Local, &n.id, "+");
        }
    }
    bind(v, id, &link.source, source, map)
}
