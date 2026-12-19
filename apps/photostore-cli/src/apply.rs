use super::{Args, R};
use photostore_automation::Headless;
use photostore_io::ExportOptions;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const LIMIT: u64 = 4 * 1024 * 1024;
const STEPS: usize = 1000;

fn resolve(v: &mut Value, names: &HashMap<String, Value>, expanded: &mut usize) -> R {
    if let Value::Object(m) = v {
        if m.len() == 1 && m.contains_key("$ref") {
            let path = m.get("$ref").and_then(Value::as_str).ok_or("$ref must be a string")?;
            let mut parts = path.split('.');
            let name = parts.next().ok_or("empty reference")?;
            let mut result = names.get(name).ok_or_else(|| format!("missing reference `{path}`"))?;
            for key in parts {
                result = (if result.is_array() { key.parse::<usize>().ok().and_then(|index| result.get(index)) } else { result.get(key) })
                    .ok_or_else(|| format!("missing reference `{path}`"))?;
            }
            let size = serde_json::to_vec(result).map_err(|e| e.to_string())?.len();
            *expanded = expanded.checked_add(size).ok_or("reference expansion too large")?;
            if *expanded > 8 * 1024 * 1024 {
                return Err("reference expansion exceeds 8 MiB".into());
            }
            *v = result.clone();
        } else {
            for item in m.values_mut() {
                resolve(item, names, expanded)?;
            }
        }
    } else if let Value::Array(items) = v {
        for item in items {
            resolve(item, names, expanded)?;
        }
    }
    Ok(())
}

fn identity(path: &Path) -> Result<PathBuf, String> {
    if path.exists() {
        return std::fs::canonicalize(path).map_err(|e| e.to_string());
    }
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let parent = std::fs::canonicalize(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    Ok(parent.join(path.file_name().ok_or("invalid output path")?))
}

pub(super) fn run(a: &Args, out: &mut dyn Write, err: &mut dyn Write) -> R {
    let plan = a.get("--plan").ok_or("apply needs --plan <file|->")?;
    let mut bytes = Vec::new();
    if plan == "-" {
        std::io::stdin().take(LIMIT + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    } else {
        std::fs::File::open(plan).map_err(|e| format!("{plan}: {e}"))?.take(LIMIT + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    }
    if bytes.len() as u64 > LIMIT {
        return Err("plan exceeds 4 MiB".into());
    }
    let text = std::str::from_utf8(&bytes).map_err(|e| format!("plan is not UTF-8: {e}"))?;
    let steps: Vec<Value> = if text.trim_start().starts_with('[') {
        serde_json::from_str(text).map_err(|e| format!("plan JSON: {e}"))?
    } else {
        text.lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .map(|(i, l)| serde_json::from_str(l).map_err(|e| format!("plan line {}: {e}", i + 1)))
            .collect::<Result<_, _>>()?
    };
    if steps.is_empty() {
        return Err("plan must contain at least one step".into());
    }
    if steps.len() > STEPS {
        return Err("plan exceeds 1000 steps".into());
    }
    let input = match (a.positional.as_slice(), a.get("--new")) {
        ([file], None) => Some(file.as_str()),
        ([], Some(_)) => None,
        _ => return Err("apply needs exactly one of <file> or --new <json>".into()),
    };
    let max: u32 = a.get("--max-side").unwrap_or("1024").parse().map_err(|_| "bad --max-side")?;
    if !(1..=4096).contains(&max) {
        return Err("--max-side must be 1..4096".into());
    }
    let mut protected = Vec::new();
    if let Some(p) = input {
        protected.push(identity(Path::new(p))?);
    }
    if plan != "-" {
        protected.push(identity(Path::new(plan))?);
    }
    for p in [a.get("--out"), a.get("--preview")].into_iter().flatten() {
        let path = Path::new(p);
        let id = identity(path)?;
        if protected.contains(&id) {
            return Err(format!("output {p} collides with an input or another output"));
        }
        if std::fs::symlink_metadata(path).is_ok() && !a.has("--overwrite") {
            return Err(format!("output {p} exists; pass --overwrite to replace it"));
        }
        protected.push(id);
    }
    if let Some(p) = a.get("--preview") {
        if !p.to_ascii_lowercase().ends_with(".png") {
            return Err("--preview must be a PNG path".into());
        }
    }
    let mut h = Headless::trusted_local();
    if let Some(file) = input {
        let opened = h.open(Path::new(file)).map_err(|e| e.to_string())?;
        let warnings: Vec<String> = serde_json::from_value(opened["warnings"].clone()).unwrap_or_default();
        super::warn_all(err, &warnings);
    } else {
        let p = serde_json::from_str(a.get("--new").ok_or("missing --new")?).map_err(|e| format!("bad --new JSON: {e}"))?;
        h.command_run("file.new", p).map_err(|e| format!("--new: {e}"))?;
    }
    let mut names = HashMap::new();
    let mut retained = 0usize;
    for (i, step) in steps.iter().enumerate() {
        let obj = step.as_object().ok_or_else(|| format!("step {} must be an object", i + 1))?;
        if obj.keys().any(|k| !matches!(k.as_str(), "id" | "params" | "as")) {
            return Err(format!("step {} has unknown fields", i + 1));
        }
        let id = obj.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(|| format!("step {} needs an id", i + 1))?;
        let name = match obj.get("as") {
            Some(v) => Some(v.as_str().filter(|s| !s.is_empty() && !s.contains('.')).ok_or_else(|| format!("step {} has invalid as name", i + 1))?),
            None => None,
        };
        if name.is_some_and(|n| names.contains_key(n)) {
            return Err(format!("step {}: duplicate result name", i + 1));
        }
        let mut params = obj.get("params").cloned().unwrap_or_else(|| json!({}));
        resolve(&mut params, &names, &mut 0).map_err(|e| format!("step {} `{id}`: {e}", i + 1))?;
        let result = h.command_run(id, params).map_err(|e| format!("step {} `{id}`: {e}", i + 1))?;
        if serde_json::to_vec(&result).map_err(|e| e.to_string())?.len() > LIMIT as usize {
            return Err(format!("step {} result exceeds 4 MiB", i + 1));
        }
        if a.has("--verbose") {
            super::print_json(out, &json!({"step": i + 1, "id": id, "result": result}), true)?;
        }
        if let Some(n) = name {
            retained = retained.checked_add(serde_json::to_vec(&result).map_err(|e| e.to_string())?.len()).ok_or("retained results too large")?;
            if retained > 8 * 1024 * 1024 {
                return Err("retained results exceed 8 MiB".into());
            }
            names.insert(n.to_string(), result);
        }
    }
    // Recheck after commands, which may themselves create or replace paths.
    let mut occupied = Vec::new();
    if let Some(p) = input {
        occupied.push(identity(Path::new(p))?);
    }
    if plan != "-" {
        occupied.push(identity(Path::new(plan))?);
    }
    for p in [a.get("--out"), a.get("--preview")].into_iter().flatten() {
        let path = Path::new(p);
        let meta = std::fs::symlink_metadata(path);
        if meta.as_ref().is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(format!("output {p} is a symbolic link"));
        }
        let id = identity(path)?;
        if occupied.contains(&id) {
            return Err(format!("output {p} collides with an input or another output"));
        }
        if meta.is_ok() && !a.has("--overwrite") {
            return Err(format!("output {p} exists; pass --overwrite to replace it"));
        }
        occupied.push(id);
    }
    if let Some(p) = a.get("--preview") {
        let png = h.render_png(None, max).map_err(|e| e.to_string())?;
        publish(p, &png, a.has("--overwrite"))?;
    }
    if let Some(p) = a.get("--out") {
        let doc = &h.session.active().ok_or("no document to save")?.doc;
        let (data, warnings) = photostore_automation::files::save_bytes(doc, p, None, &ExportOptions::default()).map_err(|e| e.to_string())?;
        publish(p, &data, a.has("--overwrite"))?;
        super::warn_all(err, &warnings);
    }
    super::print_json(out, &json!({"steps": steps.len(), "out": a.get("--out"), "preview": a.get("--preview")}), true)
}

// Write complete bytes first. Linking the staged file never replaces a destination
// created after the preflight check, even if another plan is finishing concurrently.
fn publish(name: &str, data: &[u8], overwrite: bool) -> R {
    let path = Path::new(name);
    if overwrite {
        return photostore_format::atomic_write(path, data).map_err(|e| format!("{name}: {e}"));
    }
    let staged = path.with_file_name(photostore_format::atomic::temp_name("agent-output"));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&staged).map_err(|e| format!("{name}: {e}"))?;
    let result = file.write_all(data).and_then(|()| photostore_format::atomic::sync_file(&file));
    drop(file);
    let result = result.and_then(|()| std::fs::hard_link(&staged, path));
    let _ = std::fs::remove_file(staged);
    result.map_err(|e| format!("{name}: could not publish without replacing existing files: {e}"))
}
