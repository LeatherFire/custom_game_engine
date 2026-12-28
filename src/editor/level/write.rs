//! Preserve sparse documents, original number spellings and unrelated lines.
//! The typed, already validated document remains the only source of new values.
use luma_engine::document::Document;
use serde_json::{Value, value::RawValue};
use std::collections::{BTreeMap, HashMap};

type Result<T> = std::result::Result<T, serde_json::Error>;

fn offset(parent: &str, child: &RawValue) -> usize {
    // Borrowed RawValues are contiguous slices of the input to from_str.
    child.get().as_ptr() as usize - parent.as_ptr() as usize
}

fn splice(text: &str, mut edits: Vec<(&RawValue, String)>) -> String {
    edits.sort_unstable_by_key(|(item, _)| offset(text, item));
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    for (item, replacement) in edits {
        let index = offset(text, item);
        out.push_str(&text[start..index]);
        out.push_str(&replacement);
        start = index + item.get().len();
    }
    out.push_str(&text[start..]);
    out
}

fn format_value(value: &impl serde::Serialize, indent: usize) -> Result<String> {
    let line = format!("\n{}", " ".repeat(indent));
    Ok(serde_json::to_string_pretty(value)?.replace('\n', &line))
}

/// Recurse only into edited members. A newly added or removed key may change
/// the shape of the immediate containing object, never its siblings.
fn patch(source: &str, old: &Value, new: &Value, indent: usize) -> Result<String> {
    if old == new {
        return Ok(source.to_owned());
    }
    let mut edits = Vec::new();
    match (old, new) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            let items: Vec<&RawValue> = serde_json::from_str(source)?;
            if items.len() != a.len() {
                return format_value(new, indent);
            }
            for ((x, y), raw) in a.iter().zip(b).zip(items) {
                if x != y {
                    edits.push((raw, patch(raw.get(), x, y, indent + 2)?));
                }
            }
        }
        (Value::Object(a), Value::Object(b)) if source.starts_with('{') => {
            let items: BTreeMap<String, &RawValue> = serde_json::from_str(source)?;
            if a.keys().any(|k| !b.contains_key(k))
                || b.iter()
                    .any(|(k, v)| a.get(k) != Some(v) && !items.contains_key(k))
            {
                return format_value(new, indent);
            }
            for (key, raw) in items {
                if let Some(y) = b.get(&key)
                    && a.get(&key) != Some(y)
                {
                    edits.push((raw, patch(raw.get(), &old[&key], y, indent + 2)?));
                }
            }
        }
        _ => return format_value(new, indent),
    }
    Ok(splice(source, edits))
}

// Keep the original node array byte-for-byte when a root setting changes.
// Compute spans after node edits: "nodes" may precede either "fog" or "schema".
fn write_fog(mut text: String, fog: Option<bool>) -> Result<String> {
    let top: BTreeMap<String, &RawValue> = serde_json::from_str(&text)?;
    let end = |v: &RawValue| offset(&text, v) + v.get().len();
    match (top.get("fog"), fog) {
        (None, Some(value)) => {
            let at = end(top["schema"]);
            let body = text.trim_start()[1..].trim_end();
            let indent = &body[..body.len() - body.trim_start().len()];
            text.insert_str(at, &format!(",{indent}\"fog\": {value}"));
        }
        (Some(v), Some(value)) => {
            let span = offset(&text, v)..end(v);
            text.replace_range(span, &value.to_string());
        }
        (Some(v), None) => {
            let at = end(v);
            // Drop the preceding comma, or the following one for the first
            // member. Both schema and nodes are required in a valid document.
            let previous = top.values().map(|r| end(r)).filter(|&i| i < at).max();
            let span = if let Some(start) = previous {
                start..at
            } else {
                let start = text.find('{').unwrap() + 1;
                start..at + text[at..].find(',').unwrap() + 1
            };
            text.replace_range(span, "");
        }
        (None, None) => {}
    }
    Ok(text)
}

fn rewrite(text: &str, old: &Document, new: &Document) -> Result<String> {
    let top: BTreeMap<String, &RawValue> = serde_json::from_str(text)?;
    let field = top["nodes"];
    let raw: Vec<&RawValue> = serde_json::from_str(field.get())?;
    let by_id: HashMap<_, _> = old
        .nodes
        .iter()
        .zip(raw)
        .map(|(n, raw)| (n.id.as_str(), (n, raw)))
        .collect();
    let same_order = old
        .nodes
        .iter()
        .map(|n| &n.id)
        .eq(new.nodes.iter().map(|n| &n.id));
    let mut values = Vec::new();
    let mut edits = vec![];
    for node in &new.nodes {
        let Some(&(prev, raw)) = by_id.get(node.id.as_str()) else {
            values.push(format_value(node, 4)?);
            continue;
        };
        if node == prev {
            if !same_order {
                values.push(raw.get().to_owned());
            }
            continue;
        }
        let value = patch(
            raw.get(),
            &serde_json::to_value(prev)?,
            &serde_json::to_value(node)?,
            4,
        )?;
        if same_order {
            edits.push((raw, value));
        } else {
            values.push(value);
        }
    }
    if !same_order {
        let array = if values.is_empty() {
            "[]".to_owned()
        } else {
            format!("[\n    {}\n  ]", values.join(",\n    "))
        };
        edits.push((field, array));
    }
    let out = splice(text, edits);
    if old.fog != new.fog {
        return write_fog(out, new.fog);
    }
    Ok(out)
}

pub(super) fn update(
    bytes: &[u8],
    old: &Document,
    new: &Document,
) -> std::result::Result<Vec<u8>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let output = rewrite(text, old, new).map_err(|e| e.to_string())?;
    // Check byte limits, precision, lifetimes and the complete schema again
    // before any write. A formatting error must never corrupt the project.
    if Document::parse(&output)? != *new {
        return Err("Sahne kayıt doğrulaması başarısız".into());
    }
    Ok(output.into_bytes())
}

#[test]
fn root_setting_preserves_other_members_and_concurrent_node_edits() {
    let nodes = r#""nodes":[{"id":"fog","name":"fog, {test}","transform":{"scale":[2, 8e-1,1]}}]"#;
    for original in [
        format!("{{\r\n  \"schema\":1,\r\n  {nodes}\r\n}}\r\n"),
        format!("  {{{nodes},\"schema\":1}}"),
    ] {
        let before = Document::parse(&original).unwrap();
        let mut next = before.clone();
        next.fog = Some(false);
        let saved = update(original.as_bytes(), &before, &next).unwrap();
        assert_eq!(update(&saved, &next, &before).unwrap(), original.as_bytes());
        let mut both = next.clone();
        both.fog = Some(true);
        both.nodes[0].name = "Güneş ve sis".into();
        let edited = String::from_utf8(update(&saved, &next, &both).unwrap()).unwrap();
        assert!(edited.contains("8e-1"));
        let mut inherited = both.clone();
        inherited.fog = None;
        inherited.nodes[0].name = before.nodes[0].name.clone();
        assert_eq!(
            update(edited.as_bytes(), &both, &inherited).unwrap(),
            original.as_bytes()
        );
    }
    let first = format!(r#"{{"f\u006fg":true,"schema":1,{nodes}}}"#);
    let before = Document::parse(&first).unwrap();
    let mut next = before.clone();
    next.fog = None;
    assert_eq!(
        update(first.as_bytes(), &before, &next).unwrap(),
        format!(r#"{{"schema":1,{nodes}}}"#).as_bytes()
    );
}

#[test]
fn edits_only_the_changed_value_and_preserves_surviving_nodes() {
    let raw = r#"{"schema":1, "nodes":[
    {"id":"a", "transform": {"position":[ 1, 2, 3 ]}},
    {"id":"b","mesh":"box","transform":{"scale":[2, 8e-1,1]}}
  ]}"#;
    let before = Document::parse(raw).unwrap();
    let mut after = before.clone();
    after.nodes[0].transform.position[1] = -0.35;
    assert_eq!(
        update(raw.as_bytes(), &before, &after).unwrap(),
        raw.replace("1, 2, 3", "1, -0.35, 3").as_bytes()
    );
    after.nodes.remove(0);
    let reduced = update(raw.as_bytes(), &before, &after).unwrap();
    assert!(
        String::from_utf8(reduced)
            .unwrap()
            .contains(r#"{"id":"b","mesh":"box","transform":{"scale":[2, 8e-1,1]}}"#)
    );
    after.nodes.clear();
    assert!(update(raw.as_bytes(), &before, &after).is_ok());
}
