//! Agent-oriented assembly of existing video layers using the native timeline editor.
use crate::commands::CommandSpec;
use crate::{EngineError, Result, Session};
use photostore_doc::{LayerId, TimelineMode};
use serde_json::{Value, json};
use std::collections::HashSet;

fn has_doc(s: &Session) -> std::result::Result<(), String> {
    s.active().map(|_| ()).ok_or_else(|| "no document".into())
}
fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: "agent.sequence".into(), msg: msg.into() }
}
fn clips(s: &mut Session, p: &Value) -> Result<Value> {
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    let Some(t) = &doc.timeline else {
        return Ok(json!({"timeline": null, "clips": []}));
    };
    let page = |key: &str, default: usize| -> Result<usize> {
        match p.get(key) {
            None => Ok(default),
            Some(n) => n
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or_else(|| EngineError::BadParams { cmd: "agent.clips".into(), msg: format!("invalid {key}") }),
        }
    };
    let offset = page("offset", 0)?;
    let limit = page("limit", 100)?;
    if !(1..=256).contains(&limit) {
        return Err(EngineError::BadParams { cmd: "agent.clips".into(), msg: "limit must be 1..256".into() });
    }
    let rows: Vec<Value> = t
        .layer_ranges
        .iter().skip(offset).take(limit)
        .filter_map(|r| {
            let layer = doc.layer(r.layer)?;
            let Some(video) = layer.video.as_ref() else {
                return Some(json!({"layer":r.layer.0,"start":r.start,"end":r.end,"enabled":r.enabled,"type":"still"}));
            };
            let playback = r.playback.clone().unwrap_or(photostore_doc::ClipPlayback {
                source_in_seconds: video.playback.source_in_seconds,
                speed: video.playback.speed,
                ..Default::default()
            });
            Some(json!({"layer":r.layer.0,"start":r.start,"end":r.end,"enabled":r.enabled,"type":"video","sourceInSeconds":playback.source_in_seconds,"speed":playback.speed}))
        })
        .collect();
    Ok(json!({"fps":t.project_rate().as_f64(),"duration":t.duration,"total":t.layer_ranges.len(),"offset":offset,"clips":rows}))
}
fn sequence(s: &mut Session, p: &Value) -> Result<Value> {
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    let items =
        p.get("clips").and_then(Value::as_array).filter(|x| !x.is_empty() && x.len() <= 256).ok_or_else(|| bad("clips must contain 1 to 256 entries"))?;
    let replace = p.get("replace").map(|v| v.as_bool().ok_or_else(|| bad("replace must be boolean"))).transpose()?.unwrap_or(false);
    if doc.timeline.is_some() && !replace {
        return Err(bad("timeline already exists; set replace:true to edit its clip ranges"));
    }
    if let Some(t) = &doc.timeline {
        if t.mode != TimelineMode::Video {
            return Err(bad("existing timeline must be a video timeline"));
        }
        if t.main_track_magnet {
            return Err(bad("disable main track magnet before sequencing"));
        }
    }
    let fps = p
        .get("fps")
        .map(|x| x.as_f64().filter(|n| n.is_finite() && *n > 0.0 && *n <= 1000.0).ok_or_else(|| bad("fps must be greater than zero and at most 1000")))
        .transpose()?
        .unwrap_or_else(|| doc.timeline.as_ref().map_or(24.0, |t| t.project_rate().as_f64()));
    if doc.timeline.as_ref().is_some_and(|t| (t.project_rate().as_f64() - fps).abs() > 1e-6) {
        return Err(bad("fps must match the existing timeline"));
    }
    let mut seen = HashSet::new();
    let mut plan = Vec::new();
    let mut end = 0usize;
    for item in items {
        if item.as_object().is_none_or(|o| o.keys().any(|k| !matches!(k.as_str(), "layer" | "frames" | "sourceInSeconds"))) {
            return Err(bad("each clip accepts layer, frames, and optional sourceInSeconds"));
        }
        let id = item.get("layer").and_then(Value::as_u64).ok_or_else(|| bad("each clip needs a numeric layer"))?;
        if !seen.insert(id) {
            return Err(bad("duplicate layer; duplicate the layer to reuse a source"));
        }
        let layer = doc.layer(LayerId(id)).ok_or(EngineError::NoLayer(LayerId(id)))?;
        let video = layer.video.as_ref();
        if video.is_none() && item.get("sourceInSeconds").is_some() {
            return Err(bad("sourceInSeconds is only supported for video layers"));
        }
        let frames = item
            .get("frames")
            .and_then(Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .filter(|v| *v > 0)
            .ok_or_else(|| bad("frames must be a positive integer"))?;
        let source = item
            .get("sourceInSeconds")
            .map(|v| v.as_f64().filter(|x| x.is_finite() && *x >= 0.0).ok_or_else(|| bad("sourceInSeconds must be finite and nonnegative")))
            .transpose()?
            .unwrap_or(0.0);
        if let Some(video) = video {
            let available = crate::timeline_cmds::video_source_duration(video);
            if source >= available || source + frames as f64 / fps > available + 1.0 / fps + 1e-9 {
                return Err(bad(format!("layer {id} clip exceeds its source duration")));
            }
        }
        let is_video = video.is_some();
        let start = end;
        end = end.checked_add(frames).filter(|x| *x <= 1_000_000).ok_or_else(|| bad("sequence exceeds timeline frame limit"))?;
        plan.push((id, start, end, source, is_video));
    }
    if doc.timeline.is_none() {
        s.execute("timeline.create", json!({"duration":end,"fps":fps,"mode":"video"}))?;
    }
    for (index, (id, start, end, source, is_video)) in plan.iter().enumerate() {
        let result = if *is_video {
            s.execute("timeline.setVideoClip", json!({"layer":id,"start":start,"end":end,"sourceInSeconds":source,"speed":1.0}))
        } else {
            s.execute("timeline.setLayerRange", json!({"layer":id,"start":start,"end":end}))
        };
        if let Err(e) = result {
            return Err(bad(format!("clip {} failed after {} clip edits: {}; use Undo to revert completed edits", index + 1, index, e)));
        }
    }
    let mut response = clips(s, &json!({"limit":256}))?;
    response["sequenceEnd"] = json!(end);
    Ok(response)
}
pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "agent.sequence",
            label: "Sequence Video Clips",
            menu: &[],
            shortcut: None,
            params: "{clips:[{layer,frames,sourceInSeconds?}],fps?,replace?:false}",
            enabled: has_doc,
            run: sequence,
            journal: false,
        },
        CommandSpec {
            id: "agent.clips",
            label: "List Video Clips",
            menu: &[],
            shortcut: None,
            params: "{offset?:0,limit?:100}",
            enabled: has_doc,
            run: clips,
            journal: false,
        },
    ]
}
