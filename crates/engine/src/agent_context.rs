//! Compact, bounded document context for agent clients.
use crate::{EngineError, Result, Session, commands::CommandSpec};
use photostore_doc::{Layer, LayerContent};
use serde_json::{Value, json};

fn has_doc(s: &Session) -> std::result::Result<(), String> {
    s.active().map(|_| ()).ok_or_else(|| "no document open".into())
}

fn number(p: &Value, key: &str, default: u64) -> Result<u64> {
    match p.get(key) {
        None => Ok(default),
        Some(v) => v.as_u64().ok_or_else(|| EngineError::BadParams { cmd: "agent.context".into(), msg: format!("{key} must be a non-negative integer") }),
    }
}

fn short(s: &str) -> String {
    s.chars().take(512).collect()
}

fn context(s: &mut Session, p: &Value) -> Result<Value> {
    let offset = number(p, "layerOffset", 0)?;
    let note_offset = number(p, "noteOffset", 0)?;
    let limit = number(p, "limit", 50)?;
    if !(1..=100).contains(&limit) {
        return Err(EngineError::BadParams { cmd: "agent.context".into(), msg: "limit must be between 1 and 100".into() });
    }
    let st = s.active().ok_or(EngineError::NoDocument)?;
    let doc = &st.doc;
    // Traverse collapsed groups too; offsets refer to this stable depth-first order for a revision.
    let mut stack: Vec<&Layer> = doc.layers.iter().rev().collect();
    let mut layers = Vec::new();
    let mut count = 0u64;
    while let Some(layer) = stack.pop() {
        if count >= offset && count - offset < limit {
            layers.push(json!({"id": layer.id.0, "name": short(&layer.name), "kind": if layer.video.is_some() { "Video" } else { layer.content.kind_name() }, "visible": layer.visible, "privateRecording":layer.private_recording, "bounds": crate::layer_multi_cmds::layer_bounds(layer)}));
        }
        count += 1;
        if let LayerContent::Group(g) = &layer.content {
            stack.extend(g.children.iter().rev());
        }
    }
    let notes: Vec<_> = doc.notes.iter().enumerate().skip(usize::try_from(note_offset).unwrap_or(usize::MAX)).take(limit as usize)
        .map(|(i, n)| json!({"index": i, "position": n.position, "text": short(&n.text), "textTruncated": n.text.chars().nth(512).is_some(), "open": n.open, "color": n.color.to_rgb()})).collect();
    let selected: Vec<_> =
        st.selected_layers().iter().take(100).map(|id| json!({"id": id.0, "bounds": doc.layer(*id).and_then(crate::layer_multi_cmds::layer_bounds)})).collect();
    Ok(json!({
        "document": doc.id.0, "revision": st.revision, "name":short(&doc.name), "dirty":st.is_dirty(), "canUndo":st.history.can_undo(),
        "size": {"width": doc.size.width, "height": doc.size.height},
        "activeLayer": st.active_layer.map(|id| id.0), "selectedLayers": selected,
        "selectedLayersTruncated": st.selected_layers().len() > 100,
        "selectionBounds": doc.selection.as_ref().map(photostore_compose::bounds::content_bounds),
        "floatingSelection": crate::float_cmds::floating(st).is_some(),
        "layers": {"offset": offset, "total": count, "items": layers},
        "notes": {"offset": note_offset, "total": doc.notes.len(), "items": notes},
        "timeline": doc.timeline.as_ref().map(|t| json!({"fps": t.fps, "duration": t.duration, "current": t.current})),
        "recording": doc.recording.as_ref().map(|r| json!({"enabled": r.enabled, "frameCount": r.frames.len()})).unwrap_or(json!({"enabled": false, "frameCount": 0}))
    }))
}

fn note_done(s: &mut Session, p: &Value) -> Result<Value> {
    let index = p
        .get("index")
        .and_then(Value::as_u64)
        .ok_or_else(|| EngineError::BadParams { cmd: "agent.noteDone".into(), msg: "pass a non-negative note index".into() })?;
    let result = s.execute("notes.set", json!({"index": index, "color": "#00aa44", "open": false}))?;
    Ok(json!({"index":index,"changed":result.get("changed").and_then(Value::as_bool).unwrap_or(true),"revision":s.active().map(|st|st.revision)}))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "agent.context",
            label: "Agent Context",
            menu: &[],
            shortcut: None,
            params: r#"{"layerOffset":0,"noteOffset":0,"limit":50}"#,
            enabled: has_doc,
            run: context,
            journal: false,
        },
        CommandSpec {
            id: "agent.noteDone",
            label: "Complete Note",
            menu: &[],
            shortcut: None,
            params: r#"{"index":0,"ifDocument":1,"ifRevision":1}"#,
            enabled: has_doc,
            run: note_done,
            journal: false,
        },
    ]
}
