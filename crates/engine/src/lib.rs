//! The PhotoStore engine façade: open documents, history, and the command registry.
//!
//! Every user-visible action is a command with a stable id (Photoshop-style, such as
//! `layer.newAdjustmentLayer.invert`) and JSON parameters. Every frontend goes through the same
//! [`Session::execute`] entry point: the egui UI, the CLI, the remote-control channel and the MCP
//! server. This is what makes the UI swappable and the app fully scriptable.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod actions_cmds;
pub mod adjust_cmds;
pub mod adjust_params;
mod agent_context;
mod agent_draw;
mod agent_exposure;
mod agent_sequence;
pub mod align_cmds;
pub mod analysis_cmds;
pub mod artboard_cmds;
pub mod audio_cmds;
pub mod audio_waveform_cache;
pub mod automate_cmds;
pub mod brush_cmds;
pub mod brush_key_cmds;
pub mod brush_preset_cmds;
pub mod build_info;
mod canvas_geom;
pub mod channel_cmds;
pub mod color_cmds;
pub mod color_to_alpha_cmds;
pub mod commands;
pub mod comps_cmds;
pub mod cutout_cmds;
pub mod display_color;
pub mod distort_cmds;
pub mod document_preset_cmds;
pub mod edit_cmds;
pub mod edit_menu_cmds;
pub mod eraser_cmds;
pub mod extra_cmds;
pub mod file_cmds;
pub mod fill_cmds;
pub mod fill_key_cmds;
pub mod filters;
pub mod filters_ext;
pub mod float_cmds;
mod frame_cmds;
pub mod fx_view_cmds;
pub mod fx_visibility_cmds;
pub mod gallery_cmds;
pub mod generative_fill_cmds;
pub mod gradient_fill_cmds;
pub mod group_view_cmds;
pub mod hidden_target;
pub mod history_cmds;
pub mod image_cmds;
pub mod inspect;
pub mod jobs;
pub mod kys;
pub mod layer_copy_cmds;
pub mod layer_label_cmds;
pub mod layer_mask_props_cmds;
pub mod layer_menu_cmds;
pub mod layer_multi_cmds;
pub mod layer_nav_cmds;
pub mod notebook;
pub mod layer_style;
pub mod lens_cmds;
pub mod magnetic_cmds;
pub mod mask_view_cmds;
pub mod media_backend;
pub mod media_budget;
mod media_performance;
pub use media_performance::measure_with_frame_callback;

/// Maximum asynchronous lookahead preroll after the first visual frame is ready.
pub const PREVIEW_PREROLL_MAX: std::time::Duration = std::time::Duration::from_millis(150);
pub mod media_proxy;
mod media_asset_cmds;
mod media_insert_cmds;
#[cfg(not(target_arch = "wasm32"))]
mod media_audio_output;
mod migrate_cmds;
pub mod mode_cmds;
pub mod movie_cache;
pub mod multichannel_cmds;
pub mod notes_cmds;
mod opacity_cmds;
pub mod paint_cmds;
mod path_edit_cmds;
pub mod pattern_cmds;
pub mod photo_cmds;
pub mod pick_cmds;
mod pixels;
pub mod plugin_cmds;
pub mod position_cmds;
pub mod prefs;
pub mod preset_import_cmds;
pub mod preset_store;
pub mod presets;
pub mod print_cmds;
pub mod proof_sim;
pub mod recording;
pub mod recording_export;
pub mod redeye_cmds;
pub mod render_cmds;
pub mod retouch_cmds;
pub mod sample_cmds;
pub mod select_extra_cmds;
pub mod selection_cmds;
pub mod slice_cmds;
pub mod smart_cmds;
pub mod smart_transform_cmds;
pub mod smartselect_cmds;
pub mod snap;
pub mod solid_fill_cmds;
pub mod stamp_cmds;
pub mod swatch_cmds;
pub mod symmetry_cmds;
mod timeline_cmds;
#[cfg(test)]
mod timeline_completion_tests;
pub(crate) mod timeline_editor_cmds;
pub mod transform_cmds;
mod trap_cmds;
pub mod type_caret_cmds;
pub mod type_cmds;
pub mod type_extra_cmds;
pub mod type_spell_cmds;
pub mod type_styles_cmds;
pub mod update_cmds;
mod variables_cmds;
pub mod vector_cmds;
mod video_cmds;
pub use position_cmds::sample_layer_position;
pub use timeline_editor_cmds::{
    preview_move_audio_plan as timeline_move_audio_plan,
    preview_move_delta as timeline_move_delta,
    preview_move_plan as timeline_move_plan,
    preview_move_plan_with_tolerance as timeline_move_plan_with_tolerance,
    sample_property as sample_timeline_property,
};
pub use video_cmds::{render_video_with, sample_keyframe_transform, source_frame_for_layer, source_time_for_layer, sync as sync_video};
pub mod vp_cmds;
pub mod warp_cmds;
pub mod web_cmds;
mod wia_cmds;

use std::sync::Arc;

use photostore_doc::{Document, LayerId};
use photostore_ops::{History, LayerTarget};
use serde_json::Value;

pub use audio_cmds::{audio_mix_for_document_range, audio_mix_for_range};
pub use commands::{CommandSpec, command_specs};
pub use photostore_doc as doc;
pub use photostore_paint as paint;
pub use photostore_paint::BrushSettings;

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("unknown command `{0}`")]
    UnknownCommand(String),
    #[error("command `{0}` is not available right now: {1}")]
    Disabled(String, String),
    #[error("invalid parameters for `{cmd}`: {msg}")]
    BadParams { cmd: String, msg: String },
    #[error("no active document")]
    NoDocument,
    #[error("no such layer {0:?}")]
    NoLayer(LayerId),
    #[error("{0}")]
    Other(String),
    #[error("linked movie source frame is still loading")]
    MovieFramePending,
    /// A background job was cancelled (see [`jobs`]); nothing changed.
    #[error("cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, EngineError>;

/// The pixels of a raster layer (typically one a command just created), as an error instead
/// of a panic if the layer has none.
pub(crate) fn pixels_mut(l: &mut photostore_doc::Layer) -> Result<&mut photostore_raster::Surface> {
    let id = l.id;
    l.surface_mut().ok_or_else(|| EngineError::Other(format!("layer {id:?} has no pixels")))
}

/// The active document's active layer, for `enabled` predicates.
pub(crate) fn active_layer_of(s: &Session) -> std::result::Result<&photostore_doc::Layer, String> {
    let d = s.active().ok_or("no document open")?;
    d.active_layer.and_then(|id| d.doc.layer(id)).ok_or_else(|| "no active layer".into())
}

/// Per-document editing state.
#[derive(Clone, Debug)]
pub struct DocState {
    pub doc: Arc<Document>,
    pub history: History,
    /// The primary ("key") layer: what single-layer commands act on. Always a member of
    /// `selected_layers` when set.
    pub active_layer: Option<LayerId>,
    /// Every selected layer in the Layers panel (⌘/⇧-click), in selection order. Like
    /// `active_layer`, selecting is not a history step, but undo and redo restore the layers each
    /// state targeted when the next step was taken; see [`DocState::selected_layers`].
    pub selected_layers: Vec<LayerId>,
    /// Anchor of ⇧-click range selection (the last plainly or ⌘-clicked layer).
    pub layer_anchor: Option<LayerId>,
    pub path: Option<String>,
    /// Confirmed still-image source format for implicit flat saves. None means the source bytes
    /// were not safely identified (or the document was created by a non-file workflow).
    pub flat_save_source: Option<photostore_codecs::Format>,
    /// An Affinity document (or its preview) must not acquire the native source as its Save path.
    pub source_read_only: bool,
    /// Increments on every change; UIs re-render when it moves.
    pub revision: u64,
    /// Authored edits/undo/redo only; timeline seeks and decoded preview swaps do not invalidate
    /// immutable timeline interval indexes.
    pub content_revision: u64,
    pub saved_revision: u64,
    /// Area changed by the latest revision (None = assume everything changed).
    pub last_damage: Option<photostore_geom::Rect>,
    /// Coalescing key of the latest history step (see [`Session::execute`]'s `coalesce` param).
    pub coalesce: Option<String>,
    /// Channels panel: targeted channel and eye toggles (view state, not history).
    pub channel_view: channel_cmds::ChannelView,
    /// Select › Isolate Layers: the Layers panel lists only these layers (empty = off; view state).
    pub isolated_layers: Vec<LayerId>,
    /// Present the active root as one page. Session view state, outside the document and history.
    pub notebook: bool,
    /// Painting symmetry preset or sampled path (tool state, not document pixels).
    pub symmetry: Option<symmetry_cmds::PaintingSymmetry>,
    /// Layers panel: layers whose effects list is collapsed under their row (the fx triangle;
    /// view state, not history). Effects lists start open.
    pub fx_collapsed: Vec<LayerId>,
    /// ⌥-click on a layer's eye (`layer.showOnly`): the layer shown alone and every layer's
    /// visibility before, so the next ⌥-click restores it (view state, not history).
    pub show_only: Option<(LayerId, Vec<(LayerId, bool)>)>,
    /// A floating selection (`select.float`): the cut piece and where it floats, until dropped
    /// (view state: the document is unchanged until `select.drop`).
    pub floating: Option<float_cmds::Floating>,
}

impl DocState {
    pub fn new(doc: Document, path: Option<String>) -> Self {
        let active_layer = doc.top_layer();
        let mut history = History::default();
        history.set_current_layers(LayerTarget { active: active_layer, selected: active_layer.into_iter().collect() });
        Self {
            doc: Arc::new(doc),
            history,
            active_layer,
            selected_layers: active_layer.into_iter().collect(),
            layer_anchor: active_layer,
            path,
            flat_save_source: None,
            source_read_only: false,
            revision: 1,
            content_revision: 1,
            saved_revision: 1,
            last_damage: None,
            coalesce: None,
            channel_view: Default::default(),
            isolated_layers: Vec::new(),
            notebook: false,
            symmetry: None,
            fx_collapsed: Vec::new(),
            show_only: None,
            floating: None,
        }
    }
    /// The selected layers in bottom-to-top document order, always including the active layer.
    /// Robust against stale state: ids no longer in the document are skipped, and if the active
    /// layer was changed without updating the set, the selection is just the active layer.
    pub fn selected_layers(&self) -> Vec<LayerId> {
        let Some(active) = self.active_layer else { return Vec::new() };
        let set: &[LayerId] = if self.selected_layers.contains(&active) { &self.selected_layers } else { std::slice::from_ref(&active) };
        self.doc.walk().into_iter().map(|(_, _, l)| l.id).filter(|id| set.contains(id)).collect()
    }
    pub fn is_layer_selected(&self, id: LayerId) -> bool {
        self.active_layer == Some(id) || (self.active_layer.is_some_and(|a| self.selected_layers.contains(&a)) && self.selected_layers.contains(&id))
    }
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }
    /// The path File › Save may write without opening Save As.
    ///
    /// Layered documents keep the existing extension-only policy. A flat source is eligible
    /// only when it is a writable PNG/JPEG and its document is still a single plain raster
    /// layer; otherwise saving it in place could silently discard editable data.
    pub fn default_save_path(&self) -> Option<String> {
        let path = self.path.as_ref()?;
        if self.source_read_only {
            return None;
        }
        if crate::file_cmds::saves_in_place(path) {
            return Some(path.clone());
        }
        let format = crate::file_cmds::flat_save_format(path)?;
        (self.flat_save_source == Some(format)
            && self.is_plain_raster()
            && photostore_io::can_save_implicit_flat(&self.doc, format))
            .then(|| path.clone())
    }

    /// Whether the document is exactly one visible, unmasked normal raster layer.
    pub fn is_plain_raster(&self) -> bool {
        let [layer] = self.doc.layers.as_slice() else { return false };
        matches!(layer.content, photostore_doc::LayerContent::Raster(_))
            && layer.visible
            && layer.opacity >= 1.0
            && layer.fill_opacity >= 1.0
            && layer.mask.is_none()
            && layer.vector_mask.is_none()
            && layer.effects.items.is_empty()
            && layer.effects.psd_raw.is_none()
            && matches!(layer.blend, photostore_color::BlendMode::Normal | photostore_color::BlendMode::PassThrough)
            && photostore_compose::channel_weights(layer, self.doc.mode).is_none()
            && !photostore_compose::blend_if_active(layer, self.doc.mode)
    }
    /// The targeted layers, as history stores them with each state.
    fn layer_target(&self) -> LayerTarget {
        LayerTarget { active: self.active_layer, selected: self.selected_layers.clone() }
    }
}

/// App-wide tool state that commands read (foreground colour, brush…).
#[derive(Clone, Debug)]
pub struct ToolState {
    pub foreground: [f32; 4],
    pub background: [f32; 4],
    pub brush: photostore_paint::BrushSettings,
    /// Brush presets (built-ins plus user presets; see `brush.presets.*`).
    pub presets: Vec<photostore_paint::BrushPreset>,
    /// Bumped whenever `presets` changes ([`Session::brush_presets_changed`]); the preset store
    /// syncs when it moves.
    pub presets_rev: u64,
    /// Mixer Brush paint carried between strokes.
    pub mixer: photostore_paint::mixer::MixerState,
    /// The coalescing key of the running `tools.setBrush` gesture and the brush before it, so the
    /// gesture journals as one call ([`brush_cmds::coalesce_journal`]).
    pub brush_gesture: Option<(String, photostore_paint::BrushSettings)>,
    /// Name of the preset the current brush was last picked from. Kept across later edits (the
    /// preset stays "the current brush" so `brush.presets.update` can overwrite it); cleared when
    /// the brush is reset or the preset is gone.
    pub current_preset: Option<String>,
    /// A layer mask is the edit target ([`ToolState::target_mask`]).
    pub mask_targeted: bool,
    /// The foreground/background pair of the edit target that isn't current: the layer pixels'
    /// colours while a mask is targeted, the mask's while the pixels are (#2166).
    pub other_colors: [[f32; 4]; 2],
}

impl ToolState {
    /// Photoshop's colour pair for a layer mask that has none yet: white foreground, black
    /// background (reveal-paint first).
    pub const MASK_COLORS: [[f32; 4]; 2] = [[1.0, 1.0, 1.0, 1.0], [0.0, 0.0, 0.0, 1.0]];

    /// Switch the edit target between layer pixels and a layer mask. Like Photoshop, the mask and
    /// the pixels keep separate app-wide foreground/background pairs: changing the target puts
    /// the current pair aside and brings back the other one, so colours picked while a mask is
    /// targeted are remembered for masks (#2166). The mask pair starts at [`Self::MASK_COLORS`].
    /// Returns whether the target changed.
    pub fn target_mask(&mut self, mask: bool) -> bool {
        if self.mask_targeted == mask {
            return false;
        }
        self.mask_targeted = mask;
        let [fg, bg] = std::mem::replace(&mut self.other_colors, [self.foreground, self.background]);
        self.foreground = fg;
        self.background = bg;
        true
    }
}

impl Default for ToolState {
    fn default() -> Self {
        Self {
            foreground: [0.0, 0.0, 0.0, 1.0],
            background: [1.0, 1.0, 1.0, 1.0],
            // Photoshop's Brush tool starts at 10 % Smoothing.
            brush: photostore_paint::BrushSettings {
                smoothing: photostore_paint::brush::Smoothing { amount: 0.1, ..Default::default() },
                ..Default::default()
            },
            presets: photostore_paint::presets::builtin(),
            presets_rev: 0,
            mixer: Default::default(),
            brush_gesture: None,
            current_preset: None,
            mask_targeted: false,
            other_colors: Self::MASK_COLORS,
        }
    }
}

#[derive(Default)]
pub struct Session {
    docs: Vec<DocState>,
    active: Option<usize>,
    pub tools: ToolState,
    /// Log of executed commands (for action recording and debugging).
    pub journal: Vec<(String, Value)>,
    /// Coalescing key of the command being executed.
    coalesce_request: Option<String>,
    /// Pixels copied with Edit › Copy / Cut (shared by all documents, like Photoshop).
    pub clipboard: Option<edit_cmds::Clip>,
    /// Complete editable visual clip snapshots used by the timeline clipboard.
    pub timeline_clipboard: Option<Vec<TimelineClipSnapshot>>,
    /// At most one uncommitted decoded presentation candidate, independent of authored state.
    pending_presentation:Option<timeline_cmds::PendingPresentation>,
    /// Native shell wakeup for completed preview preparation. Transient, never document data.
    preview_waker: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Editable audio clip snapshots used by the timeline clipboard.
    pub timeline_audio_clipboard: Option<Vec<TimelineAudioClipSnapshot>>,
    /// Clip appearance and animation attributes, independent of the complete-media clipboard.
    pub timeline_attribute_clipboard: Option<TimelineAttributeSnapshot>,
    /// Audio clip selection for the active document's timeline editor.
    pub timeline_selected_audio: Vec<u64>,
    pub timeline_selected_audio_document: Option<photostore_doc::DocId>,
    /// Keyframe clipboard is separate from both pixel and clip clipboard contents.
    pub timeline_key_clipboard: Option<Vec<Value>>,
    pub timeline_key_clipboard_document: Option<photostore_doc::DocId>,
    /// Layer › Layer Style › Copy Layer Style: effects, blend mode, fill opacity and the Advanced
    /// Blending switches.
    pub style_clipboard: Option<(photostore_doc::Effects, photostore_color::BlendMode, f32, photostore_doc::AdvancedBlending)>,
    /// Shape path context menu: copied vector fill and stroke styles.
    pub path_fill_clipboard: Option<photostore_doc::Fill>,
    pub path_stroke_clipboard: Option<photostore_doc::ShapeStroke>,
    /// Colour management: proofing state, monitor profile, display transforms.
    pub color: color_cmds::ColorState,
    /// Open Edit Contents documents and the smart objects they update.
    pub smart_links: Vec<smart_cmds::SmartLink>,
    /// Type › Save Default Type Styles: character and paragraph style new type layers start from.
    pub type_defaults: Option<(photostore_doc::text::CharStyle, photostore_doc::text::ParagraphStyle)>,
    /// Quick Mask Options (colour, opacity, colour indicates) used when entering Quick Mask.
    pub quick_mask_options: channel_cmds::QuickMaskOptions,
    /// Colour channel the running command may change (a single colour channel is targeted).
    color_restrict: Option<usize>,
    /// Edit › Preferences, keyboard shortcuts, menu and toolbar customisation (see `prefs`).
    pub prefs: prefs::PrefsStore,
    /// Edit menu state: Fade source, custom shape library (see `edit_menu_cmds`).
    pub edit_state: edit_menu_cmds::EditState,
    /// The pattern library (Window › Patterns; see `pattern.*`).
    pub patterns: pattern_cmds::PatternLibrary,
    /// Image › Analysis: Measurement Log and Select Data Points (see `analysis_cmds`).
    pub analysis: analysis_cmds::AnalysisState,
    /// Window › Gradients, Patterns (groups), Styles, Shapes, Tool Presets and Clone Source.
    pub presets: presets::PresetState,
    /// File menu state: Lock Slices, Image Assets, last Print / Save for Web settings, script
    /// event log (see `automate_cmds`).
    pub file_menu: automate_cmds::FileMenuState,
    /// Persistent brush preset store (desktop only; `None` keeps presets session-only, as in
    /// headless and test sessions). See `preset_store`. The same store holds the Actions list.
    pub preset_store: Option<preset_store::PresetStore>,
    /// Window › Actions. The list persists with the preset store when one is attached.
    pub actions: actions_cmds::ActionState,
    /// Gate for every command the session runs, including the ones a command runs on its own
    /// behalf and `actions.play` steps. Untrusted sessions (MCP, the control channel) install
    /// the same check a top-level request sees. `None` runs everything, which is what a local
    /// UI and `photostore-cli run` do.
    pub authorize: Option<fn(&str, &serde_json::Value) -> Result<()>>,
    /// Background jobs (see [`jobs`]).
    jobs: jobs::Jobs,
    /// Optional native application updater service. The web shell leaves this unset.
    pub update_service: Option<update_cmds::UpdateService>,
}

#[derive(Clone, Debug)]
pub struct TimelineClipSnapshot {
    pub layer: photostore_doc::Layer,
    pub ranges: Vec<photostore_doc::LayerTimelineRange>,
    pub tracks: Vec<photostore_doc::VisualTrack>,
    pub frame_states: Vec<(usize, photostore_doc::FrameLayerState)>,
    pub property_frames: Vec<(usize, photostore_doc::FrameLayerState)>,
    pub linked_audio: Vec<TimelineAudioClipSnapshot>,
}

#[derive(Clone, Debug)]
pub struct TimelineAudioClipSnapshot {
    pub clip: photostore_doc::AudioClip,
    pub track: photostore_doc::AudioTrack,
}

#[derive(Clone, Debug)]
pub struct TimelineAttributeSnapshot {
    pub layer: photostore_doc::Layer,
    pub range: photostore_doc::LayerTimelineRange,
}

/// Move item `i` of `v` to position `to`, clamped to the end. Returns where it went; `None` when
/// `i` is out of range.
pub fn move_item<T>(v: &mut Vec<T>, i: usize, to: usize) -> Option<usize> {
    if i >= v.len() {
        return None;
    }
    let x = v.remove(i);
    let to = to.min(v.len());
    v.insert(to, x);
    Some(to)
}

impl Session {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn documents(&self) -> &[DocState] {
        &self.docs
    }
    pub fn active_index(&self) -> Option<usize> {
        self.active
    }
    pub fn active(&self) -> Option<&DocState> {
        self.active.and_then(|i| self.docs.get(i))
    }
    pub fn active_mut(&mut self) -> Option<&mut DocState> {
        self.active.and_then(|i| self.docs.get_mut(i))
    }
    pub fn set_active(&mut self, index: usize) -> bool {
        if index < self.docs.len() {
            self.active = Some(index);
            let active_id = self.docs[index].doc.id;
            if self.timeline_selected_audio_document != Some(active_id) {
                self.timeline_selected_audio.clear();
                self.timeline_selected_audio_document = Some(active_id);
            }
            true
        } else {
            false
        }
    }

    /// Move the document at `from` to tab position `to` (clamped to the last), keeping the active
    /// document active. Returns its new index; `None` when `from` is out of range.
    pub fn move_document(&mut self, from: usize, to: usize) -> Option<usize> {
        let active = self.active().map(|d| d.doc.id);
        let to = move_item(&mut self.docs, from, to)?;
        self.active = active.and_then(|id| self.docs.iter().position(|d| d.doc.id == id));
        Some(to)
    }

    /// Add a document (from File → New, an import, etc.) and make it active.
    /// Preserve its identity unless another open document already owns it.
    /// Identity-dependent callers must read the admitted document at the returned index.
    pub fn add_document(&mut self, mut doc: Document, path: Option<String>) -> usize {
        // Persisted IDs can overlap the allocator, so check every replacement too.
        while self.docs.iter().any(|st| st.doc.id == doc.id) {
            doc.id = photostore_doc::DocId::fresh();
        }
        let mut st = DocState::new(doc, path);
        st.history.max_states = self.prefs.get().performance.history_states.max(1) as usize;
        st.history.max_bytes = self.prefs.get().performance.history_budget_bytes();
        self.docs.push(st);
        let i = self.docs.len() - 1;
        self.active = Some(i);
        self.timeline_selected_audio.clear();
        self.timeline_selected_audio_document = self.docs.get(i).map(|state| state.doc.id);
        i
    }

    pub fn try_close(&mut self, index: usize) -> Result<Option<DocState>> {
        self.try_close_with_discard(index, false)
    }

    /// Close a document after committing its Edit Contents child, or explicitly discarding it.
    /// The document and its links remain untouched when the close preparation fails.
    pub fn try_close_with_discard(&mut self, index: usize, discard: bool) -> Result<Option<DocState>> {
        if index >= self.docs.len() {
            return Ok(None);
        }
        smart_cmds::on_close(self, index, discard)?;
        if let Some(id) = self.docs.get(index).map(|d| d.doc.id) {
            self.cancel_jobs_on(id);
        }
        let d = self.docs.remove(index);
        if self.pending_presentation.as_ref().is_some_and(|pending|pending.document==d.doc.id){self.pending_presentation=None;}
        self.active = if self.docs.is_empty() {
            None
        } else {
            Some(match self.active {
                Some(active) if active > index => active - 1,
                Some(active) if active < index => active,
                _ => index.min(self.docs.len() - 1),
            })
        };
        let active_id = self.active().map(|state| state.doc.id);
        if self.timeline_selected_audio_document != active_id {
            self.timeline_selected_audio.clear();
            self.timeline_selected_audio_document = active_id;
        }
        Ok(Some(d))
    }

    /// Compatibility wrapper for callers that cannot surface a close error. A failed close leaves
    /// the document and all Smart Contents links open.
    pub fn close(&mut self, index: usize) -> Option<DocState> {
        self.try_close(index).ok().flatten()
    }

    /// Run a command by id with JSON params. Returns a JSON result.
    ///
    /// Any command accepts an optional `"coalesce": "<key>"` param: consecutive edits with the same
    /// key (and no other edit, undo or redo in between) share one history step, like Photoshop's
    /// single "Edit Type Layer" step for a whole typing session or one step per slider drag.
    ///
    /// Runs synchronously, including job-capable commands (see [`jobs`]; [`Session::start`] runs
    /// those in the background).
    pub fn execute(&mut self, id: &str, params: Value) -> Result<Value> {
        match self.dispatch(id, params, false)? {
            jobs::Started::Done(v) => Ok(v),
            // Not reached: inline dispatch never starts a job. Waiting is still correct.
            jobs::Started::Job(j) => self.wait_job(j),
        }
    }

    /// Is the command currently runnable? (drives menu enablement)
    pub fn is_enabled(&self, id: &str) -> bool {
        self.is_enabled_with(id, &Value::Null)
    }

    /// [`Self::is_enabled`] for a call with `params`: their `"target"` can enable a command, as a
    /// targeted layer mask enables Image › Adjustments › Invert on an adjustment layer (#780).
    pub fn is_enabled_with(&self, id: &str, params: &Value) -> bool {
        self.disabled_reason_with(id, params).is_none()
    }

    /// Why the command can't run now (None = it can): its own precondition, or a background job
    /// running on the active document.
    pub fn disabled_reason(&self, id: &str) -> Option<String> {
        self.disabled_reason_with(id, &Value::Null)
    }

    /// [`Self::disabled_reason`] for a call with `params`.
    pub fn disabled_reason_with(&self, id: &str, params: &Value) -> Option<String> {
        let Some(s) = commands::find(id) else { return Some(format!("unknown command `{id}`")) };
        self.precondition(s, &channel_cmds::inject_target(self, id, params.clone())).err().or_else(|| self.job_conflict(id, s.journal))
    }

    /// The command's own precondition for a call with `params` (their target filled in).
    fn precondition(&self, spec: &commands::CommandSpec, params: &Value) -> std::result::Result<(), String> {
        channel_cmds::filter_mask_target_enabled(self, spec.id, params)
            .or_else(|| channel_cmds::mask_target_enabled(self, spec.id, params))
            .or_else(|| video_cmds::keyframe_target_enabled(self, spec.id, params))
            .or_else(|| opacity_cmds::target_enabled(self, spec.id, params))
            .or_else(|| position_cmds::target_enabled(self, spec.id, params))
            .or_else(|| smart_transform_cmds::target_enabled(self, spec.id, params))
            .unwrap_or_else(|| (spec.enabled)(self))
    }

    /// Apply an undoable edit to the active document.
    pub fn edit<R>(&mut self, label: &str, f: impl FnOnce(&mut Document, &mut Option<LayerId>) -> Result<R>) -> Result<R> {
        let restrict = self.color_restrict;
        let recording_allowed = !self.prefs().disable_recording;
        let st = self.active_mut().ok_or(EngineError::NoDocument)?;
        let mut before = st.doc.clone();
        // Selecting layers is not a step, so the state this edit leaves behind targets what was
        // selected just before it (#1356): undoing a stroke keeps the painted layer active.
        let prior = st.layer_target();
        let mut doc = (*before).clone();
        let mut active = st.active_layer;
        let r = f(&mut doc, &mut active)?;
        doc.reconcile_media_assets().map_err(EngineError::Other)?;
        video_cmds::validate_linked_movie_edits(label, &before, &doc)?;
        // Painting or adjusting a smart filter mask changes the rendered layer cache. Refresh
        // inside this transaction so an unavailable linked source aborts the edit atomically.
        if smart_cmds::filter_mask_changed(&before, &doc) {
            smart_cmds::refresh_changed_filter_masks(&mut doc, &before)?;
        }
        if let (Some(k), Some(id)) = (restrict, active) {
            channel_cmds::restrict_to_color(&before, &mut doc, id, k);
        }
        video_cmds::canonicalize_authored_opacity(&before, &mut doc, label)?;
        video_cmds::canonicalize_edited_timeline(&before, &mut doc);
        // Recording is session/document state rather than an undoable canvas property.  Keep
        // the latest stream attached while the cloned document enters history.
        st.doc = Arc::new(doc);
        // Recording is not undoable and edits cannot replace it. Move the original stream to the
        // new document, leaving history without a reference so appending a frame does not clone
        // the entire frame index on every edit. In-flight snapshots may still share it.
        let previous_recording = Arc::make_mut(&mut before).recording.take();
        if let Some(current) = Arc::get_mut(&mut st.doc) {
            current.recording = previous_recording;
        }
        st.active_layer = active;
        fix_selection(st);
        channel_cmds::fix_view(st);
        // An edit that changes no pixels (a selection, guides, a layer's name) leaves the canvas
        // as it is; anything else recomposites the whole document unless the command reports
        // its own damage after this. A new lasso selection on a large document used to cost a
        // full recomposite (seconds on the CPU path, #1773).
        let unchanged = layer_multi_cmds::same_pixels(&before, &st.doc);
        let key = self.coalesce_request.clone();
        let st = self.active_mut().ok_or(EngineError::NoDocument)?;
        let same_coalesce = key.is_some() && st.coalesce == key && st.history.can_undo();
        let page = st.notebook_root();
        if let Some(current) = Arc::get_mut(&mut st.doc) {
            recording::capture_edit(current, &before, label, !unchanged, same_coalesce, recording_allowed, page);
        }
        let layers = st.layer_target();
        if key.is_none() || st.coalesce != key || !st.history.can_undo() {
            st.history.set_current_layers(prior);
            let mut history_before = (*before).clone();
            history_before.recording = None;
            st.history.record(label, Arc::new(history_before), layers);
            st.history.trim(&st.doc);
        } else {
            st.history.set_current_layers(layers);
        }
        st.coalesce = key;
        st.content_revision=st.content_revision.wrapping_add(1);
        st.revision += 1;
        st.last_damage = unchanged.then_some(photostore_geom::Rect::EMPTY);
        Ok(r)
    }

    /// Replace the active document's active layer without creating a history step.
    pub fn select_layer(&mut self, id: LayerId) -> Result<()> {
        let st = self.active_mut().ok_or(EngineError::NoDocument)?;
        if st.doc.layer(id).is_none() {
            return Err(EngineError::NoLayer(id));
        }
        st.active_layer = Some(id);
        st.selected_layers = vec![id];
        st.layer_anchor = Some(id);
        channel_cmds::fix_view(st);
        // Selecting a layer is not an edit: keep a clean document clean.
        let clean = st.saved_revision == st.revision;
        st.revision += 1;
        if clean {
            st.saved_revision = st.revision;
        }
        st.last_damage = Some(photostore_geom::Rect::EMPTY);
        Ok(())
    }

    /// Re-renders the pixels of type layers whose font arrived after they were drawn (the web
    /// build fetches served fonts on demand, `photostore_text::served`). The layers' model is
    /// unchanged, so this is no history step and leaves a clean document clean. Unknown documents
    /// and layers are skipped. A document a background job is computing from must not move under
    /// it: its layers are returned, to try again later.
    pub fn refresh_type_layers(&mut self, layers: &[(photostore_doc::DocId, LayerId)]) -> Vec<(photostore_doc::DocId, LayerId)> {
        let mut busy = Vec::new();
        let mut docs: Vec<photostore_doc::DocId> = Vec::new();
        for (d, _) in layers {
            if !docs.contains(d) {
                docs.push(*d);
            }
        }
        for doc_id in docs {
            let mine = layers.iter().filter(|(d, _)| *d == doc_id);
            if self.job_on(doc_id).is_some() {
                busy.extend(mine);
                continue;
            }
            let Some(st) = self.docs.iter_mut().find(|st| st.doc.id == doc_id) else { continue };
            let snapshot = st.doc.clone();
            let mut doc = (*snapshot).clone();
            let mut changed = false;
            for (_, id) in mine {
                if let Some(photostore_doc::Layer { content: photostore_doc::LayerContent::Text(t), .. }) = doc.layer_mut(*id) {
                    type_cmds::refresh(&snapshot, t);
                    changed = true;
                }
            }
            if changed {
                let clean = st.saved_revision == st.revision;
                st.doc = Arc::new(doc);
                st.revision += 1;
                if clean {
                    st.saved_revision = st.revision;
                }
                st.last_damage = None;
            }
        }
        busy
    }

    /// Refresh the active document's displayed linked-movie frame after a nonblocking cache
    /// completion. Preview surfaces are view state, so this preserves history and clean/dirty state.
    pub fn refresh_linked_movie_preview(&mut self) -> bool {
        let Some(id) = self.active().map(|st| st.doc.id) else { return false };
        if self.job_on(id).is_some() {
            return false;
        }
        // A paused timeline also receives decode/thumbnail completions while the user pans or
        // edits UI controls. Never do movie placement, CMS or Smart refresh on that UI thread.
        #[cfg(not(target_arch = "wasm32"))]
        if movie_cache::is_preview() && self.active().is_some_and(|st| st.doc.timeline.as_ref().is_some_and(|t| t.mode == photostore_doc::TimelineMode::Video)) {
            return timeline_cmds::refresh_current_preview(self).unwrap_or_else(|error| {
                movie_cache::note_error(error.to_string());
                true
            });
        }
        let Some(st) = self.active_mut() else { return false };
        let snapshot = st.doc.clone();
        let mut doc = (*snapshot).clone();
        video_cmds::sync(&mut doc);
        if layer_multi_cmds::same_presented_pixels(&snapshot,&doc){return true;}
        let clean = st.saved_revision == st.revision;
        st.doc = Arc::new(doc);
        st.revision = st.revision.wrapping_add(1);
        if clean {
            st.saved_revision = st.revision;
        }
        st.last_damage = None;
        true
    }

    pub fn preview_waker_installed(&self) -> bool { self.preview_waker.is_some() }

    /// Set before the first native presentation request. A shell can wake its event loop when
    /// preparation finishes, instead of discovering it at the next 16 ms polling boundary.
    pub fn set_preview_waker(&mut self, wake: Arc<dyn Fn() + Send + Sync>) { self.preview_waker = Some(wake); }

    pub fn undo(&mut self) -> bool {
        // A background job is computing from the current state: it must not move under it.
        if self.active_job().is_some() {
            return false;
        }
        let Some(st) = self.active_mut() else { return false };
        st.coalesce = None;
        let mut history_current = (*st.doc).clone();
        history_current.recording = None;
        match st.history.undo(Arc::new(history_current)) {
            Some((mut d, layers)) => {
                let recording = st.doc.recording.clone();
                // Save As changes file identity outside history, just like the saved path.
                if d.name != st.doc.name {
                    Arc::make_mut(&mut d).name.clone_from(&st.doc.name);
                }
                // Pixels this step can have touched, so the canvas recomposites only that
                // (it recomposited everything before).
                let damage = layer_multi_cmds::step_damage(&d, &st.doc);
                st.doc = d;
                Arc::make_mut(&mut st.doc).recording = recording;
                restore_target(st, layers);
                st.content_revision=st.content_revision.wrapping_add(1);
                st.revision += 1;
                st.last_damage = damage;
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        if self.active_job().is_some() {
            return false;
        }
        let Some(st) = self.active_mut() else { return false };
        st.coalesce = None;
        let mut history_current = (*st.doc).clone();
        history_current.recording = None;
        match st.history.redo(Arc::new(history_current)) {
            Some((mut d, layers)) => {
                let recording = st.doc.recording.clone();
                if d.name != st.doc.name {
                    Arc::make_mut(&mut d).name.clone_from(&st.doc.name);
                }
                let damage = layer_multi_cmds::step_damage(&st.doc, &d);
                st.doc = d;
                Arc::make_mut(&mut st.doc).recording = recording;
                restore_target(st, layers);
                st.content_revision=st.content_revision.wrapping_add(1);
                st.revision += 1;
                st.last_damage = damage;
                true
            }
            None => false,
        }
    }
}

/// Undo / redo: target the layers the restored state targeted, as far as they still exist.
fn restore_target(st: &mut DocState, layers: LayerTarget) {
    if layers.active.is_some_and(|id| st.doc.layer(id).is_some()) {
        st.active_layer = layers.active;
        st.selected_layers = layers.selected;
    }
    fix_active(st);
}

fn fix_active(st: &mut DocState) {
    if st.active_layer.is_none_or(|id| st.doc.layer(id).is_none()) {
        st.active_layer = st.doc.top_layer();
    }
    fix_selection(st);
    channel_cmds::fix_view(st);
}

/// Keep the layer selection valid after the document or the active layer changed: drop deleted
/// layers, and collapse to the active layer when a command made a non-member active.
pub(crate) fn fix_selection(st: &mut DocState) {
    let Some(active) = st.active_layer else {
        st.selected_layers.clear();
        return;
    };
    if !st.selected_layers.contains(&active) {
        st.selected_layers = vec![active];
    } else {
        let live: std::collections::HashSet<LayerId> = st.doc.walk().into_iter().map(|(_, _, l)| l.id).collect();
        st.selected_layers.retain(|id| live.contains(id));
        let mut seen = std::collections::HashSet::new();
        st.selected_layers.retain(|id| seen.insert(*id));
    }
    if st.layer_anchor.is_some_and(|a| !st.selected_layers.contains(&a)) {
        st.layer_anchor = Some(active);
    }
}

#[cfg(test)]
mod fill_layer_mode_tests;
#[cfg(test)]
mod pattern_mode_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod fx_mode_tests;
