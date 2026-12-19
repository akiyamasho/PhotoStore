//! Document ⇄ manifest conversion. Binary data is routed through a
//! [`Sink`] (save) or [`Fetch`] (load) keyed by BLAKE3 hash.

use std::sync::Arc;

use photostore_color::{PixelFormat, SampleType};
use photostore_doc::{
    AlphaChannel, CompAppearance, CompLayerState, DocId, Document, Effects, FillCache, Group, Layer, LayerComp, LayerContent, LayerId, LayerMask, Metadata,
    NamedPath, Pattern, Recording, RecordingFrame, ShapeLayer, SmartContentsId, SmartObject, SmartSource, TextLayer,
};
use photostore_geom::{TILE_SIZE, TileCoord};
use photostore_raster::{Surface, Tile, decode_pixel, encode_pixel};

use crate::manifest::*;
use crate::{FormatError, Result};

/// Deepest group nesting a bundle may hold — the one nesting limit every consumer of the layer
/// tree shares; see [`photostore_doc::MAX_GROUP_DEPTH`].
pub use photostore_doc::MAX_GROUP_DEPTH;

fn validate_opacity_animation(a: &photostore_doc::OpacityAnimation) -> Result<()> {
    a.validate().map_err(FormatError::corrupt)
}

fn validate_position_animation(a: &photostore_doc::PositionAnimation) -> Result<()> {
    a.validate().map_err(FormatError::corrupt)
}
fn validate_transform_animation(a: &photostore_doc::TransformAnimation) -> Result<()> {
    a.validate().map_err(FormatError::corrupt)
}

fn validate_video_translation(v: (i32, i32)) -> Result<()> {
    if !(-photostore_doc::MAX_POSITION_COORDINATE..=photostore_doc::MAX_POSITION_COORDINATE).contains(&v.0)
        || !(-photostore_doc::MAX_POSITION_COORDINATE..=photostore_doc::MAX_POSITION_COORDINATE).contains(&v.1)
    {
        return Err(FormatError::corrupt("video translation must be between -1000000 and 1000000"));
    }
    Ok(())
}

fn validate_video_keyframes(keys: &[photostore_doc::VideoKeyframe]) -> Result<()> {
    if keys.len() > photostore_doc::MAX_POSITION_ANIMATION_KEYS {
        return Err(FormatError::LimitExceeded("video keyframe track exceeds 100000 keyframes".into()));
    }
    for key in keys {
        if key.frame > photostore_doc::MAX_POSITION_ANIMATION_FRAME
            || !key.x.is_finite()
            || !key.y.is_finite()
            || key.x.abs() > photostore_doc::MAX_POSITION_COORDINATE as f32
            || key.y.abs() > photostore_doc::MAX_POSITION_COORDINATE as f32
        {
            return Err(FormatError::corrupt("video keyframe position is invalid"));
        }
    }
    Ok(())
}

pub(crate) fn validate_timeline_positions(timeline: Option<&photostore_doc::Timeline>) -> Result<()> {
    let Some(timeline) = timeline else { return Ok(()) };
    const MAX_TIMELINE_ENTRIES: usize = 100_000;
    if timeline.duration == 0 || timeline.duration > 1_000_000 || timeline.layer_ranges.len() > MAX_TIMELINE_ENTRIES {
        return Err(FormatError::LimitExceeded("timeline duration or clip range count exceeds the supported limit".into()));
    }
    if timeline.rational_rate.is_some_and(|rate| !rate.valid()) {
        return Err(FormatError::corrupt("timeline rational frame rate is invalid"));
    }
    if timeline.frame_states.iter().chain(timeline.property_frames.iter()).flatten()
        .any(|state| state.smart_transform.is_some_and(|matrix| matrix.iter().any(|value| !value.is_finite())))
    {
        return Err(FormatError::corrupt("timeline Smart Object transform snapshots must contain only finite matrix values"));
    }
    let mut range_layers = std::collections::HashSet::new();
    let mut total_speed_points = 0usize;
    for range in &timeline.layer_ranges {
        if !range_layers.insert(range.layer) || range.start >= range.end || range.end > 1_000_000 {
            return Err(FormatError::corrupt("timeline clip ranges must have unique layer ids and valid bounded start/end frames"));
        }
        if let Some(playback) = &range.playback {
            if !playback.source_in_seconds.is_finite()
                || playback.source_in_seconds < 0.0
                || !playback.speed.is_finite()
                || !(0.01..=100.0).contains(&playback.speed)
            {
                return Err(FormatError::corrupt("timeline clip playback source-in and speed are invalid"));
            }
            playback.validate_speed_curve().map_err(FormatError::corrupt)?;
            total_speed_points = total_speed_points.saturating_add(playback.speed_curve.len());
            if playback.speed_curve_offset_frames.saturating_add(range.end - range.start) > 1_000_000
                || playback.speed_curve.iter().any(|point| point.frame > 1_000_000)
            {
                return Err(FormatError::corrupt("timeline speed curve exceeds the supported clip-local frame range"));
            }
        }
    }
    if total_speed_points > 1_000_000 {
        return Err(FormatError::LimitExceeded("timeline speed curves exceed one million total points".into()));
    }
    if timeline.audio_tracks.len() > 64 {
        return Err(FormatError::LimitExceeded("timeline contains more than 64 audio tracks".into()));
    }
    let mut audio_track_ids = std::collections::HashSet::new();
    let mut audio_clip_ids = std::collections::HashSet::new();
    let mut audio_count = 0usize;
    for track in &timeline.audio_tracks {
        if track.id == 0 || !audio_track_ids.insert(track.id) || track.name.trim().is_empty() || track.name.len() > 128 {
            return Err(FormatError::corrupt("audio track metadata is invalid"));
        }
        audio_count = audio_count.saturating_add(track.clips.len());
        for clip in &track.clips {
            if clip.id == 0
                || !audio_clip_ids.insert(clip.id)
                || clip.path.is_empty()
                || clip.name.len() > 256
                || ![
                    clip.start_seconds,
                    clip.trim_in_seconds,
                    clip.duration_seconds,
                    clip.source_duration_seconds,
                    clip.speed,
                    clip.volume,
                    clip.fade_in_seconds,
                    clip.fade_out_seconds,
                    clip.envelope_offset_seconds,
                ]
                .iter()
                .all(|v| v.is_finite())
                || clip.start_seconds < 0.0
                || clip.trim_in_seconds < 0.0
                || clip.duration_seconds <= 0.0
                || clip.source_duration_seconds <= 0.0
                || !(0.01..=100.0).contains(&clip.speed)
                || !(0.0..=4.0).contains(&clip.volume)
                || clip.fade_in_seconds < 0.0
                || clip.fade_out_seconds < 0.0
                || clip.trim_in_seconds + clip.duration_seconds * clip.speed > clip.source_duration_seconds + 1e-9
            {
                return Err(FormatError::corrupt("audio clip source or timing metadata is invalid"));
            }
            if clip
                .envelope_duration_seconds
                .is_some_and(|duration| !duration.is_finite() || duration <= 0.0 || clip.envelope_offset_seconds + clip.duration_seconds > duration + 1e-9)
            {
                return Err(FormatError::corrupt("audio clip envelope metadata is invalid"));
            }
            if (!clip.speed_curve.is_empty() && (clip.speed_curve.len() < 2 || clip.speed_curve[0].frame != 0))
                || clip.speed_curve.len() > 256
                || clip.speed_curve.windows(2).any(|pair| pair[0].frame >= pair[1].frame)
                || clip.speed_curve.iter().any(|point| !point.speed.is_finite() || !(0.01..=100.0).contains(&point.speed) || point.frame > 1_000_000)
            {
                return Err(FormatError::corrupt("audio clip speed curve is invalid"));
            }
            total_speed_points = total_speed_points.saturating_add(clip.speed_curve.len());
            if clip.speed_curve_offset_frames.saturating_add((clip.duration_seconds * f64::from(timeline.fps.max(0.001))).ceil() as usize) > 1_000_000 {
                return Err(FormatError::corrupt("audio speed curve exceeds the supported clip-local frame range"));
            }
        }
    }
    if audio_count > 4096 {
        return Err(FormatError::LimitExceeded("timeline contains more than 4096 audio clips".into()));
    }
    if total_speed_points > 1_000_000 {
        return Err(FormatError::LimitExceeded("timeline speed curves exceed one million total points".into()));
    }
    if timeline.visual_tracks.len() > 4096 {
        return Err(FormatError::LimitExceeded("timeline contains more than 4096 visual tracks".into()));
    }
    let mut track_ids = std::collections::HashSet::new();
    let mut track_orders = std::collections::HashSet::new();
    let mut members = std::collections::HashSet::new();
    for track in &timeline.visual_tracks {
        if track.id == 0
            || !track_ids.insert(track.id)
            || !track_orders.insert(track.order)
            || track.name.trim().is_empty()
            || track.name.len() > 128
            || track.layers.len() > MAX_TIMELINE_ENTRIES
        {
            return Err(FormatError::corrupt("visual track metadata has duplicate ids/orders or invalid name/member counts"));
        }
        for layer in &track.layers {
            if !range_layers.contains(layer) || !members.insert(*layer) {
                return Err(FormatError::corrupt("visual track membership must reference a unique timeline clip layer"));
            }
        }
    }
    if timeline.visual_tracks.iter().filter(|track| track.kind == photostore_doc::VisualTrackKind::Main).count() > 1 {
        return Err(FormatError::corrupt("timeline may contain only one Main visual track"));
    }
    if timeline.markers.len() > MAX_TIMELINE_ENTRIES {
        return Err(FormatError::LimitExceeded("timeline contains more than 100000 markers".into()));
    }
    let mut marker_ids = std::collections::HashSet::new();
    for marker in &timeline.markers {
        if marker.id == 0 || !marker_ids.insert(marker.id) || marker.frame >= timeline.duration || marker.label.len() > 256 {
            return Err(FormatError::corrupt("timeline marker id, frame, or label is invalid"));
        }
    }
    if timeline.work_start >= timeline.work_end || timeline.work_end > timeline.duration {
        return Err(FormatError::corrupt("timeline work area must be a nonempty range inside the timeline"));
    }
    for rows in [&timeline.frame_states, &timeline.property_frames] {
        if rows.len() > photostore_doc::MAX_POSITION_ANIMATION_FRAME + 1 {
            return Err(FormatError::LimitExceeded("timeline position snapshots exceed frame 999999".into()));
        }
        for row in rows.iter() {
            for state in row {
                if let Some(value) = state.video_position {
                    validate_video_translation(value)?;
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_document_media_assets(document: &Document) -> Result<()> {
    if document.media_assets.len() > 4096 {
        return Err(FormatError::LimitExceeded("document contains more than 4096 external media sources".into()));
    }
    let mut assets = std::collections::HashMap::new();
    for asset in &document.media_assets {
        if asset.id.0 == 0 || asset.revision == 0 || asset.path.is_empty() || assets.insert(asset.id, asset).is_some() {
            return Err(FormatError::corrupt("external media source identity or path is invalid"));
        }
        if let Some(metadata) = &asset.metadata {
            if metadata.video.as_ref().is_some_and(|video| {
                video.width == 0 || video.height == 0 || video.width > 16_384 || video.height > 16_384
                    || !video.frame_rate.valid() || !video.duration_seconds.is_finite() || video.duration_seconds < 0.0
                    || video.frame_count.is_some_and(|count| count == 0 || count > 1_000_000)
                    || video.time_base.is_some_and(|base| !base.positive())
            }) || metadata.audio.as_ref().is_some_and(|audio| {
                audio.channels == 0 || audio.channels > 64 || audio.sample_rate == 0 || audio.sample_rate > 768_000
                    || !audio.duration_seconds.is_finite() || audio.duration_seconds < 0.0
            }) {
                return Err(FormatError::corrupt("external media source stream metadata is invalid"));
            }
        }
    }
    fn ref_matches(assets: &std::collections::HashMap<photostore_doc::MediaAssetId, &photostore_doc::MediaAsset>, id: Option<photostore_doc::MediaAssetId>, path: &str) -> bool {
        id.is_none_or(|id| assets.get(&id).is_some_and(|asset| asset.path == path))
    }
    fn check_layers(layers: &[Layer], assets: &std::collections::HashMap<photostore_doc::MediaAssetId, &photostore_doc::MediaAsset>) -> Result<()> {
        for layer in layers {
            if let Some(video) = &layer.video
                && let photostore_doc::VideoSource::File { path } = &video.source
                && !ref_matches(assets, video.asset_id, path)
            {
                return Err(FormatError::corrupt("video layer references a missing or mismatched media source"));
            }
            if let photostore_doc::LayerContent::Smart(smart) = &layer.content
                && let photostore_doc::SmartSource::Linked { path } = &smart.source
                && !ref_matches(assets, smart.asset_id, path)
            {
                return Err(FormatError::corrupt("linked Smart Object references a missing or mismatched media source"));
            }
            if let Some(children) = layer.children() { check_layers(children, assets)?; }
        }
        Ok(())
    }
    check_layers(&document.layers, &assets)?;
    if let Some(timeline) = &document.timeline {
        if timeline.audio_tracks.iter().flat_map(|track| &track.clips).any(|clip| !ref_matches(&assets, clip.asset_id, &clip.path)) {
            return Err(FormatError::corrupt("audio clip references a missing or mismatched media source"));
        }
    }
    Ok(())
}

fn validate_timeline_layer_ids(timeline: Option<&photostore_doc::Timeline>, ids: &std::collections::HashSet<u64>) -> Result<()> {
    let Some(timeline) = timeline else { return Ok(()) };
    if timeline.layer_ranges.iter().any(|range| !ids.contains(&range.layer.0)) {
        return Err(FormatError::corrupt("timeline clip range references a missing layer"));
    }
    Ok(())
}

pub(crate) fn validate_timeline_manifest_layer_refs(timeline: Option<&photostore_doc::Timeline>, layers: &[LayerM]) -> Result<()> {
    fn collect(layers: &[LayerM], ids: &mut std::collections::HashSet<u64>) {
        for layer in layers {
            ids.insert(layer.id);
            if let ContentM::Group { children, .. } = &layer.content {
                collect(children, ids);
            }
        }
    }
    let mut ids = std::collections::HashSet::new();
    collect(layers, &mut ids);
    validate_timeline_layer_ids(timeline, &ids)
}

pub(crate) fn validate_timeline_document_layer_refs(timeline: Option<&photostore_doc::Timeline>, layers: &[Layer]) -> Result<()> {
    fn collect(layers: &[Layer], ids: &mut std::collections::HashSet<u64>) {
        for layer in layers {
            ids.insert(layer.id.0);
            if let Some(children) = layer.children() {
                collect(children, ids);
            }
        }
    }
    let mut ids = std::collections::HashSet::new();
    collect(layers, &mut ids);
    validate_timeline_layer_ids(timeline, &ids)
}

fn validate_position_layers(layers: &[LayerM]) -> Result<()> {
    fn visit(layers: &[LayerM], tracks: &mut usize, keys: &mut usize) -> Result<()> {
        for layer in layers {
            if let Some(video) = &layer.video {
                validate_video_translation(video.base_translation)?;
                validate_video_translation(video.applied_translation)?;
                validate_video_keyframes(&video.keyframes)?;
                validate_video_placement(video.placement, video.frames.first())?;
            }
            if let Some(animation) = &layer.position_animation {
                *tracks = tracks.saturating_add(1);
                *keys = keys.saturating_add(animation.keys.len());
                if *tracks > photostore_doc::MAX_POSITION_ANIMATION_TRACKS {
                    return Err(FormatError::LimitExceeded(format!(
                        "document contains more than {} position animation tracks",
                        photostore_doc::MAX_POSITION_ANIMATION_TRACKS
                    )));
                }
                if *keys > photostore_doc::MAX_POSITION_ANIMATION_KEYS {
                    return Err(FormatError::LimitExceeded(format!(
                        "document contains more than {} position animation keyframes",
                        photostore_doc::MAX_POSITION_ANIMATION_KEYS
                    )));
                }
                validate_position_animation(animation)?;
            }
            if let Some(animation) = &layer.transform_animation {
                animation.validate().map_err(FormatError::corrupt)?;
            }
            if let ContentM::Group { children, .. } = &layer.content {
                visit(children, tracks, keys)?;
            }
        }
        Ok(())
    }
    visit(layers, &mut 0, &mut 0)
}

fn validate_video_placement(m: [f64; 9], source: Option<&SurfaceM>) -> Result<()> {
    if m.iter().any(|v| !v.is_finite()) {
        return Err(FormatError::corrupt("video placement contains a non-finite value"));
    }
    let det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6]) + m[2] * (m[3] * m[7] - m[4] * m[6]);
    if !det.is_finite() || det.abs() < 1e-12 {
        return Err(FormatError::corrupt("video placement is not invertible"));
    }
    if m == [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] {
        return Ok(());
    }
    if let Some(source) = source.filter(|surface| !surface.tiles.is_empty()) {
        let min_tx = source.tiles.iter().map(|tile| tile.tx).min().unwrap_or(0);
        let max_tx = source.tiles.iter().map(|tile| tile.tx).max().unwrap_or(0);
        let min_ty = source.tiles.iter().map(|tile| tile.ty).min().unwrap_or(0);
        let max_ty = source.tiles.iter().map(|tile| tile.ty).max().unwrap_or(0);
        let tile = f64::from(TILE_SIZE);
        let (x0, y0, x1, y1) = (f64::from(min_tx) * tile, f64::from(min_ty) * tile, (f64::from(max_tx) + 1.0) * tile, (f64::from(max_ty) + 1.0) * tile);
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let denominators: Vec<_> = corners.iter().map(|(x, y)| m[6] * x + m[7] * y + m[8]).collect();
        if denominators.iter().any(|w| !w.is_finite() || w.abs() < 1e-9)
            || denominators.iter().any(|w| w.is_sign_positive() != denominators[0].is_sign_positive())
        {
            return Err(FormatError::corrupt("video placement crosses a projective horizon"));
        }
        let mapped: Vec<_> = corners
            .iter()
            .map(|(x, y)| {
                let w = m[6] * x + m[7] * y + m[8];
                ((m[0] * x + m[1] * y + m[2]) / w, (m[3] * x + m[4] * y + m[5]) / w)
            })
            .collect();
        let min_x = mapped.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
        let max_x = mapped.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
        let min_y = mapped.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let max_y = mapped.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        if mapped.iter().any(|p| !p.0.is_finite() || !p.1.is_finite() || p.0.abs() > 1_000_000.0 || p.1.abs() > 1_000_000.0)
            || (max_x - min_x).ceil() * (max_y - min_y).ceil() > (64u64 << 20) as f64
        {
            return Err(FormatError::corrupt("video placement exceeds the supported transform footprint"));
        }
    }
    Ok(())
}

fn validate_transform_totals_manifest(layers: &[LayerM]) -> Result<()> {
    fn visit(layers: &[LayerM], tracks: &mut usize, keys: &mut usize) -> Result<()> {
        for layer in layers {
            if let Some(a) = &layer.transform_animation {
                *tracks = tracks.saturating_add(1);
                *keys = keys.saturating_add(a.keys.len());
                if *tracks > photostore_doc::MAX_POSITION_ANIMATION_TRACKS || *keys > photostore_doc::MAX_TRANSFORM_ANIMATION_KEYS {
                    return Err(FormatError::LimitExceeded("document transform animation limits exceeded".into()));
                }
                validate_transform_animation(a)?;
            }
            if let ContentM::Group { children, .. } = &layer.content {
                visit(children, tracks, keys)?;
            }
        }
        Ok(())
    }
    visit(layers, &mut 0, &mut 0)
}

fn validate_transform_totals_document(layers: &[Layer]) -> Result<()> {
    fn visit(layers: &[Layer], tracks: &mut usize, keys: &mut usize) -> Result<()> {
        for layer in layers {
            if let Some(a) = &layer.transform_animation {
                *tracks = tracks.saturating_add(1);
                *keys = keys.saturating_add(a.keys.len());
                if *tracks > photostore_doc::MAX_POSITION_ANIMATION_TRACKS || *keys > photostore_doc::MAX_TRANSFORM_ANIMATION_KEYS {
                    return Err(FormatError::LimitExceeded("document transform animation limits exceeded".into()));
                }
                validate_transform_animation(a)?;
            }
            if let LayerContent::Group(g) = &layer.content {
                visit(&g.children, tracks, keys)?;
            }
        }
        Ok(())
    }
    visit(layers, &mut 0, &mut 0)
}

pub(crate) fn validate_opacity_manifest_layers(layers: &[LayerM]) -> Result<()> {
    fn visit(layers: &[LayerM], tracks: &mut usize, keys: &mut usize) -> Result<()> {
        for layer in layers {
            if let Some(animation) = &layer.opacity_animation {
                *tracks = tracks.saturating_add(1);
                *keys = keys.saturating_add(animation.keys.len());
                if *tracks > photostore_doc::MAX_OPACITY_ANIMATION_TRACKS {
                    return Err(FormatError::LimitExceeded(format!(
                        "document contains more than {} opacity animation tracks",
                        photostore_doc::MAX_OPACITY_ANIMATION_TRACKS
                    )));
                }
                if *keys > photostore_doc::MAX_OPACITY_ANIMATION_KEYS {
                    return Err(FormatError::LimitExceeded(format!(
                        "document contains more than {} opacity animation keyframes",
                        photostore_doc::MAX_OPACITY_ANIMATION_KEYS
                    )));
                }
                validate_opacity_animation(animation)?;
            }
            if let ContentM::Group { children, .. } = &layer.content {
                visit(children, tracks, keys)?;
            }
        }
        Ok(())
    }
    visit(layers, &mut 0, &mut 0)?;
    validate_position_layers(layers)?;
    validate_transform_totals_manifest(layers)
}

pub(crate) fn validate_opacity_document_layers(layers: &[Layer]) -> Result<()> {
    fn visit(layers: &[Layer], tracks: &mut usize, keys: &mut usize) -> Result<()> {
        for layer in layers {
            if let Some(animation) = &layer.opacity_animation {
                *tracks = tracks.saturating_add(1);
                *keys = keys.saturating_add(animation.keys.len());
                if *tracks > photostore_doc::MAX_OPACITY_ANIMATION_TRACKS || *keys > photostore_doc::MAX_OPACITY_ANIMATION_KEYS {
                    return Err(FormatError::LimitExceeded("document opacity animation limits exceeded".into()));
                }
                validate_opacity_animation(animation)?;
            }
            if let LayerContent::Group(group) = &layer.content {
                visit(&group.children, tracks, keys)?;
            }
        }
        Ok(())
    }
    visit(layers, &mut 0, &mut 0)?;
    fn positions(layers: &[Layer], tracks: &mut usize, keys: &mut usize) -> Result<()> {
        for layer in layers {
            if let Some(video) = &layer.video {
                validate_video_translation(video.base_translation)?;
                validate_video_translation(video.applied_translation)?;
                validate_video_keyframes(&video.keyframes)?;
            }
            if let Some(animation) = &layer.position_animation {
                *tracks = tracks.saturating_add(1);
                *keys = keys.saturating_add(animation.keys.len());
                if *tracks > photostore_doc::MAX_POSITION_ANIMATION_TRACKS || *keys > photostore_doc::MAX_POSITION_ANIMATION_KEYS {
                    return Err(FormatError::LimitExceeded("document position animation limits exceeded".into()));
                }
                validate_position_animation(animation)?;
            }
            if let Some(animation) = &layer.transform_animation {
                animation.validate().map_err(FormatError::corrupt)?;
            }
            if let LayerContent::Group(group) = &layer.content {
                positions(&group.children, tracks, keys)?;
            }
        }
        Ok(())
    }
    positions(layers, &mut 0, &mut 0)?;
    validate_transform_totals_document(layers)
}

fn too_deep() -> FormatError {
    FormatError::LimitExceeded(format!("layer groups nested deeper than {MAX_GROUP_DEPTH}"))
}

fn validate_recording_settings(settings: &photostore_doc::RecordingSettings) -> Result<()> {
    let (width, height) = settings.resolution.dimensions();
    if width == 0 || height == 0 {
        return Err(FormatError::corrupt("recording has invalid dimensions"));
    }
    Ok(())
}

const MAX_RECORDING_TEXT: usize = 4096;

fn recording_frame_codec_bound(settings: &photostore_doc::RecordingSettings) -> Result<usize> {
    let (width, height) = settings.resolution.dimensions();
    let pixels = u64::from(width).checked_mul(u64::from(height))
        .ok_or_else(|| FormatError::corrupt("recording dimensions overflow"))?;
    usize::try_from(pixels.checked_mul(8).and_then(|bytes| bytes.checked_add(1 << 20))
        .ok_or_else(|| FormatError::corrupt("recording codec bound overflow"))?)
        .map_err(|_| FormatError::LimitExceeded("recording codec bound exceeds addressable memory".into()))
}

fn recording_dimensions(bytes: &[u8], format: photostore_codecs::Format) -> Result<(u32, u32)> {
    match format {
        photostore_codecs::Format::Png => {
            // PNG requires the signature followed immediately by a 13-byte IHDR chunk.
            if bytes.len() < 33 || bytes.get(..8) != Some(b"\x89PNG\r\n\x1a\n") || bytes.get(12..16) != Some(b"IHDR") {
                return Err(FormatError::corrupt("recording PNG has a truncated or malformed IHDR"));
            }
            let chunk_len = u32::from_be_bytes(bytes[8..12].try_into().map_err(|_| FormatError::corrupt("recording PNG has a malformed IHDR"))?);
            if chunk_len != 13 {
                return Err(FormatError::corrupt("recording PNG has an invalid IHDR length"));
            }
            let width = u32::from_be_bytes(bytes[16..20].try_into().map_err(|_| FormatError::corrupt("recording PNG has a malformed width"))?);
            let height = u32::from_be_bytes(bytes[20..24].try_into().map_err(|_| FormatError::corrupt("recording PNG has a malformed height"))?);
            if width == 0 || height == 0 {
                return Err(FormatError::corrupt("recording PNG has zero dimensions"));
            }
            Ok((width, height))
        }
        photostore_codecs::Format::Jpeg => {
            if bytes.len() < 4 || bytes[0..2] != [0xff, 0xd8] {
                return Err(FormatError::corrupt("recording JPEG has a truncated SOI"));
            }
            let mut i = 2usize;
            while i < bytes.len() {
                while i < bytes.len() && bytes[i] != 0xff {
                    i += 1;
                }
                while i < bytes.len() && bytes[i] == 0xff {
                    i += 1;
                }
                let marker = *bytes.get(i).ok_or_else(|| FormatError::corrupt("recording JPEG has a truncated marker"))?;
                i += 1;
                if marker == 0xd9 || marker == 0xda {
                    break;
                }
                if marker == 0xd8 || (0xd0..=0xd7).contains(&marker) || marker == 0x01 {
                    continue;
                }
                let len = u16::from_be_bytes(
                    bytes
                        .get(i..i + 2)
                        .ok_or_else(|| FormatError::corrupt("recording JPEG has a truncated segment length"))?
                        .try_into()
                        .map_err(|_| FormatError::corrupt("recording JPEG has a malformed segment length"))?,
                ) as usize;
                if len < 2 || i.checked_add(len).is_none_or(|end| end > bytes.len()) {
                    return Err(FormatError::corrupt("recording JPEG has a truncated segment"));
                }
                if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
                    if len < 7 {
                        return Err(FormatError::corrupt("recording JPEG has a malformed frame header"));
                    }
                    let seg = &bytes[i + 2..i + len];
                    let height = u16::from_be_bytes([seg[1], seg[2]]) as u32;
                    let width = u16::from_be_bytes([seg[3], seg[4]]) as u32;
                    if width == 0 || height == 0 {
                        return Err(FormatError::corrupt("recording JPEG has zero dimensions"));
                    }
                    return Ok((width, height));
                }
                i += len;
            }
            Err(FormatError::corrupt("recording JPEG has no frame header"))
        }
        _ => Err(FormatError::corrupt("recording frame must be PNG or JPEG")),
    }
}

fn validate_recording_frame(bytes: &[u8], settings: &photostore_doc::RecordingSettings) -> Result<()> {
    let max_encoded = recording_frame_codec_bound(settings)?;
    if bytes.len() > max_encoded {
        return Err(FormatError::LimitExceeded(format!(
            "recording frame exceeds its geometry-based codec bound of {max_encoded} bytes"
        )));
    }
    let format = photostore_codecs::detect(bytes).ok_or_else(|| FormatError::corrupt("recording frame is not a recognized image"))?;
    if !matches!(format, photostore_codecs::Format::Png | photostore_codecs::Format::Jpeg) {
        return Err(FormatError::corrupt("recording frame must be PNG or JPEG"));
    }
    let (actual_width, actual_height) = recording_dimensions(bytes, format)?;
    let (width, height) = settings.resolution.dimensions();
    if actual_width != width || actual_height != height {
        return Err(FormatError::corrupt(format!("recording frame dimensions {actual_width}x{actual_height} do not match {width}x{height}")));
    }
    Ok(())
}

pub fn validate_recording(r: &Recording) -> Result<()> {
    validate_recording_settings(&r.settings)?;
    if r.error.as_ref().is_some_and(|e| e.len() > MAX_RECORDING_TEXT) {
        return Err(FormatError::LimitExceeded("recording error exceeds 4096 bytes".into()));
    }
    if r.frames.len() > 100_000 {
        return Err(FormatError::LimitExceeded("recording contains more than 100000 frames".into()));
    }
    let mut total = 0u64;
    for frame in r.frames.iter() {
        if frame.action.len() > MAX_RECORDING_TEXT {
            return Err(FormatError::LimitExceeded("recording action label exceeds 4096 bytes".into()));
        }
        let frame_len = frame.image.len() as u64;
        total = total.saturating_add(frame_len);
        if total > crate::MAX_RECORDING_BYTES as u64 {
            return Err(FormatError::LimitExceeded("recording exceeds 2 GiB".into()));
        }
        validate_recording_frame(&frame.image, &r.settings)?;
    }
    Ok(())
}

/// Refuses to save a document the loader would reject for its group nesting.
pub(crate) fn check_nesting(layers: &[Layer]) -> Result<()> {
    // Bounded recursion: it stops at the first layer past the limit.
    fn too_deep_at(layers: &[Layer], depth: usize) -> bool {
        (depth > MAX_GROUP_DEPTH && !layers.is_empty())
            || layers.iter().any(|l| matches!(&l.content, LayerContent::Group(g) if too_deep_at(&g.children, depth + 1)))
    }
    if too_deep_at(layers, 0) { Err(too_deep()) } else { Ok(()) }
}

pub(crate) trait Sink {
    /// Register a tile, returning its hash.
    fn tile(&mut self, format: PixelFormat, tile: &Arc<Tile>) -> Hash;
    fn blob(&mut self, data: &Arc<Vec<u8>>) -> Hash;
}

pub(crate) trait Fetch {
    /// Verified native-endian tile, accounting for every reference.
    fn tile(&mut self, hash: &str, format: PixelFormat) -> Result<Arc<Tile>>;
    fn blob(&mut self, hash: &str) -> Result<Arc<Vec<u8>>>;
    /// Blob with an additional caller-derived decoded-size bound.
    fn blob_limited(&mut self, hash: &str, max_bytes: usize) -> Result<Arc<Vec<u8>>>;
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}

pub(crate) fn unhex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return Err(FormatError::corrupt(format!("bad hex `{s}`")));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            let pair = s.get(i..i + 2).unwrap_or("x");
            // `from_str_radix` accepts a leading `+`; reject anything that is not
            // two ASCII hex digits so a malformed string fails as corrupt (#1818).
            if !pair.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(FormatError::corrupt(format!("bad hex `{s}`")));
            }
            u8::from_str_radix(pair, 16).map_err(|_| FormatError::corrupt(format!("bad hex `{s}`")))
        })
        .collect()
}

fn key4(s: &str) -> Result<[u8; 4]> {
    unhex(s)?.try_into().map_err(|_| FormatError::corrupt(format!("bad 4-byte key `{s}`")))
}

pub(crate) fn is_valid_hash(h: &str) -> bool {
    h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Convert native-endian sample bytes to little-endian in place (and back:
/// the swap is an involution).
pub(crate) fn swap_to_le(bytes: &mut [u8], sample: SampleType) {
    if cfg!(target_endian = "big") {
        match sample {
            SampleType::U8 => {}
            SampleType::U16 => bytes.as_chunks_mut::<2>().0.iter_mut().for_each(|c| c.reverse()),
            SampleType::F32 => bytes.as_chunks_mut::<4>().0.iter_mut().for_each(|c| c.reverse()),
        }
    }
}

pub(crate) fn tile_len(format: &PixelFormat) -> usize {
    (TILE_SIZE * TILE_SIZE) as usize * format.bytes_per_pixel()
}

// ---------------------------------------------------------------------------
// Save
// ---------------------------------------------------------------------------

fn surface_m(s: &Surface, sink: &mut dyn Sink) -> SurfaceM {
    let f = s.format();
    let mut dp = vec![0u8; f.bytes_per_pixel()];
    encode_pixel(&f, &s.default_pixel(), &mut dp);
    swap_to_le(&mut dp, f.sample);
    SurfaceM { format: f, default: hex(&dp), tiles: s.tiles().map(|(c, t)| TileRef { tx: c.tx, ty: c.ty, hash: sink.tile(f, t) }).collect() }
}

fn opt_blob(b: &Option<Arc<Vec<u8>>>, sink: &mut dyn Sink) -> Option<Hash> {
    b.as_ref().map(|b| sink.blob(b))
}

fn video_m(v: &photostore_doc::VideoData, sink: &mut dyn Sink) -> crate::manifest::VideoDataM {
    crate::manifest::VideoDataM {
        frames: v.frames.iter().map(|f| surface_m(f, sink)).collect(),
        movie_backing: v.movie_backing.clone(),
        frame_delays_ms: v.frame_delays_ms.clone(),
        keyframes: v.keyframes.clone(),
        source: v.source.clone(),
        asset_id: v.asset_id,
        fps: v.fps,
        playback: v.playback,
        show_altered: v.show_altered,
        base_translation: v.base_translation,
        placement: v.placement,
        applied_translation: v.applied_translation,
    }
}

pub(crate) fn validate_movie_backings(layers: &[Layer]) -> Result<()> {
    for layer in layers {
        if let Some(video) = &layer.video
            && let Some(m) = &video.movie_backing
        {
            if !matches!(&video.source, photostore_doc::VideoSource::File { path } if !path.is_empty() && std::path::Path::new(path).is_absolute()) {
                return Err(FormatError::corrupt("linked movie backing requires an absolute file source path"));
            }
            if m.frame_count == 0
                || m.frame_count > 1_000_000
                || m.trim_in_frame > m.trim_out_frame
                || m.trim_out_frame >= m.frame_count
                || !m.source_fps.is_finite()
                || m.source_fps <= 0.0
                || m.source_fps > 1000.0
                || video.frames.len() > 1
            {
                return Err(FormatError::corrupt(
                    "linked movie metadata is invalid (expected 1..1000000 source frames, ordered trim, finite FPS in 0..=1000, and at most one resident preview)",
                ));
            }
        }
        if let Some(children) = layer.children() {
            validate_movie_backings(children)?;
        }
    }
    Ok(())
}

fn layer_m(l: &Layer, sink: &mut dyn Sink) -> LayerM {
    let content = match &l.content {
        LayerContent::Raster(s) => ContentM::Raster { surface: surface_m(s, sink) },
        LayerContent::Group(g) => {
            ContentM::Group { children: g.children.iter().map(|c| layer_m(c, sink)).collect(), expanded: g.expanded, artboard: g.artboard.clone() }
        }
        LayerContent::Adjustment(a) => ContentM::Adjustment { adjustment: a.clone() },
        LayerContent::Fill(f) => ContentM::Fill { fill: f.clone() },
        LayerContent::Text(t) => ContentM::Text {
            text: t.text.clone(),
            font_family: t.font_family.clone(),
            size_pt: t.size_pt,
            color: t.color,
            transform: t.transform,
            cache: t.cache.as_ref().map(|s| surface_m(s, sink)),
            psd_raw: opt_blob(&t.psd_raw, sink),
            runs: t.runs.clone(),
            paragraphs: t.paragraphs.clone(),
            shape: t.shape,
            orientation: t.orientation,
            antialias: t.antialias,
            warp: t.warp.clone(),
        },
        LayerContent::Shape(s) => ContentM::Shape {
            fill: s.fill.clone(),
            cache: s.cache.as_ref().map(|c| surface_m(c, sink)),
            psd_raw: opt_blob(&s.psd_raw, sink),
            path: s.path.clone(),
            stroke: s.stroke.clone(),
            live: s.live.clone(),
        },
        LayerContent::Smart(s) => ContentM::Smart {
            contents_id: Some(s.contents_id.0),
            source: match &s.source {
                SmartSource::Embedded { file_name, bytes } => SmartSourceM::Embedded { file_name: file_name.clone(), blob: sink.blob(bytes) },
                SmartSource::Linked { path } => SmartSourceM::Linked { path: path.clone() },
            },
            asset_id: s.asset_id,
            transform: s.transform,
            smart_filters: s.smart_filters.clone(),
            cache: s.cache.as_ref().map(|c| surface_m(c, sink)),
            psd_raw: opt_blob(&s.psd_raw, sink),
            filters_enabled: s.filters_enabled,
            filter_mask: s.filter_mask.as_ref().map(|m| MaskM {
                surface: surface_m(&m.surface, sink),
                enabled: m.enabled,
                linked: m.linked,
                density: m.density,
                feather: m.feather,
            }),
            warp: s.warp.clone(),
            stack_mode: s.stack_mode,
            perspective: s.perspective,
        },
    };
    LayerM {
        id: l.id.0,
        name: l.name.clone(),
        visible: l.visible,
        locks: l.locks,
        blend: l.blend,
        opacity: l.opacity,
        fill_opacity: l.fill_opacity,
        clipped: l.clipped,
        mask: l.mask.as_ref().map(|m| MaskM {
            surface: surface_m(&m.surface, sink),
            enabled: m.enabled,
            linked: m.linked,
            density: m.density,
            feather: m.feather,
        }),
        vector_mask: l.vector_mask.clone(),
        effects: EffectsM {
            enabled: l.effects.enabled,
            items: l.effects.items.clone(),
            psd_raw: opt_blob(&l.effects.psd_raw, sink),
            reference: l.effects.reference,
        },
        label: l.label,
        content,
        psd_blocks: l.psd_blocks.iter().map(|(k, d)| (hex(k), sink.blob(d))).collect(),
        psd_id: l.psd_id,
        fill_cache: l.fill_cache.as_ref().map(|fc| FillCacheM { fill: fc.fill.clone(), surface: surface_m(&fc.surface, sink) }),
        link_group: l.link_group,
        excluded_channels: l.excluded_channels,
        blend_if: l.blend_if.clone(),
        advanced: l.advanced,
        video: l.video.as_ref().map(|v| video_m(v, sink)),
        opacity_animation: l.opacity_animation.clone(),
        position_animation: l.position_animation.clone(),
        transform_animation: l.transform_animation.clone(),
        private_recording: l.private_recording,
    }
}

fn recording_m(r: &Recording, sink: &mut dyn Sink) -> RecordingM {
    RecordingM {
        settings: r.settings.clone(),
        enabled: r.enabled,
        frames: r.frames.iter().map(|f| RecordingFrameM { image: sink.blob(&f.image), action: f.action.clone() }).collect(),
        error: r.error.clone(),
    }
}

fn channel_m(c: &AlphaChannel, sink: &mut dyn Sink) -> ChannelM {
    // Destructured so a new `AlphaChannel` field fails to compile here until it is saved.
    let AlphaChannel { name, surface, spot, color, opacity, indicates } = c;
    ChannelM { name: name.clone(), surface: surface_m(surface, sink), spot: *spot, color: *color, opacity: *opacity, indicates: *indicates }
}

pub(crate) fn doc_m(d: &Document, sink: &mut dyn Sink) -> DocM {
    DocM {
        id: d.id.0,
        name: d.name.clone(),
        size: d.size,
        resolution_dpi: d.resolution_dpi,
        mode: d.mode,
        depth: d.depth,
        icc_profile: opt_blob(&d.icc_profile, sink),
        layers: d.layers.iter().map(|l| layer_m(l, sink)).collect(),
        channels: d.channels.iter().map(|c| channel_m(c, sink)).collect(),
        guides: d.guides.clone(),
        selection: d.selection.as_ref().map(|s| surface_m(s, sink)),
        metadata: MetadataM {
            xmp: d.metadata.xmp.clone(),
            exif: opt_blob(&d.metadata.exif, sink),
            text: d.metadata.text.clone(),
            psd_resources: d.metadata.psd_resources.iter().map(|(id, n, b)| (*id, n.clone(), sink.blob(b))).collect(),
            psd_global_blocks: d.metadata.psd_global_blocks.iter().map(|(s, k, b)| (hex(s), hex(k), sink.blob(b))).collect(),
        },
        global_light: d.global_light,
        paths: d.paths.iter().map(|p| NamedPathM { name: p.name.clone(), path: p.path.clone(), psd_raw: opt_blob(&p.psd_raw, sink) }).collect(),
        work_path: d.work_path.clone(),
        clipping_path: d.clipping_path.clone(),
        quick_mask: d.quick_mask.as_ref().map(|c| channel_m(c, sink)),
        patterns: d
            .patterns
            .iter()
            .map(|p| PatternM { id: p.id.clone(), name: p.name.clone(), width: p.width, height: p.height, surface: surface_m(&p.surface, sink) })
            .collect(),
        color_table: d.color_table.clone(),
        duotone: d.duotone.clone(),
        variables: d.variables.clone(),
        timeline: d.timeline.clone().map(|mut timeline| {
            if timeline.rational_rate.is_some_and(|rate| (rate.as_f64() as f32).to_bits() != timeline.fps.to_bits()) {
                timeline.rational_rate = None;
            }
            timeline
        }),
        media_assets: d.media_assets.clone(),
        layer_comps: d.layer_comps.iter().map(|c| comp_m(c, sink)).collect(),
        last_applied_comp: d.last_applied_comp,
        last_document_state: d.last_document_state.as_ref().map(|c| comp_m(c, sink)),
        measurement: d.measurement.clone(),
        notes: d.notes.clone(),
        text_styles: d.text_styles.clone(),
        slices: d.slices.clone(),
        recording: d.recording.as_ref().map(|r| recording_m(r, sink)),
    }
}

fn effects_m(e: &Effects, sink: &mut dyn Sink) -> EffectsM {
    EffectsM { enabled: e.enabled, items: e.items.clone(), psd_raw: opt_blob(&e.psd_raw, sink), reference: e.reference }
}

fn comp_m(c: &LayerComp, sink: &mut dyn Sink) -> LayerCompM {
    // Destructured so a new `LayerComp` field fails to compile here until it is saved.
    let LayerComp { id, name, comment, apply_visibility, apply_position, apply_appearance, states } = c;
    LayerCompM {
        id: *id,
        name: name.clone(),
        comment: comment.clone(),
        apply_visibility: *apply_visibility,
        apply_position: *apply_position,
        apply_appearance: *apply_appearance,
        states: states
            .iter()
            .map(|s| {
                let CompLayerState { layer, visible, position, appearance } = s;
                CompStateM {
                    layer: layer.0,
                    visible: *visible,
                    position: *position,
                    appearance: appearance.as_ref().map(|a| {
                        let CompAppearance { blend, opacity, fill_opacity, effects } = a;
                        CompAppearanceM { blend: *blend, opacity: *opacity, fill_opacity: *fill_opacity, effects: effects_m(effects, sink) }
                    }),
                }
            })
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Load
// ---------------------------------------------------------------------------

pub(crate) struct Loader<'a> {
    pub fetch: &'a mut dyn Fetch,
    pub preserve_ids: bool,
    /// Stored layer id → loaded id (differs when ids are remapped), for layer comp states.
    pub id_map: std::collections::HashMap<u64, LayerId>,
    pub contents_id_map: std::collections::HashMap<u64, SmartContentsId>,
    pub legacy_linked_contents: std::collections::HashMap<String, SmartContentsId>,
}

impl Loader<'_> {
    fn video(&mut self, m: &crate::manifest::VideoDataM) -> Result<photostore_doc::VideoData> {
        if let Some(meta) = &m.movie_backing {
            if !matches!(&m.source, photostore_doc::VideoSource::File { path } if !path.is_empty() && std::path::Path::new(path).is_absolute()) {
                return Err(FormatError::corrupt("linked movie backing requires an absolute file source path"));
            }
            if meta.frame_count == 0
                || meta.frame_count > 1_000_000
                || meta.trim_in_frame > meta.trim_out_frame
                || meta.trim_out_frame >= meta.frame_count
                || !meta.source_fps.is_finite()
                || meta.source_fps <= 0.0
                || meta.source_fps > 1000.0
                || m.frames.len() > 1
            {
                return Err(FormatError::corrupt("linked movie metadata is invalid"));
            }
        }
        let frames = m.frames.iter().map(|f| self.surface(f)).collect::<Result<Vec<_>>>()?;
        let mut frame_delays_ms = m.frame_delays_ms.clone();
        frame_delays_ms.resize(frames.len(), 0);
        Ok(photostore_doc::VideoData {
            frames,
            movie_backing: m.movie_backing.clone(),
            frame_delays_ms,
            keyframes: m.keyframes.clone(),
            source: m.source.clone(),
            asset_id: m.asset_id,
            fps: m.fps,
            playback: m.playback,
            show_altered: m.show_altered,
            base_translation: {
                validate_video_translation(m.base_translation)?;
                m.base_translation
            },
            placement: {
                validate_video_placement(m.placement, m.frames.first())?;
                m.placement
            },
            applied_translation: {
                validate_video_translation(m.applied_translation)?;
                m.applied_translation
            },
        })
    }

    fn surface(&mut self, m: &SurfaceM) -> Result<Surface> {
        let f = m.format;
        let mut dp = unhex(&m.default)?;
        if dp.len() != f.bytes_per_pixel() {
            return Err(FormatError::corrupt("default pixel has wrong size for its format"));
        }
        swap_to_le(&mut dp, f.sample);
        let mut s = Surface::with_default(f, &decode_pixel(&f, &dp));
        // Both edges of a tile's rectangle must fit in i32 (`TileCoord::rect` multiplies by the
        // tile size): -8388608 ..= 8388606. A damaged manifest can name any index (#938).
        let fits = |i: i32| i.checked_mul(TILE_SIZE).is_some() && i.checked_add(1).and_then(|e| e.checked_mul(TILE_SIZE)).is_some();
        for t in &m.tiles {
            if !fits(t.tx) || !fits(t.ty) {
                return Err(FormatError::corrupt(format!("tile ({}, {}) is outside the coordinate range", t.tx, t.ty)));
            }
            let c = TileCoord::new(t.tx, t.ty);
            if s.tile(c).is_some() {
                return Err(FormatError::corrupt(format!("duplicate tile ({}, {})", t.tx, t.ty)));
            }
            let tile = self.fetch.tile(&t.hash, f)?;
            if !s.set_shared_tile(c, tile) {
                return Err(FormatError::corrupt("tile has wrong size for its format"));
            }
        }
        Ok(s)
    }

    fn opt_surface(&mut self, m: &Option<SurfaceM>) -> Result<Option<Surface>> {
        m.as_ref().map(|s| self.surface(s)).transpose()
    }

    fn opt_blob(&mut self, h: &Option<Hash>) -> Result<Option<Arc<Vec<u8>>>> {
        h.as_ref().map(|h| self.fetch.blob(h)).transpose()
    }

    fn id(&mut self, raw: u64) -> LayerId {
        let id = if self.preserve_ids { LayerId(raw) } else { LayerId::fresh() };
        self.id_map.insert(raw, id);
        id
    }

    fn contents_id(&mut self, raw: Option<u64>, source: &SmartSourceM) -> SmartContentsId {
        if let Some(raw) = raw {
            return *self.contents_id_map.entry(raw).or_insert_with(|| if self.preserve_ids { SmartContentsId(raw) } else { SmartContentsId::fresh() });
        }
        // Legacy embedded blobs may be deduplicated despite representing independent objects.
        // Only a nonempty linked path provides an existing shared-source identity.
        if let SmartSourceM::Linked { path } = source
            && !path.is_empty()
        {
            return *self.legacy_linked_contents.entry(path.clone()).or_insert_with(SmartContentsId::fresh);
        }
        SmartContentsId::fresh()
    }

    fn comp(&mut self, m: &LayerCompM) -> Result<LayerComp> {
        let mut states = Vec::with_capacity(m.states.len());
        for s in &m.states {
            let appearance = match &s.appearance {
                Some(a) => Some(CompAppearance {
                    blend: a.blend,
                    opacity: a.opacity,
                    fill_opacity: a.fill_opacity,
                    effects: Effects {
                        enabled: a.effects.enabled,
                        items: a.effects.items.clone(),
                        psd_raw: self.opt_blob(&a.effects.psd_raw)?,
                        reference: a.effects.reference,
                    },
                }),
                None => None,
            };
            // States of layers deleted before the save keep their (now dangling) id, which
            // `layerComp.updateWarnings` reports; it must not collide with a live layer.
            let layer = self.id_map.get(&s.layer).copied().unwrap_or(LayerId(u64::MAX - s.layer.min(u64::MAX / 2)));
            states.push(CompLayerState { layer, visible: s.visible, position: s.position, appearance });
        }
        Ok(LayerComp {
            id: m.id,
            name: m.name.clone(),
            comment: m.comment.clone(),
            apply_visibility: m.apply_visibility,
            apply_position: m.apply_position,
            apply_appearance: m.apply_appearance,
            states,
        })
    }

    fn layer(&mut self, m: &LayerM, depth: usize) -> Result<Layer> {
        if depth > MAX_GROUP_DEPTH {
            return Err(too_deep());
        }
        // Children first, from this small frame: the conversion's large locals stay off the stack
        // that grows with each nesting level.
        let mut children = Vec::new();
        if let ContentM::Group { children: kids, .. } = &m.content {
            children.reserve(kids.len());
            for c in kids {
                children.push(self.layer(c, depth + 1)?);
            }
        }
        self.layer_with(m, children)
    }

    /// One layer, given its already converted group children.
    #[inline(never)]
    fn layer_with(&mut self, m: &LayerM, children: Vec<Layer>) -> Result<Layer> {
        let content = match &m.content {
            ContentM::Raster { surface } => LayerContent::Raster(self.surface(surface)?),
            ContentM::Group { expanded, artboard, .. } => LayerContent::Group(Group { artboard: artboard.clone(), children, expanded: *expanded }),
            ContentM::Adjustment { adjustment } => LayerContent::Adjustment(adjustment.clone()),
            ContentM::Fill { fill } => LayerContent::Fill(fill.clone()),
            ContentM::Text { text, font_family, size_pt, color, transform, cache, psd_raw, runs, paragraphs, shape, orientation, antialias, warp } => {
                LayerContent::Text(TextLayer {
                    text: text.clone(),
                    font_family: font_family.clone(),
                    size_pt: *size_pt,
                    color: *color,
                    transform: *transform,
                    cache: self.opt_surface(cache)?,
                    psd_raw: self.opt_blob(psd_raw)?,
                    runs: runs.clone(),
                    paragraphs: paragraphs.clone(),
                    shape: *shape,
                    orientation: *orientation,
                    antialias: *antialias,
                    warp: warp.clone(),
                })
            }
            ContentM::Shape { fill, cache, psd_raw, path, stroke, live } => LayerContent::Shape(ShapeLayer {
                path: path.clone(),
                fill: fill.clone(),
                stroke: stroke.clone(),
                live: live.clone(),
                cache: self.opt_surface(cache)?,
                psd_raw: self.opt_blob(psd_raw)?,
            }),
            ContentM::Smart { contents_id, source, asset_id, transform, smart_filters, cache, psd_raw, filters_enabled, filter_mask, warp, stack_mode, perspective } => {
                LayerContent::Smart(SmartObject {
                    contents_id: self.contents_id(*contents_id, source),
                    source: match source {
                        SmartSourceM::Embedded { file_name, blob } => SmartSource::Embedded { file_name: file_name.clone(), bytes: self.fetch.blob(blob)? },
                        SmartSourceM::Linked { path } => SmartSource::Linked { path: path.clone() },
                    },
                    asset_id: *asset_id,
                    transform: *transform,
                    smart_filters: smart_filters.clone(),
                    cache: self.opt_surface(cache)?,
                    psd_raw: self.opt_blob(psd_raw)?,
                    filters_enabled: *filters_enabled,
                    filter_mask: match filter_mask {
                        Some(mm) => Some(LayerMask {
                            surface: self.surface(&mm.surface)?,
                            enabled: mm.enabled,
                            linked: mm.linked,
                            density: mm.density,
                            feather: mm.feather,
                        }),
                        None => None,
                    },
                    warp: warp.clone().filter(|w| w.mesh.as_ref().is_none_or(|m| m.is_valid())),
                    stack_mode: *stack_mode,
                    perspective: perspective.filter(|p| p.iter().all(|v| v.is_finite())),
                })
            }
        };
        let mask = match &m.mask {
            Some(mm) => {
                Some(LayerMask { surface: self.surface(&mm.surface)?, enabled: mm.enabled, linked: mm.linked, density: mm.density, feather: mm.feather })
            }
            None => None,
        };
        let fill_cache = match &m.fill_cache {
            Some(fc) => Some(FillCache { fill: fc.fill.clone(), surface: self.surface(&fc.surface)? }),
            None => None,
        };
        let mut psd_blocks = Vec::with_capacity(m.psd_blocks.len());
        for (k, h) in &m.psd_blocks {
            psd_blocks.push((key4(k)?, self.fetch.blob(h)?));
        }
        Ok(Layer {
            id: self.id(m.id),
            name: m.name.clone(),
            visible: m.visible,
            locks: m.locks,
            blend: m.blend,
            opacity: m.opacity,
            fill_opacity: m.fill_opacity,
            clipped: m.clipped,
            mask,
            vector_mask: m.vector_mask.clone(),
            effects: Effects {
                enabled: m.effects.enabled,
                items: m.effects.items.clone(),
                psd_raw: self.opt_blob(&m.effects.psd_raw)?,
                reference: m.effects.reference,
            },
            label: m.label,
            content,
            psd_blocks,
            psd_id: m.psd_id,
            fill_cache,
            link_group: m.link_group,
            excluded_channels: m.excluded_channels,
            blend_if: m.blend_if.clone(),
            advanced: m.advanced,
            video: m.video.as_ref().map(|v| self.video(v)).transpose()?,
            opacity_animation: m.opacity_animation.clone(),
            position_animation: m.position_animation.clone(),
            transform_animation: m.transform_animation.clone(),
            private_recording: m.private_recording,
        })
    }

    fn recording(&mut self, m: &RecordingM) -> Result<Option<Recording>> {
        validate_recording_settings(&m.settings)?;
        if m.error.as_ref().is_some_and(|e| e.len() > MAX_RECORDING_TEXT) {
            return Err(FormatError::LimitExceeded("recording error exceeds 4096 bytes".into()));
        }
        if m.frames.len() > 100_000 {
            return Err(FormatError::LimitExceeded("recording contains more than 100000 frames".into()));
        }
        let mut total = 0u64;
        let budget = crate::recording_budget_bytes() as u64;
        let mut frames = Vec::with_capacity(m.frames.len());
        for f in &m.frames {
            if f.action.len() > MAX_RECORDING_TEXT {
                return Err(FormatError::LimitExceeded("recording action label exceeds 4096 bytes".into()));
            }
            let image = self.fetch.blob_limited(&f.image, recording_frame_codec_bound(&m.settings)?)?;
            total = total.saturating_add(image.len() as u64);
            if total > crate::MAX_RECORDING_BYTES as u64 {
                return Err(FormatError::LimitExceeded("recording exceeds 2 GiB".into()));
            }
            if total > budget {
                return Err(FormatError::LimitExceeded("recording exceeds the current memory budget. Free memory or use a larger machine to open the complete document".into()));
            }
            validate_recording_frame(&image, &m.settings)?;
            frames.push(RecordingFrame { image, action: f.action.clone() });
        }
        Ok(Some(Recording { settings: m.settings.clone(), enabled: m.enabled, frames: Arc::new(frames), error: m.error.clone() }))
    }

    pub(crate) fn document(&mut self, m: &DocM) -> Result<Document> {
        // Reserve every stored id before allocating identities missing from older bundles. If an
        // id is implausibly large, remap the whole document while retaining shared contents groups.
        if self.preserve_ids {
            fn max_ids(layers: &[LayerM], depth: usize, max: &mut u64) -> Result<()> {
                if depth > MAX_GROUP_DEPTH && !layers.is_empty() {
                    return Err(too_deep());
                }
                for l in layers {
                    *max = (*max).max(l.id);
                    match &l.content {
                        ContentM::Group { children, .. } => max_ids(children, depth + 1, max)?,
                        ContentM::Smart { contents_id: Some(id), .. } => *max = (*max).max(*id),
                        _ => {}
                    }
                }
                Ok(())
            }
            let mut max = m.media_assets.iter().map(|asset| asset.id.0).fold(m.id, u64::max);
            max_ids(&m.layers, 0, &mut max)?;
            self.preserve_ids = reserve_ids_through(max);
        }
        let layers = m.layers.iter().map(|l| self.layer(l, 0)).collect::<Result<Vec<_>>>()?;
        let mut channels = Vec::with_capacity(m.channels.len());
        for c in &m.channels {
            channels.push(self.channel(c)?);
        }
        let quick_mask = m.quick_mask.as_ref().map(|c| self.channel(c)).transpose()?;
        let mut md = Metadata {
            xmp: m.metadata.xmp.clone(),
            exif: self.opt_blob(&m.metadata.exif)?,
            text: m.metadata.text.clone(),
            psd_resources: Vec::new(),
            psd_global_blocks: Vec::new(),
        };
        for (id, n, h) in &m.metadata.psd_resources {
            md.psd_resources.push((*id, n.clone(), self.fetch.blob(h)?));
        }
        for (s, k, h) in &m.metadata.psd_global_blocks {
            md.psd_global_blocks.push((key4(s)?, key4(k)?, self.fetch.blob(h)?));
        }
        let mut paths = Vec::with_capacity(m.paths.len());
        for p in &m.paths {
            paths.push(NamedPath { name: p.name.clone(), path: p.path.clone(), psd_raw: self.opt_blob(&p.psd_raw)? });
        }
        let mut patterns = Vec::with_capacity(m.patterns.len());
        for p in &m.patterns {
            patterns.push(Pattern { id: p.id.clone(), name: p.name.clone(), width: p.width, height: p.height, surface: self.surface(&p.surface)? });
        }
        let layer_comps = m.layer_comps.iter().map(|c| self.comp(c)).collect::<Result<Vec<_>>>()?;
        let last_document_state = m.last_document_state.as_ref().map(|c| self.comp(c)).transpose()?;
        // Layer-based slices follow their layer through id remapping; a dangling one becomes a
        // user slice (its rect stays where it was).
        let mut slices = m.slices.clone();
        for sl in &mut slices.list {
            if let Some(l) = sl.layer {
                sl.layer = self.id_map.get(&l.0).copied();
                if sl.layer.is_none() && sl.origin == photostore_doc::SliceOrigin::Layer {
                    sl.origin = photostore_doc::SliceOrigin::User;
                }
            }
        }
        let id = if self.preserve_ids { DocId(m.id) } else { DocId::fresh() };
        let mut document = Document {
            id,
            name: m.name.clone(),
            size: m.size,
            resolution_dpi: m.resolution_dpi,
            mode: m.mode,
            depth: m.depth,
            icc_profile: self.opt_blob(&m.icc_profile)?,
            layers,
            channels,
            guides: m.guides.clone(),
            selection: self.opt_surface(&m.selection)?,
            metadata: md,
            global_light: m.global_light,
            paths,
            work_path: m.work_path.clone(),
            clipping_path: m.clipping_path.clone(),
            quick_mask,
            patterns,
            color_table: m.color_table.clone(),
            duotone: m.duotone.clone(),
            variables: m.variables.clone(),
            timeline: m.timeline.clone(),
            media_assets: m.media_assets.clone(),
            layer_comps,
            last_applied_comp: m.last_applied_comp,
            last_document_state,
            measurement: m.measurement.clone(),
            notes: m.notes.clone(),
            text_styles: m.text_styles.clone(),
            slices,
            recording: m.recording.as_ref().map(|r| self.recording(r)).transpose()?.flatten(),
        };
        validate_document_media_assets(&document)?;
        Ok(document)
    }

    fn channel(&mut self, c: &ChannelM) -> Result<AlphaChannel> {
        Ok(AlphaChannel { name: c.name.clone(), surface: self.surface(&c.surface)?, spot: c.spot, color: c.color, opacity: c.opacity, indicates: c.indicates })
    }
}

/// Advance the global id counter past `max` so ids loaded from a file never
/// collide with ids minted later in this process. Returns `false` if `max`
/// is implausibly far ahead (the caller then remaps ids instead).
pub(crate) fn reserve_ids_through(max: u64) -> bool {
    let probe = LayerId::fresh().0;
    if max < probe {
        return true;
    }
    if max - probe > 10_000_000 {
        return false;
    }
    photostore_doc::ensure_ids_above(max);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unhex_rejects_leading_plus() {
        // `u8::from_str_radix` accepts a leading `+`; unhex must not (#1818).
        assert!(unhex("+5").is_err());
        assert!(unhex("ab+5").is_err());
        assert!(unhex("+5cd").is_err());
    }

    #[test]
    fn unhex_rejects_non_hex_characters() {
        assert!(unhex("zz").is_err());
        assert!(unhex(" 1").is_err());
        assert!(unhex("g0").is_err());
    }

    #[test]
    fn unhex_accepts_valid_hex() {
        assert_eq!(unhex("00").unwrap(), vec![0x00]);
        assert_eq!(unhex("ff").unwrap(), vec![0xff]);
        assert_eq!(unhex("0123456789abcdef").unwrap(), vec![0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]);
        assert_eq!(unhex("FF").unwrap(), vec![0xff]);
    }

    #[test]
    fn unhex_rejects_odd_length() {
        assert!(unhex("0").is_err());
        assert!(unhex("abc").is_err());
    }
}
