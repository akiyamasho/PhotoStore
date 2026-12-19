//! Compact agent drawing commands, backed by the ordinary shape and paint commands.
use crate::{EngineError, Result, Session, commands::CommandSpec};
use serde_json::{Value, json};

fn error(msg: impl Into<String>) -> EngineError {
    EngineError::Other(format!("agent.draw: {}", msg.into()))
}

fn path(d: &str) -> Result<Value> {
    if d.len() > 65536 {
        return Err(error("path exceeds 65536 bytes"));
    }
    let spaced = d.replace(',', " ");
    let tokens: Vec<&str> = spaced.split_whitespace().collect();
    let mut i = 0;
    let mut subs = Vec::new();
    let mut knots: Vec<Value> = Vec::new();
    let mut closed = false;
    let mut current = [0.0, 0.0];
    while i < tokens.len() {
        let cmd = tokens[i];
        i += 1;
        if cmd == "Z" {
            if knots.is_empty() || closed {
                return Err(error("Z requires an open subpath"));
            }
            closed = true;
            continue;
        }
        let count = match cmd {
            "M" | "L" => 2,
            "Q" => 4,
            "C" => 6,
            _ => return Err(error(format!("unsupported path command `{cmd}`; separate commands and numbers with spaces"))),
        };
        if i + count > tokens.len() {
            return Err(error(format!("{cmd} needs {count} numbers")));
        }
        let mut n = Vec::new();
        for t in &tokens[i..i + count] {
            let v: f64 = t.parse().map_err(|_| error(format!("invalid coordinate `{t}`")))?;
            if !v.is_finite() || v.abs() > 1_000_000.0 {
                return Err(error("coordinates must be finite and within ±1000000"));
            }
            n.push(v);
        }
        i += count;
        if cmd == "M" {
            if !knots.is_empty() {
                subs.push(json!({"knots":knots,"closed":closed}));
                knots = Vec::new();
            }
            current = [n[0], n[1]];
            closed = false;
            knots.push(json!({"anchor":current}));
        } else {
            if knots.is_empty() || closed {
                return Err(error("path must start with M; use M after Z"));
            }
            let end = [n[count - 2], n[count - 1]];
            let (out, incoming) = match cmd {
                "Q" => (
                    [current[0] + (n[0] - current[0]) * 2.0 / 3.0, current[1] + (n[1] - current[1]) * 2.0 / 3.0],
                    [end[0] + (n[0] - end[0]) * 2.0 / 3.0, end[1] + (n[1] - end[1]) * 2.0 / 3.0],
                ),
                "C" => ([n[0], n[1]], [n[2], n[3]]),
                _ => (current, end),
            };
            if let Some(last) = knots.last_mut() {
                last["out"] = json!(out);
            } else {
                return Err(error("missing previous knot"));
            }
            knots.push(json!({"anchor":end,"in":incoming}));
            current = end;
        }
        if knots.len() > 4096 {
            return Err(error("subpath exceeds 4096 knots"));
        }
    }
    if !knots.is_empty() {
        subs.push(json!({"knots":knots,"closed":closed}));
    }
    if subs.is_empty() || subs.len() > 256 {
        return Err(error("path needs 1 to 256 subpaths"));
    }
    Ok(json!({"subpaths":subs}))
}

fn draw(s: &mut Session, p: &Value) -> Result<Value> {
    if p.as_object().is_some_and(|o| o.keys().any(|k| !matches!(k.as_str(), "marks" | "defaults" | "ifDocument" | "ifRevision"))) {
        return Err(error("unknown parameter; use marks, defaults, ifDocument or ifRevision"));
    }
    let marks = p.get("marks").and_then(Value::as_array).ok_or_else(|| error("marks must be an array"))?;
    if marks.is_empty() || marks.len() > 256 {
        return Err(error("marks must contain 1 to 256 entries"));
    }
    let defaults = match p.get("defaults") {
        Some(v) => Some(v.as_object().ok_or_else(|| error("defaults must be an object"))?),
        None => None,
    };
    if let Some(defaults) = defaults {
        for (key, value) in defaults {
            if !matches!(key.as_str(), "fill" | "stroke" | "width" | "color" | "size" | "opacity")
                || !(value.is_null() || value.is_number() || value.as_str().is_some_and(|s| s.len() <= 32))
            {
                return Err(error(format!("invalid default `{key}`: defaults accept only scalar fill, stroke, width, color, size, opacity")));
            }
        }
    }
    let mut total_points = 0usize;
    let mut total_path_bytes = 0usize;
    let mut prepared = Vec::new();
    for (index, mark) in marks.iter().enumerate() {
        let m = mark.as_object().ok_or_else(|| error(format!("mark {index} must be an object")))?;
        for key in m.keys() {
            if !matches!(key.as_str(), "d" | "layer" | "fill" | "stroke" | "width" | "name" | "points" | "color" | "size" | "opacity") {
                return Err(error(format!("mark {index}: unsupported field `{key}`")));
            }
        }
        let mut q = defaults.cloned().unwrap_or_default();
        q.extend(m.clone());
        if let Some(id) = q.get("layer") {
            if id.as_u64().is_none() {
                return Err(error(format!("mark {index}: layer must be an unsigned integer ID")));
            }
        }
        let paint = q.contains_key("points");
        if paint {
            let pts = q.get("points").and_then(Value::as_array).ok_or_else(|| error("points must be an array"))?;
            if pts.is_empty() || pts.len() > 10000 {
                return Err(error("points must contain 1 to 10000 entries"));
            }
            total_points += pts.len();
            if total_points > 20000 {
                return Err(error("batch exceeds 20000 total points"));
            }
            if pts.iter().any(|pt| pt.as_array().is_none_or(|a| a.len() < 2 || a.len() > 8 || a.iter().any(|v| v.as_f64().is_none_or(|n| !n.is_finite())))) {
                return Err(error(format!("mark {index}: each point must be an array of 2 to 8 finite numbers")));
            }
            if q.contains_key("d") {
                return Err(error("a mark cannot have both points and d"));
            }
            prepared.push(("paint.stroke", Value::Object(q)));
        } else {
            if let Some(d) = q.remove("d") {
                let d = d.as_str().ok_or_else(|| error("d must be a string"))?;
                total_path_bytes += d.len();
                if total_path_bytes > 262144 {
                    return Err(error("batch exceeds 262144 total path bytes"));
                }
                q.insert("path".into(), path(d)?);
            } else if !q.contains_key("layer") {
                return Err(error("vector mark needs d or layer"));
            }
            if let Some(stroke) = q.remove("stroke") {
                let mut st = serde_json::Map::new();
                if !stroke.is_null() {
                    st.insert("color".into(), stroke);
                    if let Some(w) = q.remove("width") {
                        st.insert("width".into(), w);
                    }
                    q.insert("stroke".into(), Value::Object(st));
                } else {
                    q.insert("stroke".into(), Value::Null);
                }
            } else if let Some(width) = q.remove("width") {
                q.insert("stroke".into(), json!({"width":width}));
            }
            let edit = q.contains_key("layer");
            if !edit {
                q.insert("kind".into(), json!("path"));
            }
            prepared.push((if edit { "shape.edit" } else { "shape.create" }, Value::Object(q)));
        }
    }
    let mut layers = Vec::new();
    for (index, (cmd, q)) in prepared.into_iter().enumerate() {
        let raster_id = if cmd == "paint.stroke" {
            let active = s.active().and_then(|st| st.active_layer).ok_or_else(|| error(format!("mark {index}: no active layer")))?.0;
            if q.get("layer").and_then(Value::as_u64).is_some_and(|id| id != active) {
                return Err(error(format!("mark {index}: raster layer must match active layer {active}")));
            }
            Some(json!(active))
        } else {
            None
        };
        let r = s.execute(cmd, q).map_err(|e| error(format!("mark {index} failed after {index} completed marks: {e}")))?;
        let id = raster_id.or_else(|| r.get("layer").cloned());
        if let Some(id) = id {
            layers.push(id);
        }
    }
    Ok(json!({"layer":layers.last(),"layers":layers,"revision":s.active().map(|st|st.revision)}))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: "agent.draw",
        label: "Agent Draw",
        menu: &[],
        shortcut: None,
        params: r##"{"marks":[{"d":"M x y L x y Q cx cy x y C c1x c1y c2x c2y x y Z","fill":"#rrggbb"|null,"stroke":"#rrggbb"|null,"width":px,"name":str}|{"layer":id,"d":str?,"fill":...,"stroke":...,"width":px?}|{"points":[[x,y,pressure?],...],"color":"#rrggbb","size":px}],"defaults":{"fill":...,"stroke":...,"width":px,"color":...,"size":px,"opacity":0..1}}"##,
        enabled: |s| s.active().map(|_| ()).ok_or_else(|| "no document open".into()),
        run: draw,
        journal: false,
    }]
}
