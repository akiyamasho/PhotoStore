//! Agent-facing frame exposure operations.
use crate::commands::CommandSpec;
use crate::{EngineError, Result, Session};
use photostore_doc::{FrameLayerState, LayerId, Timeline, TimelineMode};
use serde_json::{Value, json};

fn bad(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.into(), msg: msg.into() }
}
fn enabled(s: &Session) -> std::result::Result<(), String> {
    s.active().map(|_| ()).ok_or_else(|| "no document".into())
}
fn expose(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "agent.expose";
    let obj = p.as_object().ok_or_else(|| bad(C, "expected an object"))?;
    if obj.keys().any(|k| !["cels", "fps", "order", "replace", "ifDocument", "ifRevision"].contains(&k.as_str())) {
        return Err(bad(C, "unknown parameter"));
    }
    let fps = p
        .get("fps")
        .map_or(Some(24.0), Value::as_f64)
        .filter(|v| v.is_finite() && *v > 0.0 && *v <= 1000.0)
        .ok_or_else(|| bad(C, "fps must be greater than zero and at most 1000"))? as f32;
    if !fps.is_finite() || fps <= 0.0 {
        return Err(bad(C, "fps is too small to represent"));
    }
    let order = p.get("order").map_or(Some("forward"), Value::as_str).ok_or_else(|| bad(C, "invalid order"))?;
    if !["forward", "reverse", "pingPong"].contains(&order) {
        return Err(bad(C, "order must be forward, reverse, or pingPong"));
    }
    let replace = p.get("replace").map_or(Some(false), Value::as_bool).ok_or_else(|| bad(C, "replace must be boolean"))?;
    let input =
        p.get("cels").and_then(Value::as_array).filter(|a| !a.is_empty() && a.len() <= 1000).ok_or_else(|| bad(C, "cels must contain 1 to 1000 entries"))?;
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    if doc.timeline.is_some() && !replace {
        return Err(bad(C, "timeline exists; set replace:true to replace it"));
    }
    if doc
        .walk()
        .iter()
        .any(|(_, _, l)| l.position_animation.is_some() || l.opacity_animation.is_some() || l.transform_animation.is_some() || l.video.is_some())
    {
        return Err(bad(C, "layer animation or video is incompatible with exposure replacement"));
    }
    let mut cels = Vec::new();
    for cel in input {
        let o = cel.as_object().ok_or_else(|| bad(C, "each cel must be an object"))?;
        if o.keys().any(|k| k != "layer" && k != "hold") {
            return Err(bad(C, "unknown cel parameter"));
        }
        let layer = o.get("layer").ok_or_else(|| bad(C, "cel requires layer"))?;
        let matches: Vec<_> = doc.layers.iter().filter(|l| layer.as_u64() == Some(l.id.0) || layer.as_str() == Some(l.name.as_str())).collect();
        if matches.len() != 1 {
            return Err(bad(C, "cel layer must uniquely identify a top-level layer"));
        }
        let hold = o.get("hold").and_then(Value::as_u64).filter(|n| (1..=10000).contains(n)).ok_or_else(|| bad(C, "hold must be 1 to 10000 frames"))? as usize;
        cels.push((matches[0].id, hold));
    }
    if order == "reverse" {
        cels.reverse();
    }
    if order == "pingPong" && cels.len() > 2 {
        cels.extend(cels[1..cels.len() - 1].iter().rev().copied().collect::<Vec<_>>());
    }
    let duration =
        cels.iter().try_fold(0usize, |n, (_, h)| n.checked_add(*h)).filter(|n| *n <= 10000).ok_or_else(|| bad(C, "exposure exceeds 10000 frames"))?;
    if duration.checked_mul(doc.layers.len()).is_none_or(|n| n > 200000) {
        return Err(bad(C, "exposure exceeds snapshot limit"));
    }
    let ids: std::collections::HashSet<LayerId> = cels.iter().map(|c| c.0).collect();
    if let Some(old) = &doc.timeline {
        if old.mode == TimelineMode::FrameAnimation {
            for layer in &doc.layers {
                let mut seen_visible = false;
                let mut seen_hidden = false;
                for row in old.frame_states.iter() {
                    if let Some(state) = row.iter().find(|state| state.layer == layer.id) {
                        if state.visible {
                            seen_visible = true;
                        } else {
                            seen_hidden = true;
                        }
                    }
                }
                if seen_visible && seen_hidden && !ids.contains(&layer.id) {
                    return Err(bad(C, "previously animated layer omitted from cels; include it to avoid freezing its current visibility"));
                }
            }
        }
    }
    let bytes_per_frame = crate::timeline_cmds::layer_snapshot_bytes(doc).ok_or_else(|| bad(C, "snapshot size overflow"))?;
    let bytes = bytes_per_frame
        .checked_mul(duration.saturating_add(2))
        .and_then(|n| duration.checked_mul(std::mem::size_of::<Vec<FrameLayerState>>()).and_then(|h| n.checked_add(h)))
        .ok_or_else(|| bad(C, "snapshot size overflow"))?;
    crate::timeline_cmds::check_snapshot_budget(C, bytes, s.prefs().performance.history_budget_bytes())?;
    s.edit("Expose Cels", move |doc, _| {
        let templates: Vec<_> = doc
            .layers
            .iter()
            .map(|l| FrameLayerState {
                layer: l.id,
                visible: l.visible,
                opacity: l.opacity,
                position: photostore_doc::comps::layer_position(l),
                video_position: l.video.as_ref().map(|v| v.applied_translation),
                smart_transform: match &l.content {
                    photostore_doc::LayerContent::Smart(v) => Some(v.transform.m),
                    _ => None,
                },
                blend: Some(l.blend),
                fill_opacity: Some(l.fill_opacity),
                effects: Some(photostore_doc::FrameEffectsState { enabled: l.effects.enabled, items: l.effects.items.clone(), reference: l.effects.reference }),
            })
            .collect();
        let mut rows = Vec::with_capacity(duration);
        for (id, hold) in &cels {
            let row: Vec<_> = templates
                .iter()
                .map(|state| {
                    let mut state = state.clone();
                    if ids.contains(&state.layer) {
                        state.visible = state.layer == *id;
                    }
                    state
                })
                .collect();
            for _ in 0..*hold {
                rows.push(row.clone());
            }
        }
        let mut t = Timeline::new(duration, fps);
        t.mode = TimelineMode::FrameAnimation;
        t.frame_states = rows.into();
        doc.timeline = Some(t);
        crate::video_cmds::sync(doc);
        Ok(())
    })?;
    Ok(json!({"duration":duration,"fps":fps}))
}
fn sheet(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "agent.sheet";
    let obj = p.as_object().ok_or_else(|| bad(C, "expected an object"))?;
    if obj.keys().any(|k| !["start", "limit", "ifDocument", "ifRevision"].contains(&k.as_str())) {
        return Err(bad(C, "unknown parameter"));
    }
    let start = p.get("start").map_or(Some(0), Value::as_u64).ok_or_else(|| bad(C, "invalid start"))? as usize;
    let limit = p.get("limit").map_or(Some(100), Value::as_u64).filter(|n| (1..=500).contains(n)).ok_or_else(|| bad(C, "limit must be 1 to 500"))? as usize;
    let t = s.active().ok_or(EngineError::NoDocument)?.doc.timeline.as_ref().ok_or_else(|| bad(C, "no timeline"))?;
    if t.mode != TimelineMode::FrameAnimation {
        return Err(bad(C, "requires a frame animation timeline"));
    }
    let end = start.saturating_add(limit).min(t.duration);
    if start > t.duration {
        return Err(bad(C, "start exceeds duration"));
    }
    let mut budget = 32768usize;
    let mut frames = Vec::new();
    for i in start..end {
        let row = t.frame_states.get(i).map(Vec::as_slice).unwrap_or_default();
        budget = budget.checked_sub(row.len()).ok_or_else(|| bad(C, "too many layer states; request fewer frames"))?;
        let visible = row.iter().filter(|x| x.visible).map(|x| x.layer.0).collect::<Vec<_>>();
        frames.push(json!({"frame":i,"delayMs":t.frame_delays_ms.get(i).copied().unwrap_or(0),"visible":visible}));
    }
    Ok(json!({"fps":t.project_rate().as_f64(),"duration":t.duration,"start":start,"next":if end<t.duration {Some(end)}else{None},"frames":frames}))
}
pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "agent.expose",
            label: "Expose Cels",
            menu: &[],
            shortcut: None,
            params: "{cels,fps?,order?,replace?}",
            enabled,
            run: expose,
            journal: true,
        },
        CommandSpec { id: "agent.sheet", label: "Exposure Sheet", menu: &[], shortcut: None, params: "{start?,limit?}", enabled, run: sheet, journal: false },
    ]
}
