# Timeline track controls design

Generated with the built-in GPT Image tool on 2026-12-13 (Asia/Tokyo).
Output: `design.png`. Input images: none. Original synthetic interface concept;
no user artwork or character references. Generated asset attribution: OpenAI GPT Image.
This is a design reference, not a product screenshot or verification evidence.

## Exact prompt

Use case: ui-mockup. Create a compact PhotoStore design reference board, dark gray native image editor timeline, labeled 'Design reference — not a product screenshot'. Show two stacked states of the SAME timeline: '1. Locked track' and '2. Click lock to unlock'. Each state has a 180px left gutter with lock, eye, mute icons and track names 'Video A' and 'Video B'; a seconds ruler and two horizontal clips with abstract gray geometric thumbnails, no characters or artwork. In state 1 Video A has blue highlighted closed padlock; in state 2 its padlock is unhighlighted and unlocked. Identical clip positions and track membership in both states. A small annotation says 'Track controls change only this track. Clips stay in place.' Bottom note 'Locked tracks still reject clip assignment.' Preserve compact existing UI spacing, neutral gray panels, thin separators, blue accents. No new dialogs, buttons, or features. No private screenshots as inputs.

## Review and implementation handoff

Reviewed the rendered image: locked and unlocked states retain clip positions and
membership; controls affect the addressed track. The illustrative unlocked icon is
conceptual: retain the current native icon set and highlight behavior. No layout change.

Entry point: `crates/ui-egui/src/video_clip_ui.rs` track lock/mute buttons call
`timeline.editor.setTrack` with `trackId` and a property, without `layers`.
Fix `crates/engine/src/timeline_editor_cmds.rs`: explicit track property edits must
not fall back to the active selection or assign clips. Explicit `layers` plus
`trackId` remains assignment and must reject locked destinations. Empty tracks and
selection on another track must support property edits. Property-only changes must
preserve clip membership, order and timing. Reuse the command registry and existing
serialized VisualTrack data and undo transaction; no schema or shortcut changes.
