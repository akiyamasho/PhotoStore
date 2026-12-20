//! Native export of the document's action recording.
//!
//! Selection is intentionally deterministic and clean-room: the 30-second mode keeps the first
//! and last frame, then ranks action transitions with an early timeline bias.  Captured image
//! bytes are not treated as a visual-change signal because compressed-byte differences are not
//! visual evidence.  This is an approximation of the publicly documented behaviour, not a claim
//! about Procreate's private implementation.

use std::sync::Arc;

use photostore_doc::{RecordingFrame, RecordingQuality};
use photostore_codecs::{DecodeOptions, Format, Limits};
use photostore_raster::Rgba8Image;
use serde_json::{json, Value};

use crate::{EngineError, Result, Session};

const FPS: u32 = 30;
const HOLD: usize = 2 * FPS as usize;
const DISSOLVE: usize = FPS as usize / 2;
const INTRO: usize = HOLD + DISSOLVE;
const SHORT_REPLAY: usize = 30 * FPS as usize - INTRO;
const SAMPLE_BINS: usize = 16;

fn bad(message: impl Into<String>) -> EngineError { EngineError::Other(message.into()) }

fn recording_allocation_limit(width: u32, height: u32) -> Result<usize> {
    let pixels = u64::from(width).checked_mul(u64::from(height))
        .ok_or_else(|| bad("recording dimensions overflow addressable memory"))?;
    usize::try_from(pixels.checked_mul(8).and_then(|bytes| bytes.checked_add(1 << 20))
        .ok_or_else(|| bad("recording codec allocation estimate overflowed"))?)
        .map_err(|_| bad("recording codec allocation exceeds addressable memory"))
}

fn selected_indices(frames: &[RecordingFrame], mode: &str) -> Result<Vec<usize>> {
    if frames.is_empty() { return Err(bad("the active document has no recorded frames")); }
    if mode == "full" { return Ok((0..frames.len()).collect()); }
    if mode != "30seconds" { return Err(bad("recording export mode must be `full` or `30seconds`")); }
    if frames.len() <= SHORT_REPLAY { return Ok((0..frames.len()).collect()); }
    let last = frames.len() - 1;
    let mut scored: Vec<(f64, usize)> = (1..last).map(|i| {
        let change = f64::from((frames[i - 1].action != frames[i].action) as u8);
        let early = 1.0 - i as f64 / last as f64;
        (change * 0.75 + early * 0.25, i)
    }).collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut out = Vec::with_capacity(SHORT_REPLAY);
    out.push(0);
    let mut used = vec![false; frames.len()];
    used[0] = true;
    used[last] = true;
    for bin in 0..SAMPLE_BINS {
        let start = 1 + ((last - 1) * bin) / SAMPLE_BINS;
        let end = 1 + ((last - 1) * (bin + 1)) / SAMPLE_BINS;
        if let Some((_, index)) = scored.iter().find(|(_, i)| *i >= start && *i < end && !used[*i]) {
            used[*index] = true;
            out.push(*index);
        }
    }
    let remaining = SHORT_REPLAY.saturating_sub(2 + out.len().saturating_sub(1));
    out.extend(scored.into_iter().filter(|(_, i)| !used[*i]).take(remaining).map(|(_, i)| i));
    out.push(last);
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

fn decode_frame(frame: &RecordingFrame, dimensions: (u32, u32)) -> Result<Rgba8Image> {
    let max_alloc = recording_allocation_limit(dimensions.0, dimensions.1)?;
    if frame.image.len() > max_alloc { return Err(bad("recording frame exceeds its geometry-based codec bound")); }
    let format = photostore_codecs::detect(frame.image.as_slice()).ok_or_else(|| bad("recorded frame is not a recognized image"))?;
    if !matches!(format, Format::Png | Format::Jpeg) { return Err(bad("recorded frame must be PNG or JPEG")); }
    let (width, height) = dimensions;
    let options = DecodeOptions { limits: Limits { max_width: width, max_height: height, max_pixels: u64::from(width) * u64::from(height), max_alloc: max_alloc as u64 }, keep_orientation: false };
    let image = photostore_codecs::decode_with(frame.image.as_slice(), &options).map_err(|e| bad(format!("could not decode recorded frame: {e}")))?;
    if image.dimensions() != dimensions { return Err(bad(format!("recorded frame dimensions are {}x{}, expected {}x{}", image.width(), image.height(), width, height))); }
    let pixels = image.to_rgba8();
    if pixels.len() != width as usize * height as usize * 4 { return Err(bad("decoded recording frame has an invalid RGBA8 buffer")); }
    Ok(Rgba8Image { width, height, pixels })
}

/// Export the active document's captured actions. Parameters are `{path, mode?, overwrite?}`.
pub(crate) fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let path = p.get("path").and_then(Value::as_str).filter(|v| !v.trim().is_empty()).map(str::to_owned).ok_or_else(|| bad("recording export requires a non-empty `path`"))?;
    let mode = match p.get("mode") {
        Some(value) => value.as_str().ok_or_else(|| bad("recording export `mode` must be a string"))?.to_owned(),
        None => "full".to_owned(),
    };
    if mode != "full" && mode != "30seconds" { return Err(bad("recording export mode must be `full` or `30seconds`")); }
    let overwrite = match p.get("overwrite") {
        Some(value) => value.as_bool().ok_or_else(|| bad("recording export `overwrite` must be a boolean"))?,
        None => false,
    };
    let active = s.active().ok_or(EngineError::NoDocument)?;
    let doc_id = active.doc.id;
    let recording = active.doc.recording.clone().ok_or_else(|| bad("the active document has no action recording"))?;
    // Pin the visible state at invocation, even if recording was paused before the last edit.
    let snapshot = Arc::clone(&active.doc);
    let resolution = recording.settings.resolution;
    let dimensions = resolution.dimensions();
    let quality = recording.settings.quality;
    let hevc = recording.settings.hevc;
    let frames = Arc::clone(&recording.frames);
    let output = path.clone();
    let mode_for_result = mode.clone();
    let count = INTRO + if mode == "full" { frames.len() } else { frames.len().min(SHORT_REPLAY) };
    let cfg = crate::media_backend::RecordingWriterConfig { width: dimensions.0, height: dimensions.1, fps: crate::media_backend::Rational::new(FPS, 1), quality, hevc, overwrite, duration_frames: count as u64 };
    crate::jobs::run(s, "Export Action Recording", false, move |ctx| {
        let indices = selected_indices(frames.as_slice(), &mode_for_result)?;
        let count = INTRO + indices.len();
        if count as u64 != cfg.duration_frames { return Err(EngineError::Other("recording frame selection changed while export started".into())); }
        ctx.check()?;
        // Reuse capture framing and privacy rules. No document or replay changes.
        let cover = crate::recording::fit_image(&snapshot, resolution);
        drop(snapshot);
        ctx.check()?;
        let first = decode_frame(&frames[0], dimensions)?;
        let mut progress = |done: u64, total: Option<u64>| { ctx.progress(done as f32 / total.unwrap_or(1) as f32, "Encoding action recording"); !ctx.cancelled() };
        crate::media_backend::write_recording_from_frames(&output, &cfg, |i| {
            ctx.check().map_err(|e| crate::media_backend::MediaBackendError::Process(e.to_string()))?;
            let i = i as usize;
            if i < HOLD { return Ok(cover.clone()); }
            if i < INTRO {
                // Interior samples only. Replay supplies the unmixed first action.
                let weight = (i - HOLD + 1) as u16;
                let scale = (DISSOLVE + 1) as u16;
                let mut image = cover.clone();
                for (dst, &src) in image.pixels.iter_mut().zip(&first.pixels) {
                    let sum = u16::from(*dst) * (scale - weight) + u16::from(src) * weight;
                    *dst = ((sum + scale / 2) / scale) as u8;
                }
                return Ok(image);
            }
            if i == INTRO { return Ok(first.clone()); }
            let frame_index = indices.get(i - INTRO).copied().ok_or_else(|| crate::media_backend::MediaBackendError::InvalidInput("recording frame index out of range".into()))?;
            decode_frame(&frames[frame_index], dimensions).map_err(|e| crate::media_backend::MediaBackendError::Process(e.to_string()))
        }, Some(&mut progress)).map_err(|e| EngineError::Other(format!("recording export: {e}")))?;
        Ok(json!({"path": output, "document": doc_id, "frames": count, "mode": mode_for_result, "resolution": {"width": dimensions.0, "height": dimensions.1}, "quality": quality_name(quality), "hevc": hevc}))
    }, move |_s, value: Value| Ok(value))
}

fn quality_name(q: RecordingQuality) -> &'static str {
    match q { RecordingQuality::Low => "low", RecordingQuality::Good => "good", RecordingQuality::Studio => "studio", RecordingQuality::Lossless => "lossless" }
}

