# Implementation decisions

## 2026-11-02: Non-destructive video layer placement

Persist a backward-compatible static source-to-layer homography on video layers. Resolve each
resident or linked source frame through that placement before applying the existing timeline
translation, leaving source frames and movie backing untouched. Free Transform updates placement
for the whole video layer; selected-pixel transforms on video layers are rejected until the frame
mapping can represent them without modifying just the displayed cache. Raster painting on a
transformed video layer is also rejected until explicit rasterization, so source pixels are never
upsampled from the presentation cache. Linked masks follow the same transform, and placement
survives native save/load and layer property copies.

## 2026-11-01: Timeline source, clock, and derived-media completion

External media uses stable document-local source records with revision metadata, while timeline
placements remain editable layer/audio instances. Relink is explicit and compatibility-checked.
Project frame rate retains an optional rational alongside the legacy rate, and one source-time
mapping is shared by preview and export. The presentation path holds the requested current frame
until it is ready and rejects stale asynchronous completions; decode completion alone is not a
document edit.

Retained movie frames, timeline textures, and waveform bins share a 256 MiB accounted budget with
category caps of 160/64/32 MiB. At most two heavy derived-media jobs run at once; background work
leaves a slot for current-frame requests. These are retained-cache limits, not a process or GPU
memory ceiling. Optional disk proxies default off and are capped at 10 GiB. A current matching
proxy may be used for preview only; exports, rasterization/materialization, and clipboard copies
resolve original source media. Proxy frames are expanded to the source canvas dimensions, so lower
resolution proxies reduce image detail/decode work but do not reduce the layer's retained footprint.

Audio uses a bounded native 48 kHz stereo sample-clock path when the default device supports it,
with the existing streaming ffplay fallback. Export is tagged Rec.709 SDR by default and uses an
8-bit decoder intermediate; unsupported HDR conversion fails instead of silently clipping. H.264
MP4 requires an explicit background for alpha-bearing output. Affine Smart Object animation can be
baked to editable frames; perspective/warp remains outside this conversion.

These decisions describe the integrated source pass. The production build, focused tests, native
interaction/audio/export acceptance, and measured performance results remain pending. See the
[implementation plan](plans/video-timeline-completion-2026-11-01.md) and
[candidate receipt](releases/0.20.0.md).

## 2026-10-25: Selection-scoped Generative Fill context bar

The Generative Fill command keeps generation and provider validation in the shared engine, while
the native UI opens a compact, non-modal context bar anchored inside the active canvas. Cmd+K is
owned by Generative Fill; Settings remains available from its menu. The bar is transient per
document and closes when the selection is removed or the active document changes. Opening it may
check local setup, but does not start generation or send image data; sharing happens only after
Generate is explicitly chosen.

## 2026-10-25: File-backed linked movie storage

Movie imports retain the original canonical file source and persist source frame count, source FPS,
and trim bounds in native format version 2. The resident video frame vector holds at most the first
preview frame for this backing; logical timeline length comes from the source metadata. Requested
frames are decoded on demand through a bounded cache, with asynchronous UI preview and blocking
worker decoding for exports. Linked movie pixels are read-only in this pass so preview frames can
never be mistaken for authored edits; unsupported pixel/frame-stack edits require rasterizing or
converting first. Eager Frames to Layers remains capped at 512 MiB. This does not add proxy controls
or hardware acceleration. See [large video import](large-video-import.md).

## 2026-10-18: Provider-independent Generative Fill

Generative Fill belongs to the shared engine command registry. A versioned file contract supplies
the full composite, selection mask, crop, exact placement, and user prompt to a local Codex process
or a trusted custom adapter. Only validated, correctly sized output reaches an undoable top-level
raster layer; the original feathered selection is the final authority for coverage. Existing
layers remain intact. The provider owns inference and authentication. Untrusted automation cannot
launch providers or set executable preferences. See [the contract](generative-fill.md).

## 2026-10-11: Consolidated development watcher boundary

The default local edit loop uses one isolated `PhotoStore-dev` installation with incremental
shared-target builds and safe process restarts. It does not require a pull request or a bundle
reinstall for each edit, and it is not hot module replacement: open or unsaved documents and
recovery state defer a restart until a disposable demo document is saved or closed. Independent
goals use separate `PhotoStore-dev-<goal>` identities. Trusted `main` updates the consolidated
dev installation; production remains eligible only from a published, non-draft, non-prerelease
release whose tag resolves to its exact source SHA.

## 2026-10-11: Personal PhotoStore fork identity

PhotoStore is maintained as an independent private fork of PhotoCraft for personal use and workflows. The repository keeps original source history, authorship, licenses, notices, and attribution records, with no upstream sync relationship.

## 2026-10-11: Action-driven native recording

The recording milestone captures committed engine actions into bounded native document frames. It excludes undo, UI-only input, cursor/selection movement, and wall-clock sampling; fixes resolution and quality when a new canvas is created; replays and exports at 30 fps; and supports full or 30-second export. A 256 MiB encoded cap pauses recording until purge. Private layer marking affects future frames only, and imported or existing documents cannot reconstruct earlier recording progress. The 30-second selector uses an original deterministic visual-change heuristic and does not claim Procreate algorithm parity.

## 2026-10-11: 0.8.0 release pass scope

The completed 0.8.0 release grouped Audio, Smart Filter Masks, and the New Document Fix. Source implementation status was tracked independently from compiler, packaging, release, and reinstall evidence; further Photoshop backfill is outside that twelve-step release count.

## 2026-10-11: 0.9.0 mask, channel, and keyframe pass

The 0.9.0 source pass keeps mask transfer atomic and document-safe: copy and move use document IDs, inherited locks, copy-on-write copies, explicit overwrite, and one undo edit. Channel references use strings for mask properties and open-document indexes for channel sources. Keyframe Set/Delete uses typed pending values, document timeline bounds, target-aware guards, atomic persistence, and no-op detection. Compiler, packaging, release, and reinstall evidence are complete for this pass; broad UI acceptance and Photoshop parity remain unverified.

## 2026-10-11: 0.10.0 repeat and onion playback pass

Repeat counts remain persisted as bounded total plays, with `None` reserved for forever. Onion-skin
settings persist in native documents, while preview pixels are endpoint-bounded and capped by ghost
count, working resolution, buffers, and one composite texture; those preview pixels do not enter
exports or action recordings. The compiler, release, and install evidence are complete for this
pass; broad UI acceptance and Photoshop parity remain unverified.

## 2026-10-11: 0.11.0 Smart Contents reliability pass

Close and contents-save flows are fallible and child-first: dirty child commits propagate errors
before parent/tab cleanup, while Save/Don't Save/Cancel decisions retain document IDs and revisions.
Batch discard is bounded and strictly validated. Contents context actions remain explicit, and linked
child Save Contents embeds native contents without claiming external linked-file synchronization. The
0.11.0 compiler, release, and install evidence are complete; broad UI acceptance and Photoshop parity remain unverified.

## 2026-10-11: 0.12.0 recording default-off policy

New Document recording defaults off and resets its checkbox to false on each opening. Explicit API or
preset opt-in remains available, and existing stored enabled documents retain their settings and
frames. The source compiler gate and preview/screenshot evidence passed; commit, tag, final
build/publish, and install evidence are complete. The global disable control is not proof of
per-document enabled state.

## 2026-10-11: 0.12.0 post-install closing limit

The canonical 0.12.0 install passed the targeted default-off New Document flow. An older unsaved
0.11.0 document's quit prompt was canceled, but its process later disappeared during bundle
replacement; no force-kill or discard occurred, and no recovery artifact was found or compared.
This is an unresolved closing/recovery reliability limit, not a proven cause or a claim of recovered
artwork.

## 2026-10-11: 0.13.0 shortcut exchange draft

The native JSON shortcut format is stable version 1; the current exchange draft is a UI working
draft until accepted, not an unstable wire format. Exports may contain empty tombstones, imports are
explicit and do not apply automatically, and limits are 10,000 combined map entries plus alternate
keys, 32 alternate keys per binding, and 4 MiB. Shared tool keys are intentional; non-tool conflicts are
reassigned. Shift switching defaults true while preserving explicit false and mouse choice. Existing
KYS import remains supported; KYS export is not claimed.

## 2026-10-11: 0.14.0 close and timeline persistence scope

The 0.14.0 pass removes the application-quit bypass, resets close intent on Cancel, and targets
selective same-playhead post-edit video-surface and dense-property persistence before history/save.
The 33.04-second compiler gate, 5m32s preview build, native 8,314-byte demo proof, and targeted
captures remain complete. The earlier consolidated development compiler exited 0; its log is
`/private/tmp/photostore-0.14.0-dev-check-20261011.log`, but it predates and does not cover the new
namespace. The goal-specific compiler exited 0; log
`/private/tmp/photostore-0.14.0-goal-rc-check-20261011.log`. Three standard-only namespace tests
passed with zero failures; log `/private/tmp/photostore-build-rs-test-20261011.log`. The local RC
source is `08e285ea80ea160af9661596ceee9449b4122f8f`; its 5m22s development package is installed
at `/Applications/PhotoStore-dev-timeline-safety.app` with binary SHA-256
`5d677b261e2ddf7c281fbcf11fb4fd0458a3d5682db4cd4b219cabb439720168`. Focused runtime evidence is
`/private/tmp/photostore-dev-timeline-safety-repair-20261011/runtime-evidence.json`. Nine of nine
steps are complete: 1–6, 7, 8, and 9; the private branch push is complete at remote SHA
`da874a22738885cef9cee37094f6251a3fd65cfc`. The RC
uses `PhotoStore-dev-timeline-safety`,
bundle ID `ai.photostore.app.dev.timeline-safety`, and default macOS configuration
`~/Library/Application Support/PhotoStore-dev-timeline-safety`; production remains untouched.
No production tag, release, publication, or production reinstall is claimed. The allocation-free
sampler uses O(n) sortedness validation plus lower-bound lookup. The bounded pass is complete; the
overall Photoshop backfill remains active. The next bounded pass is ordinary-layer and Smart opacity
stopwatches on `/private/tmp/PhotoStore-opacity-animation-20261011`, branch `codex/opacity-stopwatch`,
in progress. The behavior remains bounded and evidence-gated;
no complete timeline persistence or Photoshop parity claim is made.

## 2026-10-11: 0.15.0 opacity stopwatch scope

The 0.15.0 pass uses sparse copy-on-write opacity keys with Linear/Hold interpolation, typed-property
auto-key, previous/next markers, UI static-disable confirmation (explicit direct API false deletes
without prompt), editable default-unassigned shortcuts, and native backward-compatible persistence.
It caps native state at 256 owned tracks, 100,000 keys total per document, maximum frame index 999,999
(timeline capacity 1,000,000 frames), and a 64 MiB estimated property-snapshot limit; Smart root
curves preserve parent state through unpack/group. Existing coupled video XY/opacity behavior is
implemented and unchanged. Only independent video-opacity stopwatch UI/migration, PSD temporal export,
audio acceptance, and full Photoshop parity remain future work. Engine/native and timeline-UI source
steps are implemented; the required compiler passed, log
`/private/tmp/photostore-opacity-app-check-20261011.log`. The local candidate package/runtime receipt
is complete, with no screenshot produced because the focus=false capture timed out; visual interaction
acceptance remains unverified. Candidate isolated identity is `PhotoStore-dev-opacity-animation` with
bundle ID `ai.photostore.app.dev.opacity-animation`; production remains untouched.

## 2026-10-10: Smart Object contents identity (#2163)

Smart Object instances carry a document-scoped contents ID separately from their layer ID. Normal duplicates preserve it; New Smart Object via Copy creates a new one. Contents edits update the matching instances together, retaining their individual placement and filters. Copies into another document remap contents IDs as a batch, preserving sharing within the copied layers without joining existing destination objects.

Native files persist this ID. Legacy embedded objects without an ID remain independent: identical file bytes do not prove that two objects were intended to share edits. Legacy nonempty linked paths and PSD source identifiers retain their explicit sharing relationship. PSD export keys embedded sources by contents identity as well as bytes, so independent equal-content objects stay independent.

## 2026-10-11: Native shortcut-file autosave (#4)

`shortcutFile` is an optional stored preference (serialized as `shortcutFile`) with an empty
default. The engine validates the path but performs no filesystem I/O; the native shell writes the
existing version-1 `photostore-shortcuts` JSON only after accepted shortcut changes are saved. The
native target must be absolute, end in `.json`, and use an existing parent directory. Export errors
remain pending for the bounded preferences retry and report that preferences themselves were saved;
the last successful `(path, encoded shortcuts)` snapshot is retained to avoid rewriting it for
unrelated preference changes. Existing preference files remain compatible because the field is
optional, and web shells leave the control unavailable when native persistence is unsupported.

## 2026-10-11: 0.16.0 independent Position animation development

Position animation uses a native optional `Layer.PositionAnimation` property. Missing data remains
backward-compatible; stored state is an applied Position anchor and value rather than a bounding-box
derivation. Keys use whole-pixel signed XY values bounded to ±1,000,000, frame indices through
999,999, and Linear/Hold
interpolation. Position has independent limits of 100,000 total keys and 256 tracks. Raster, Text,
Shape, and Smart layers are authorable; independent video Position and full Smart affine transforms
remain future work. Legacy video XY and independent Opacity behavior remain unchanged.

Movement updates the first owned Position ancestor, adding or updating a key when enabled and
changing static Position when disabled; unowned groups recurse, and a direct child move keys that
child. This prevents duplicate parent-wrapper and child-curve movement. Generic bounding-box
painting does not auto-key. First enable migrates legacy dense Position snapshots to bounded Hold
keys and reconciles
the baseline/current pose; re-enabling an existing track is a no-op. Disable or delete-last-key
freezes the playhead pose and clears owned keys. Smart conversion, Video-to-Frame, Frame-to-Video,
and destructive timeline operations preserve or clear ownership according to
[position-animation.md](position-animation.md), with atomic failure for unrepresentable empty or
clipped positional geometry.

The candidate uses the separate `PhotoStore-dev-position-animation` executable, settings, recovery
process, and bundle ID `ai.photostore.app.dev.position-animation`, with no registered file
associations. Development version remains 0.16.0. The baked source SHA is
`a4c52a3f2ec39e122ab5d145b6dd8b6b398b4316`, read from
`/Applications/PhotoStore-dev-position-animation.app/Contents/Info.plist` as `PhotoStoreBuildCommit`;
`fd414d2ed15c27ff323b19fcf6ae84351b3a4557` is exactly the base planning reference. The pass
has engine (2 steps), UI (2 steps), and delivery (4 steps) milestones. The source is frozen,
implemented, root-reviewed, compiled, packaged, installed, and runtime-tested for this local
delivery. Version is 0.16.0 development at `/Applications/PhotoStore-dev-position-animation.app`,
bundle `ai.photostore.app.dev.position-animation`, baked source
`a4c52a3f2ec39e122ab5d145b6dd8b6b398b4316`, and binary SHA-256
`6e9238d8d04954b4a1b611ebae16f711ceae74c47d719aa2df223cd218112b1d`. The final compiler/package
passed in 216.29 seconds; log `/private/tmp/photostore-position-animation-package-hierarchy-final-20261011.log`.
The runtime receipt recorded 69 requests, 69 responses, and 0 failures in
`/private/tmp/photostore-position-runtime-20261011-evidence/runtime.jsonl`; launch was
hidden/inactive/non-frontmost after helper-confirmed finished launching, and cleanup closed the
listener. Development branch checkpoint: `codex/position-stopwatch`. No screenshot/UI-pixel, Smart visual, external
PSD, or full-affine acceptance is claimed; the hierarchy source fix compiled but was not runtime-
tested for Smart hierarchy behavior.

## 2026-10-11: 0.16.0 independent video-opacity migration

Independent video opacity reuses existing owned tracks and leaves coupled video XY/opacity behavior
unchanged. The first enable preserves the legacy opacity curve and dense snapshots. Sparse legacy
curves with unique keys migrate to Linear interpolation; duplicate or dense legacy curves migrate to
bounded exact integer-frame Hold keys, including finite out-of-unit legacy alpha values, by retaining
raw interpolation before integer clamping. Migration is atomic and bounded at 1,000,000 frames,
100,000 owned keys, and 256 tracks, with non-finite or invalid input rejected. Sparse unique unit
keys retain future keys through Linear migration. After the dense extent, migration restores the
legacy/static value at frame extent when the extent is at most 999,999. The engine/UI implementation
is complete for this source pass. The baked source is `d66ddbcbed3989f66cb568b1f6d8f7f30fc9d464`.
The combined compiler passed in 45.07 seconds with exit 0; log
`/private/tmp/photostore-video-opacity-check-20261011.log` records 7 engine warnings and 1 existing
UI warning with no errors. The development package completed in 6m13s; build log
`/private/tmp/photostore-video-opacity-rc-build-20261011.log`. The installed candidate is
`/Applications/PhotoStore-dev-video-opacity.app` (`ai.photostore.app.dev.video-opacity`) with
executable SHA-256 `597d2e4da6e32cbaf12f0bcfb6db592ac70dc5dfbcdd9670f82250d0bcad89c6`. Installer
verification matched the hash and confirmed signature, ARM64 architecture, no document association,
no goal process, no default configuration, and no other applications touched. These installer results
were reported by root; the installed hash and bundle identity were independently read by root. No
standalone installer log was retained. The focused native runtime receipt passed on the installed
candidate: a fresh hidden launch reported PID 61599, the gate enforced finished launching, hidden,
inactive, and non-frontmost state, and the final flow produced 42 RPC responses, including one
expected rejection (`id18`, `timeline.addKeyframe` with owned opacity) and 41 successful responses,
before a clean quit with the listener closed. Screenshot and release evidence remain pending; the
development branch checkpoint is prepared on `codex/video-opacity`.

## 2026-10-11: 0.16.0 independent video Position development

Video Position persists canonical clip translation as `base_translation` plus the last rendered
`applied_translation`; frame snapshots use `video_position` rather than a source-frame bbox. The
owned Position track is independent from Opacity and uses whole-pixel Linear/Hold keys with bounded
100,000-key, 256-track, frame-999999, and ±1m limits. First enable migrates legacy placement at
integer frames with exact bounded Hold samples, rejects ambiguous dense bbox snapshots and owned
Position ancestors, and preserves raw XY for alpha-only operations. Rendering, seeking, source-frame
painting, save/reopen, and frame conversion use canonical offsets so motion is not baked into footage.
Destructive timeline operations freeze the visible pose into the base translation and preserve alpha.

At the source checkpoint on `codex/video-position`, based on
`2b93f6dd260291f9f49c8a5efda0698d3eb6cef8`, targeting `PhotoStore-dev-video-position` with bundle
ID `ai.photostore.app.dev.video-position`, compiler, package, install, and native-runtime evidence
were pending; the delivery receipt below records completion. Screenshot, PSD, Smart visual,
full-affine, release, and parity evidence remain pending. Future work includes animated Position
parents, full Smart affine support, and external PSD temporal acceptance.

## 2026-10-11: video Position delivery receipt

The `PhotoStore-dev-video-position` candidate is installed at
`/Applications/PhotoStore-dev-video-position.app` and was packaged at
`/private/tmp/photostore-video-position-rc-0.16.0-2c3fd1099/PhotoStore-dev-video-position.app`.
Bundle ID is `ai.photostore.app.dev.video-position`, version is 0.16.0 development, baked source
SHA is `2c3fd1099d516587b5893d08f2734832cbcd8751`, and the installed executable SHA-256 is
`514f390dba78eb664a8ebd904db076c820eba1c15e5bd6b727f9c73ab3c7f632`. The final compiler/package
passed exit 0 in 3m00s; installer and package logs are retained at
`/private/tmp/photostore-video-position-install-20261011.log` and
`/private/tmp/photostore-video-position-package-final-20261011.log`.

One corrected native flow passed with 107 requests and responses, 106 successes, one expected legacy
XY ownership rejection, and zero unexpected failures. It covered three in-app source frames,
including an empty frame, painted placement, opacity samples 1.0/0.4/0.5, save/reopen,
Video↔Frame conversion, alpha preservation, recording-off state, and disabled Position freeze at
[10,6] with zero keys. No screenshot, Smart visual, animated-parent, PSD, full-affine, release, or
full-product parity claim is made.

## 2026-10-11: 0.16.0 production release evidence boundary

The production candidate may combine independently documented earlier milestones, but evidence keeps
its capture version and source provenance. Historical 0.13.1 and 0.14.0 images are linked as such;
they do not substitute for 0.16.0 screenshots. Raster Position and video Position/Opacity captures
must be real, legible PhotoStore captures from disposable demo documents before the docs checkpoint
and immutable release tag. The 0.16.0 preview build is not a final production package and cannot
establish publication or production installation. Status labels remain separate for source
implementation, preview compilation, screenshot verification, and publication. Full Photoshop,
Smart Object, PSD, affine, and audio parity are not claimed by this release.

## 2026-10-11: 0.16.0 production build profile

Reserve the final production build for after the reviewed documentation commit and immutable source
tag. Use Cargo opt level 2, LTO disabled, one Cargo job, and offline dependency resolution so the
single required production package uses the existing local dependency cache and limits resource
pressure. The ad hoc macOS package is not notarized. Preview-build and screenshot receipts remain
separate from final source/package identity and publication evidence.

## 2026-10-12: Open issue sweep scope and evidence boundary

This sweep records five open issues from the complete repository inventory. Issues #7, #8, and #11
are bounded source fixes intended for closure only after their landed commit is on `main`: #7 keeps
the dedicated original toolbar icons for Fill, Pen, and Lasso; #8 gives Escape precedence to reset
the active canvas view after ordinary cancel, modal, and text-edit handling; and #11 serializes the
`tools.moveAutoSelect` preference, restoring the last on/off value with a default of `true`. Issue
#9 implements its selected/candidate source marker and transformed brush-region preview feedback,
with the canonical engine mapping, and is intended to close after the landed commit reaches `main`.
The supplied reproduction has Aligned enabled: that mode intentionally keeps a fixed
source/destination offset, so the source region follows the pointer after release. Normal
post-release slot math was equivalent before and after resolver cleanup, so this pass does not
claim a stale-source or post-release shift fix. Issue #10 is closed under the accepted fallback:
the current recording implementation remains off by default, and no capture, measurement,
benchmark, or enablement is added by this sweep.

Implementation, compiler evidence, runtime acceptance, and publication are separate statuses. The
integrated source commit `d4cd1c035d1e43a74ef4b594056e7cc71199b78e` passed the required command
`cargo check --locked --offline -p photostore --features dev-install` with the shared target,
single Cargo job, Rayon one, and `nice -n 10`; the receipt is
`/tmp/photostore-sweep-check-final-20261012.log`. The documentation follow-up does not change
compiled source and requires no rebuild. Manual runtime acceptance was not run. No issue is closed
from documentation alone, and no version bump, release, reinstall, screenshot, or UI-verified claim
is implied; live GitHub state is authoritative for source delivery and issue closure.

## 2026-10-11: 0.16.1 Free Transform pointer scaling

Free Transform corner and edge drags resize freely by default; Shift constrains proportions for
both handle types. The legacy scaling preference remains stored for compatibility but no longer
changes the visible pointer gesture. Lasso selection state continues to receive transform pointer
movement through drag and release.

## 2026-10-12: 0.16.2 bug-fix release preparation

The 0.16.2 source release carries the four delivered fixes from the open-issue sweep: dedicated
Fill, Pen, and Lasso glyphs; Escape reset for an idle canvas view while preserving cancel, text-edit,
and modal priority; Clone Stamp current hover/candidate sampled-region feedback with canonical
first-stroke mapping and the user-confirmed Aligned fixed-offset behavior; and serialized
`tools.moveAutoSelect` state with default `true` across the theme bars and Move tool presets.
Timelapse remains off by default under the accepted fallback: encoded frames can retain up to
256 MiB per document, raw RGBA8 frame sizes are approximately 7.91 MiB at 1920×1080 and 31.64 MiB
at 3840×2160 before other allocations, and no representative RSS measurement was run. No automatic
enablement is claimed.

The release source is version 0.16.2 for the ARM64 app and CLI artifact pair. The prior 0.16.1
screenshots remain historical and are not reused as 0.16.2 evidence. Source implementation,
compiler/build, package verification, installation, runtime acceptance, and publication remain
separate statuses; the final release transaction must produce the app and CLI once from one exact
source SHA before local installation and any authorized publication.

## 2026-10-12: 0.16.2 final delivery receipt

The 0.16.2 source is delivered on `main` and immutable tag `v0.16.2` at
`a7a2dd6c306d2f4ce33bd3a6fe87044cac03d520`. GitHub release
`RE_kwDOVDxG7c4YeXjs` is published at
https://github.com/akiyamasho/PhotoStore/releases/tag/v0.16.2. One combined ARM64 app-plus-CLI
release build passed in 12m12s using the shared target, one Cargo job, Rayon one, and `nice -n 10`.
The DMG SHA-256 is `c5750663625c9d1ad30986e8a98a0d15a0be781a670d919318b2df7e6e0fac8d`; the CLI ZIP
SHA-256 is `e93ae784bed80553f8452f85f419f5fc514cf3fecad70b9d0e04cfbaa09ffeea`; GitHub asset
metadata matched both digests and the checksum manifest.

The app is installed at `/Applications/PhotoStore.app` with executable SHA-256
`c6e2c3351e7685c3b23ff39e3c33cf6678c7d24dcfe01abb153f6efbfc6ad260`; the CLI is installed at
`/Users/computer/tools_bin/photostore-cli` with executable SHA-256
`26004fddb0e3ab810d5498740937f6fd5ab1d1fef5a61cf9b46e257a02e7dd85`. The previous app bundle is
preserved at `/Applications/.PhotoStore.backup.v0.16.2.1791810390.app`. Artifacts are ad hoc signed
and not notarized. The production app was not launched and no manual runtime, screenshot, or GUI
acceptance was run.


## 2026-10-18: Generative Fill boundary matching

Default gradient-domain boundary matching reuses the existing cancellable membrane solver. It
matches generated colors to the original composite on the selected region's inner boundary,
retaining generated texture and original selection coverage without touching preserved pixels.
A `seamless` boolean in provider preferences and command parameters exposes direct provider colors
when desired. Selecting the whole canvas has no preserved outer boundary and retains direct colors.


## 2026-10-18: Prompt-only Generative Fill and central setup

Provider, executable, adapter arguments, timeout, and boundary matching live in Preferences →
Generative Fill. The edit dialog contains only a prompt, plus an Open Settings link when setup
is incomplete or generation fails. A bounded background check verifies executable availability
and Codex sign-in without sending image data. Preferences opens over the prompt so returning
retains the draft; Check setup refreshes readiness after installation/sign-in.

## 2026-10-18: Native app update flow (issue #12)

The native app updater checks stable releases from the fixed `akiyamasho/PhotoStore`
repository through GitHub's API, using the existing authenticated `gh` CLI without
embedding credentials. Engine commands are `app.update.check`, `app.update.status`,
`app.update.prepare`, and `app.update.install`; the Help menu opens an update dialog,
where checks are user initiated. This implementation targets native macOS app installs.

Before replacing the app, the updater verifies the release checksum and requires a
strict signature check. It stages the incoming app, preserves user-set xattrs, modes,
and ACLs from the installed app while retaining the incoming content and signature,
then requests a clean quit before install. A recoverable backup supports rollback;
installation is refused while document tabs or jobs remain open. Workspace-limited
automation cannot invoke check, prepare, or install because those actions access the
network or install outside granted workspace authority; read-only status remains
available. The updater does not migrate macOS TCC/privacy identity grants; signing
changes may require renewed user consent. Source implementation is present; the
metadata helper's standalone synthetic harness passed three focused tests, engine/UI
checks passed, and native app compilation passed before a post-check cleanup later
removed a required mutable binding. The first release compile caught that regression;
the binding was restored before the tagged source was built. The GitHub download and
in-app updater UI remain untested; local artifact installation is documented below.

## 2026-10-18: 0.18.0 source preparation

Prepare PhotoStore 0.18.0 with the native in-app GitHub updater as the release scope. The updater
uses authenticated `gh` access to stable releases, checks the release digest and strict app
signature, and stages updates for the Apple Silicon macOS app. Preserve user xattrs, POSIX modes,
ownership, flags, and ACLs for matching paths or abort before replacement; retain incoming signed
contents, clean-quit/open-document safeguards, and a recoverable backup. TCC/privacy grants are not
migrated and a signing identity change may require renewed consent.

The workspace and lockfile declare 0.18.0. After correcting a missing mutable binding in the
check-start error path, the source build succeeded once at
`1da682ebd22981c39ef60b9df1d7ef12c3a4f04a`. The DMG, CLI ZIP, and checksum file were verified and
published under `v0.18.0`; see [release receipt](releases/0.18.0.md). The local helper installation
completed, metadata and strict signature checks passed, and a new app process was observed. The
GitHub download and in-app self-update flow remain untested.

## 2026-10-25: Smoothed brush path reconstruction

Brushes with smoothing enabled reconstruct a bounded centripetal cubic path after input smoothing
and before dab placement. This addresses polygonal joins left by sparse mouse or pen samples without
increasing smoothing lag. The aliased Pencil and zero-smoothing paths remain unchanged. Curve
flattening targets 0.25 screen pixels and emits no more than 256 chords per sample interval; the
live finish preview and committed stroke share the same generator.

## 2026-10-25: Stable macOS release signing identity

Production macOS packaging defaults to a persistent local PhotoStore certificate configured by
public metadata outside the repository. The package guard verifies the certificate fingerprints
and usable code-signing identity before Cargo runs; it does not create or rotate keys. Stable
certificate-backed signing and the unchanged bundle identifier/designated requirement give macOS a
consistent app identity across updates and reinstalls. The local certificate is not Developer ID
and does not provide notarization; ad-hoc signing remains limited to the development packager.

## 2026-10-27: Shared video timeline workflow (#23)

The video timeline uses a single time ruler above a vertically shared lane area. Video clip editing
continues to use the existing snapshot/gesture/commit path; still and Smart Object ranges use the
registry's `timeline.setLayerRange` command. Audio uses the timeline's shared duration/frame-rate
mapping and retains contextual editing. Position/Opacity authoring is collapsed by layer, and the
competing legacy video-keyframe editor is removed from the timeline without deleting serialized
legacy keys. Smart Object transform controls use engine-owned TransformAnimation commands. Frame
Animation remains a separate mode. The design references public CapCut and Adobe workflow
documentation. Property keys use dedicated lanes aligned to the shared ruler. Transform animation
uses the source-center pivot; perspective and warp are unsupported, and conversion to Frame Animation
is blocked while Transform animation is enabled. Manual acceptance remains outstanding. See
[timeline workflow](timeline-workflow.md).

Implemented on main in commit `0845e17150dfc42e947e5512bbb47b9557c4ea42`. The required
PhotoStore-dev build passed in 2m32s and launched the consolidated background runtime at
`0845e17150dfc42e947e5512bbb47b9557c4ea42-a0a88350d55a7359` with no pending reload. The extended
engine seek/save-reopen/undo/translation regression passed 1/1, and the native format animation
roundtrip passed 1/1. Manual UI acceptance remains outstanding. Transform animation supports scale
and rotation about the source center; perspective and warp are unsupported. An enabled Transform
track is edited through timeline controls and guards ordinary Free Transform. Disabled Transform
metadata is cleared only after a successful Free Transform. Frame Animation conversion is guarded
while Transform animation is enabled because key baking is unsupported. This development receipt
does not claim pixel or full-feature parity with public references or establish a production
release.

## 2026-10-27: Reopened timeline workspace overhaul (#23)

The earlier video timeline was rejected as visually cluttered and insufficient for familiar clip
editing. The replacement uses a compact toolbar, persistent visual-track rows, a pinned ruler and
track-control gutter, cached media-derived clip thumbnails, and selection-aware Properties in the
right dock. Audio waveform bins come from the engine's bounded background waveform cache; no
synthetic waveform is painted. The ordinary timeline no longer hosts per-layer value forms.

Timeline editor shortcuts are scoped to a direct timeline interaction and excluded from the global
Photoshop dispatcher, preserving those bindings for canvas work. The shortcut setup reuses the
existing preference store/export format. The selected-clip key pane supports multi-key selection,
dragging, deletion, copy/paste, persisted easing, and direct atomic value edits for Position, Opacity
and Transform keys. It also draws engine-sampled selected-channel value curves, with Alt-drag moving
and editing one key in a single history edit. Speed curves are editable through graph points and
frame/rate fields; the engine maps them for preview, export and linked audio. Main-track deletion,
trim and paste repack the Main row when the P magnet is enabled; non-Main ripple delete is not
implemented. Media-bin duplication and clip-attribute copy/paste use separate backend clipboards.
Alt-drag resizes paragraph text boxes around their center. These additions do not complete the whole
editing workflow. A searchable shortcut reference lists all 107 observed actions and
gestures, with a PhotoStore mapping for each assigned entry and no default invented for unassigned
entries. Remaining behavior gaps and implementation state are listed in [timeline workflow](timeline-workflow.md),
and issue #23 stays open pending manual visual, interaction and export acceptance.

Design reference: [CapCut desktop keyframe guide](https://www.capcut.com/resource/how-to-add-keyframes-in-capcut),
[CapCut keyframe animation](https://www.capcut.com/tools/keyframe-animation),
[CapCut split workflow](https://www.capcut.com/features/how-to-split-a-video-capcut-workflow-comparison),
[Photoshop timeline workflow](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/use-keyframes/create-timeline-animation-workflow.html),
and [Adobe Smart Object animation tutorial](https://www.adobe.com/learn/photoshop/web/animate-poster-text-images).
PhotoStore uses an original egui drawing implementation and copies no branded assets. The API and
implementation status are tracked in [timeline workflow](timeline-workflow.md); the required source
build passed, while the guarded runtime reload and manual UI acceptance remain outstanding.

Clip retiming preserves every key and timeline snapshot whose shifted frame remains representable.
When a hidden pre-clip anchor would move before frame zero, the edit removes only those negative
anchors, retains other hidden keys, and materializes the clip-start sample where needed. A severed
eased boundary segment is preserved at integer frames within the existing 100,000-key limit;
exceeding that limit rejects the whole edit. Only unrepresentable negative snapshot rows are
skipped. Undo restores the original document. Legacy Smart clips capture their original absolute
source clock before clip-local playback is materialized. Persistent visual rows are materialized
for document roots; descendant timing remains serialized without reopening collapsed group rows.

## 2026-10-27: timeline overhaul delivery receipt

At this checkpoint, the major timeline overhaul source was committed locally as
`5aa7c4a3566a3825bb1acb191e9279bd556dec21` and awaited explicit push approval. The user approved
publication on 2026-10-31; it is now on `main` through `43f0e2b6fe0ac67037f32d967f49bf10c19cc3ea`.
The required PhotoStore-dev build passed in 6m03s from that source SHA. Its built runtime is
`5aa7c4a3566a3825bb1acb191e9279bd556dec21-216e5754fdbb8689`. Guarded reload was deferred because
the existing PhotoStore-dev process has open documents; the new runtime remains pending and the
running app continues on its previous binary. No documents were closed by the delivery process.

During the implementation pass, these seven focused filters each passed 1/1: engine Main-track
delete/trim/retime and native roundtrip; document speed-curve source-clock integration; engine linked
audio source-clock schedule after split; cross-document group clipboard range/audio remapping; Smart
clip split/trim/move source-clock preservation; UI deletion focus scoping; and UI Right-arrow seek
focus. These results are implementation-pass evidence and are not represented as all having run on
the exact final source SHA.

The observed CapCut 9.5.0 macOS Shortcut 1 profile contained 107 entries across four categories;
the catalogue records 76 assigned entries, six gesture mappings and 31 unassigned/no-default
entries. It is a reference profile, not a universal preset. Perspective/warp animation and baking
Transform keys into Frame Animation are unsupported. Manual visual, interaction and export
acceptance remain outstanding, so issue #23 remains open and no full CapCut/Photoshop parity is
claimed. Detailed implemented behavior and known gaps are in [timeline workflow](timeline-workflow.md).

Left trims can restore retained source within timeline and source bounds. Preview and command edits
share `ClipPlayback::extend_left`, including curve-offset restoration and bounded first-speed
extension. Cross-document clipboard paste maps a source Main row to the destination Main row;
magnet mode controls repacking, and native files retain the one-Main-track invariant.

## 2026-10-31: Timelapse persistence inside PSD/PSB (#24)

Action-driven recording remains serializable document data. PSD/PSB saves now carry a versioned
PhotoStore payload in a standard `8BIM` image resource rather than requiring a separate recording
file. Resource ID 4001 is in Adobe's plug-in range; the exact name `PhotoStore.TimeLapse`, `PSTL`
signature, and payload version distinguish it from other plug-ins using the same numeric ID.
This is an original PhotoStore extension based on [Adobe's public PSD specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/).

The binary envelope stores small JSON settings and length-prefixed encoded frames and action
labels, retaining enabled state, optional errors, and layer privacy exclusions by exported PSD
layer ID. Privacy-only metadata does not enable or initialize recording. The native-format
recording validator is shared with this path; metadata size contributes to PSD/PSB selection.
Current supported metadata regenerates from live state so purging cannot restore stale history.
Unrelated resources and malformed/newer PhotoStore payloads remain opaque and preserved, with
warnings when a recognized payload cannot be loaded. Normal byte exports reject invalid live
recordings before writing a file. The low-level document-to-PSD model conversion retains its
existing warning-returning API.

No Photoshop-specific content is replaced or required for playback of the ordinary artwork.
Manual Photoshop open/re-save preservation and native UI acceptance remain unverified. See
[action recording](action-recording.md) for the storage and interoperability limits.

## 2026-10-31: Moving-input brush smoothing (#20)

The user's follow-up recording shows angular curved strokes at a reported 35% smoothing and reports
that drawing circles is unusable. The earlier curve reconstruction remains in place, but its input
filter treated every new pointer endpoint as a stationary target for the entire preceding time
interval. Synthetic substeps also reused the endpoint's timestamp and stylus values. Equivalent
movement could therefore change with event partitioning, before curve reconstruction ran.

For timed exponential smoothing, integrate the existing first-order filter against a linearly
moving pointer between consecutive samples. Preserve the existing smoothing strength with time
constant `-16 / ln(min(amount, 0.95))` milliseconds and interpolate stylus channels and time at each
bounded substep. This changes the filter's moving-input model; it does not invent missing native
pointer samples. Stationary catch-up, endpoint completion, pulled-string mode, and the untimed
fallback retain their existing contracts. Zero smoothing is unchanged; aliased Pencil strokes
continue to bypass curve reconstruction. The shared generator still owns live preview and
committed brush strokes.

The focused reproduction concerns equivalent timed paths and the severe drawing defect. Synthetic
path evidence does not establish native mouse/tablet input acceptance. The issue remains open until
the change is landed and the reporter's native drawing workflow is accepted.


## 2026-11-01: Require GPT Image design before feature/UI implementation

Before implementation begins for any new feature or UI bug fix, generate and inspect a GPT Image mockup/design, then save it with its exact prompt and provenance under `docs/design/<date>/`. Backend-only features still use a generated workflow/interface diagram. A prior screenshot or text wireframe alone is insufficient. This is a design workflow, not a user-approval or discretionary QA gate. If image generation is unavailable, research and specification may continue, but the affected implementation waits until a design can be generated. Pure non-UI bug fixes are outside this rule. Generated mockups are design references and never product screenshots or verification evidence.

The timeline request remains research/specification and design in this pass. The generated concept is recorded in [the design README](design/2026-11-01/README.md); the detailed proposal and unresolved implementation decisions are in [the timeline plan](plans/video-timeline-2026-11-01.md). Issue #23 remains open pending future implementation and manual acceptance.


## 2026-11-01: Direct local PhotoStore installation

The user replaced the consolidated dev-delivery policy with direct local overwrite/reinstallation of `/Applications/PhotoStore.app`. Routine delivery uses production identity and configuration with no `dev-install` feature, goal bundle, or dev watcher. Stage and verify the replacement, atomically exchange bundles, retain the previous bundle for rollback while a process may still use it, and preserve open documents/preferences/recovery. The owned legacy dev watcher was interrupted gracefully; its app process was not closed. Local CI remains disabled and must never replay a push/tag/release. Publication is separate from local installation; this session also explicitly authorizes the all-issue enhancements release, tag, push, and reinstall.


## 2026-11-01: Shared timeline presentation-time sampling and explicit ripple deletion

0.19.0 keeps the existing serializable layer/range/track data and command registry. Linked movie preview, thumbnails and export share a source presentation-time mapping that preserves interpreted FPS and trim, with native timestamps retained through a bounded single-frame decode. FFmpeg accurate seek alone can return the following frame early; the presentation path retains preceding-keyframe timestamps and selects the held frame, while legacy indexed frame-stack APIs remain intact. Nested Smart Object instances do not coalesce their independent source times. Canvas requests coalesce only for explicit namespaced consumers; current frames outrank queued thumbnails. The resident-frame cache remains 160 MiB, not a total-process memory guarantee.

`timeline.editor.delete` accepts optional `ripple: true`; default deletion is unchanged. Ripple edits operate atomically on track suffixes, preserve keys and linked audio, reject locked/out-of-range or inconsistent linked edits, and undo as one edit. Main-track magnet retains sole ownership of Main compaction. The UI exposes explicit mode/conversion labels and Ripple Delete actions; no screenshot or native visual acceptance is claimed.

## 2026-11-01: Complete timeline source architecture and exact presentation

PhotoStore 0.20.0 adds a document-owned external `MediaAssetId` catalog with source revisions,
fingerprints and stream metadata. Existing typed `LayerId` visual instances and audio instance IDs
remain the clip/link authority; sharing a source does not link all its placements. Native format v3
persists this catalog, rational project rates and affine frame snapshots, migrating v1/v2 paths and
timing. Older readers reject v3. Relink/sync/insert are bounded, undoable registry operations; native
archives may still save offline with retained references and the last preview.

The transport retains one exact pending decoded frame until ready, then catches up to the clock.
Cache completion revisions do not restart transport/audio or create authored history. Current-frame
work is prioritized; uniform forward requests use bounded decode windows. Shared RAII reservations
cap retained derived movie/Smart caches at 160 MiB, thumbnails at 64 MiB and waveforms at 32 MiB,
256 MiB total. This excludes document pixels, transient decode buffers and driver/process overhead.
Two derived decode slots allow at most one background job. Optional half/quarter disk proxies are
revision-bound, capped at 10 GiB, and never replace sources or satisfy missing-original output.

Native audio uses a bounded 48 kHz stereo CPAL callback clock when supported, with streaming ffplay
and monotonic fallback. Output and pixel-baking operations materialize originals; preview proxies
cannot become authored pixels through export, rasterize, merge/flatten/stamp or clipboard copy.
Affine Smart animation can convert between Video and Frame Animation while retaining editable
sources; perspective/warp animation stays guarded. Tagged SDR sources pass through working space
and Rec.709 output transfer/primaries/matrix; the decoder retains its 8-bit intermediate. Unsupported
HDR conversion fails explicitly. Transparent MP4 output requires an explicit background.

The fresh GPT Image workflow reference was generated and inspected before implementation. Five
engine/two format boundary checks passed, then the normal app and CLI were built once from exact
source `19ce7efbbfe4cdbc8df004bec3a77fb0b4353a46`, published and atomically installed. See the
[0.20.0 receipt](releases/0.20.0.md) and [architecture record](plans/video-timeline-completion-2026-11-01.md).
Native visual/input/audio-device acceptance and representative-project performance are unverified;
the 64×64 synthetic fixture's first cold request exceeded the proposed 250 ms goal. Issue #23 stays
open for user acceptance. The scheduler remains disabled/unloaded with no pending work; no resume
or build replay is permitted by publication or this documentation-only follow-up.

## 2026-11-01: Scalable preview and timeline authoring policy

The playback follow-up keeps one source-authoritative document and transport clock. A preview
decoder may retain a bounded sequential stream per consumer/source configuration and publish
timestamped frames independently; it may not substitute a stale timestamp after a seek or relink.
The UI clock continues to drive the visible timeline playhead and timecode while a pending exact
frame is decoded. Canvas/document `current` remains the last fully ready frame, shown with a
buffering state. Background thumbnails yield during playback. Exact export and authored pixels keep
their original-source and color contracts.

Derived media shares an evictable budget computed from the existing Memory Usage allowance and
physical RAM; caches have no fixed thumbnail partition. The computed budget is not a process-wide
memory cap. Remove the former 64 MiB rejection only from the four timeline snapshot-generation or
conversion operations, replacing it with checked accounting, the user-configured allowance,
cancellation, and atomic edit jobs. Keep unrelated codec/decompression and archive limits. The
recording frame allocation bound is derived from configured frame geometry, while the existing
256 MiB archive and 100,000-frame caps remain. Keep the 64-megapixel Smart affine guard until an
allocation-preflight/tiled rendering path can safely replace it. Format manifest/blob/total limits
remain separate and configurable through load options.

These source changes and the headless `media.performance.measure` diagnostic are documented in the
[0.20.1 release record](releases/0.20.1.md). Pre-change local CLI timings are not native playback
FPS. Eleven unique focused critical checks passed, including >64 MiB authored metadata with save/undo,
exact export/Smart boundaries, and 1080p/4K preparation under default and tight cache budgets.
The signed production build was published/installed as 0.20.1, but its pixel-diversity result
subsequently exposed repeated-frame cadence from timestamp rounding. Latency improved; native
acceptance and complete cadence were not established. A corrected follow-up is required.


## 2026-11-01: Preserve rational cadence across the nanosecond preview clock

The 0.20.1 production metrics exposed 120 distinct sampled frames from 180 requests of an actual
180-distinct-frame 30 fps fixture. Direct FFmpeg full-frame comparison confirmed repeated frames.
Nanosecond PTS rescaling followed by upward output-grid rounding must not turn sub-nanosecond
rescale error into a complete frame delay. Bias one nanosecond tick before upward rounding in
both sequential and bounded preview windows, retaining held-frame behavior outside the cache
clock's quantization boundary. Keep exact/manual sampling and original export separate. Compare
complete sequences against original indexed decoding at 30 and 30000/1001 fps, including seeks,
tail, VFR gaps and an earlier target; require complete fixture diversity in production evidence.
Latency alone cannot satisfy cadence acceptance. See [0.20.2](releases/0.20.2.md).

The additional cadence boundary check passed. Both final signed 180-frame production fixtures
retained all 180 distinct sampled frame hashes with one decoder each. Normal 0.20.2 was built,
verified, published and atomically installed from exact source `018567faf9ed2f2e181f6d05dc74ff6dd5542ffb`.
See the [delivery/performance record](releases/0.20.2.md); headless evidence does not establish native
UI/audio acceptance. Scheduler suppression continues through documentation-only delivery.


## 2026-11-01: Explicit layer destinations, deferred movies and direct canvas input

Cmd+R directly duplicates layers; macOS Cmd+Ctrl+R opens a stable-identity Copy Layer modal.
Destination insertion stays in the command registry, with atomic source-preserving edits and
cross-document media/Smart identity rebinding. Import dropped movies into the existing document
through queued DocId-bound jobs; preserve absent/Frame Animation timelines with a serializable
optional playback marker. Explicit Video activation builds ranges and linked audio from retained
catalog metadata in the same transaction, including complete default work-area extent.

Pan input must update the camera before rendering it. A secondary press owns brush-picker opening,
so pen hover jitter does not cancel a release-classified click; the opening event cannot dismiss
the popup or leave a stray paint gesture. Preserve resize/erase/layer-pick intent and sampled
stroke data. The [implementation record](plans/layer-input-workflows-2026-11-01.md) distinguishes
source implementation, focused data boundaries and pending native device acceptance.

Both focused data boundaries passed. Normal 0.20.3 was built, verified, published and atomically
installed from `e7de47f6b1103ee32f8bbb6b06daee8054c04473`. The running session was preserved.
Native shortcut/drop/pan/Cintiq acceptance remains manual; see the [release receipt](releases/0.20.3.md).

## 2026-11-01: Unified layer order, authored opacity and source-owned audio

Derive timeline row order from the Layers hierarchy instead of storage-order traversal; preserve
multi-clip track membership and timing. A direct static linked-video opacity edit acquires an
owned static opacity channel, preventing legacy per-frame property snapshots from reverting it
on playback while preserving untouched legacy/explicit animation.

Use optional serialized audio-track owner identities for per-source movie audio and lightweight
standalone audio layers; preserve legacy unowned tracks. Ownership must follow copy, delete,
undo and native serialization. Audio gain remains independent of picture opacity. Keep original
media and editable Smart Objects in one document model. Paused sequential decoder sessions share
estimated memory reservations and a bounded pool; two active workers remain the decode limit.
Performance measurements report all overlapping sources and exact evidence scope, without calling
headless preparation native playback FPS or claiming CapCut parity. See the
[layered-media plan](plans/layered-media-2026-11-01.md) and [0.20.4 receipt](releases/0.20.4.md).

Normal 0.20.4 was built once, measured with two/six overlapping 4K source paths, verified, published and atomically installed from `9fa1ffb6f38b70e4b3ec9ebdb5ba4203ef086cf5`. The stale-opacity regression and focused audio ownership/permission boundaries passed on the shipped binary; native GPU/display/audio performance remains unverified. [Delivery and exact evidence](releases/0.20.4.md).

## 2026-11-01: Bounded concurrent 4K pipeline and internal waveform bands

Fold linked audio into the video row; standalone sound gets one row. Waveform textures have bounded
retention and reuse during playback, avoiding cold source work and per-pixel shape reconstruction.
Use exact CMS byte ramps directly while constructing decoded RGBA8 tiles. Borrow direct-format
GPU tile bytes, and batch dense pages into bounded transfers; sparse edits and shared solid tiles
retain their existing paths. Choose 1/2/4 preview workers from available cores, partition the same
eight-session ceiling across the successfully started workers, and apply memory-based decode
admission with the existing foreground/background capacity floor. The media allowance is unchanged.

A CLI-only local `playback-bench` uses the production hardware compositor, waits for GPU completion,
supports paced deadlines, and checks a few final composed pixels against CPU reference. No GUI,
screenshot, per-frame CPU readback, hardware-decode claim or private preference mutation is involved.
The bounded original-resolution target and limitations are in the
[performance plan](plans/4k-performance-2026-11-01.md); final-source results belong in the
[0.20.5 receipt](releases/0.20.5.md).

Warm decoder-session reservations take priority over evictable derived frames within the existing shared target. Reclaim optional movie frames while pinning current requests before retiring a source process, so a warm frame cache cannot turn each later timestamp into a decoder restart.

Dense changing byte-compatible GPU pages pack directly into mapped COPY_SRC transfer buffers and encode buffer-to-texture copies in order with the render passes. The command buffer retains each allocation; existing staged-byte flushes bound in-flight work. This removes the full-page CPU temporary and queue-side recopy without reusing a buffer while commands may still reference it. Sparse/shared-fill paths remain available.

Forward lookahead keeps only three near-playhead timestamps per consumer, rather than repeatedly refilling a distant 16-frame horizon while other layers wait. A separate current-frame pin survives pending-job cleanup; pins expire after two seconds and are capped at 64 owners, refreshed on current requests and removed on source invalidation/cache clear. This prevents optional future-frame eviction from forcing sequential decoders backwards while keeping current-frame memory admission explicit. All requested timestamps remain validated.

The measured multi-source bottleneck after decoder stabilization was CPU upload/command encoding and repeated Content/Blend accumulator passes. Plain RGBA8 Normal stacks of two to eight sources now have a guarded one-pass FP32 path recognized from planner slot dataflow; Content and accumulated Stack values remain distinct, so isolated group opacity cannot be flattened incorrectly. Masks, effects, clipping, Lab/HDR/text blend flags, non-Normal modes and unsupported graphs retain the general renderer. Pipeline errors disable this optional path for the device. Dense mapped writes use row-major order and a single write-only mapping lookup.

Playback observation hashes up to eight spatially selected tiles per source using every sixteenth complete row, rather than hashing megabytes per source inside the paced loop. This changes diagnostic overhead, not decoded/uploaded geometry or output precision. Exact full encoded-frame fidelity and final GPU pixel-reference checks remain separate. Older throughput values with full selected-tile hashing are not directly comparable; phase timings and the explicit sampling metadata remain available.

Eligible native Normal-stack render calls use a 32 MiB-chunk StagingBelt, a host-sized 1/2/4-worker upload pool and 64 MiB submit thresholds. A cell has at most eight 16 MiB RGBA8 pages; the existing two-batch wait bounds work in flight, and a bounded wait for the previous pooled frame precedes arena reuse. Mapped views are dropped before finish-and-recall-on-submit; map failures abort the render rather than publish incomplete pixels. Public encode/Web paths keep direct uploads. Earlier page submissions overlap GPU work with later CPU packing without changing source data, shader precision or the media memory target.

Direct dense upload buffers also declare MAP_WRITE | COPY_SRC. The installed wgpu 30 source confirms that mapped-at-creation buffers without MAP_WRITE allocate a separate initialization staging buffer and copy it on unmap; explicitly mappable transfer buffers avoid that hidden copy in the non-pooled fallback as well.

Eligible native streams use 1024-pixel cells and 16 MiB submit thresholds, reducing the CPU lead-in before the GPU starts and the final batch tail. This changes transfer granularity, never pixel geometry. General plans restore their existing page size and invalidate page-keyed caches on transitions. Current and the next two requested frame keys remain pinned through pending cleanup; exact requests within that near window preserve its remaining suffix. The eight-source near window, paused decoder estimates and four in-flight frame reservations fit the unchanged default shared target; optional old frames are reclaimed first.

Apple Silicon Metal integrated adapters may request MAPPABLE_PRIMARY_BUFFERS when at least eight storage bindings are supported. Eligible full-canvas file-backed video stacks can then read packed RGBA8 directly from MAP_WRITE/STORAGE belt slices through a guarded FP32 Normal shader, avoiding intermediate buffer-to-texture copies. Source coverage is preflighted before allocation; sparse/partial-damage/complex/other-device paths remain on the portable renderer. Belt remapping waits until the last storage read completes. The same optional feature request is used by native UI and CLI measurement. This shares CPU-decoded inputs with the GPU; it is not hardware video decode or a resolution change.

Supported streams submit through a byte/count-bounded window (at most eight queued batches and a threshold derived from one eighth of GPU budget, clamped to 32–256 MiB). General refreshes keep the prior two-batch gate. This removes repeated early waits between small shared-memory cells while bounding arena growth and retaining a finite wait before buffer reuse. Playback motion observations concatenate the same selected rows in one reusable 128 KiB slab before BLAKE3, allowing vectorized hashing with identical digest semantics and lower diagnostic overhead.

Native profiling of the owned eight-source fixture found exact content-bounds scans dominating planner time on fresh full-size movie surfaces, particularly padded transparent rows. The planner now rejects its small-region optimization using conservative allocated tile bounds before scanning pixels when over half the canvas is allocated; this may draw extra transparent pixels for sparse large allocations but cannot omit content. Smaller surfaces retain exact clipping. Proxy-quality polling caches one settings snapshot for at most 250 ms, keyed by cache root; in-app persisted writes refresh it immediately. This removes per-layer per-frame settings-file opens while preserving bounded external-edit propagation. Final CPU reference pixels are computed after measured GPU playback, outside its timed callback. A full first-source sequential-preview encoded tile digest is collected during cold preparation before paced deadlines are anchored, separately from sampled motion hashes.

Known opaque 8-bit AVC/H.264 YUV preview streams carry RGB24 across the bounded FFmpeg pipe, reducing pipe traffic by one quarter, then reconstruct identical RGBA8 tiles with alpha 255. Unknown/alpha/high-bit formats retain RGBA; output-surface allocation bounds still use four bytes per pixel. The same transfer ramps fill tiles directly and other primaries/depths retain full CMS conversion. ffprobe pixel-format metadata is optional/defaulted for backward compatibility. Native export/indexed decoding remains unchanged, and complete first-frame preview tile hashes must match the prior RGBA reference before delivery.

Profiling the opaque path showed scalar RGB24 expansion dominating conversion workers. The no-LUT path now separates its branch from the pixel loop and expands four pixels per fixed 12-byte/16-byte block, with an exact 0–3 pixel tail; the transfer-LUT loop remains separate. This enables compiler vector/store grouping without unsafe code or changing pixels. A one-thread-per-source diagnostic performed worse, so decoder thread count remains unchanged.

The fixed byte-store expansion remained below the eight-source gate. Its opaque path now loads three little-endian packed words and expands them into four opaque RGBA words, reducing byte-wise load/store instructions while preserving channel order on every endianness. The mapped-storage-only source layout also preserves tile-major order: each complete source tile is copied once, and the shader addresses its tile/row/pixel explicitly. This eliminates hundreds of thousands of small row-copy calls per eight-source frame; portable texture uploads remain row-major. Existing whole-tile coverage, bounds, arena submission/completion and unsupported-plan fallbacks remain authoritative.

Software-only eight-source throughput reached 30.15 fps at normal app priority but failed paced cadence. A scoped VideoToolbox prototype on the same signed binary passed at 31.81 fps with 1.47 ms p95 paced lateness and 8/179 completions over 5 ms, retaining every original frame-zero encoded tile. FFmpeg debug selected `videotoolbox_vld`/`h264_videotoolbox`, establishing actual hardware initialization on the fixture. Apple Silicon opaque 8-bit H.264 4:2:0 sequential previews now request this backend, with one owned-stream software fallback at origin plus delivered/skipped raw frames times step. Both paths retain exact time filtering, CPU-accessible RGB24 output, RGBA tiles, shared budget and original export/indexed path. The hardware counters report attempts and explicit fallback, not a zero-copy claim. Final release measurements use normal process priority matching the installed app; Rust builds remain nice 10. Earlier nice-10 runtime measurements are not the release cadence result.

Normal 0.20.5 from `621e2401b1035b922b66576e9a6425fc6ca9b067` passed the eight-distinct-original-4K hardware compositor and paced 30 fps targets, then was verified, published and atomically installed from the same artifacts. [Exact evidence/scope](releases/0.20.5.md). Native display/input/sound-device acceptance remains manual; scheduler stays disabled.

## 2026-11-02: Focus-owned transport and asynchronous native video presentation

Remove the redundant source-import sidebar; Layers/clip context and existing place/drop commands own media. Space uses actual viewport/doc canvas focus, not pointer hover or the timeline's scoped shortcut owner; ordinary controls accept transport and text/modal input retains its keys. Active transforms precede Zoom/Rotate drag routing. Native presentation preparation uses one session worker with latest-request cancellation and content/navigation generation checks. GPU video refresh uses an isolated Resources/compositor, a separate published front texture, bounded latest work and a completed-result swap; never hold egui renderer resources across upload/render/GPU wait or CPU band fallback. Rebind tile groups on resource-layout transfer. GPU budgets are recomputed per content revision rather than per buffering paint. A persistent audio manager owns expensive mix scanning, devices, child processes and joins; handles cancel by generation and initial preroll waits for asynchronous readiness. Background work stays transient and never becomes authored document data. [0.20.6 scope and limits](releases/0.20.6.md).

Normal 0.20.6 from `e06c8ae5d66db99bf43b76a3a91b2f9b9c5a6508` passed its focused source/placement/native-round-trip/rasterize preservation check and was verified, published and atomically installed from the same artifacts. Native interaction acceptance remains manual. [Receipt](releases/0.20.6.md). Documentation-only follow-ups do not rebuild or move this source tag.

## 2026-11-02: Stable preview geometry and work-proportional preparation

Buffering status must never change timeline geometry. A paused timeline uses the same background presentation worker as transport; completion wakes the shell rather than waiting for periodic paint. Hidden ancestors, range timing and muted tracks share one movie-readiness predicate. Decoder worker affinity belongs to actual queued/running/warm ownership, with a fixed bound, and raw buffers circulate through four tokens within existing accounting. Eligible linked-video reductions decode at their placed preview dimensions while original placement/source data and explicit full-quality output remain authoritative. Pen secondary events use their event position/topmost layer, and late Hand chords cannot steal an active drawing gesture. [Plan and constraints](plans/smooth-preview-2026-11-02.md).

The unpublished first 0.20.7 candidate exposed a measured preparation regression: repeated exact pixel-bound scans dominated identity video playback. A targeted owned-workload profile confirmed the path; identity placements bypass both bounds scans and identity resampling while nontrivial transforms retain validation. [Failed-candidate evidence](performance/0.20.7-before.json) is preserved and publication waits for the corrected bounded target.

Whole-tile shared-buffer uploads use direct compositor-worker copies. Profiling the failed intermediate paced run showed repeated external-pool handoffs dominating transfer packing; row-repacking jobs retain parallel workers. This changes scheduling only, preserving mapped-range checks, source bytes and GPU math. [Intermediate evidence](performance/0.20.7-after-prepare.json).

Video transport wakeups align with project-frame boundaries instead of always waiting another 16 ms near the next boundary. This changes sampling opportunity only; source timing/audio clocks and Frame Animation remain authoritative.

The serial-copy experiment reached the average rate but missed deadline cadence. Cooperative upload batches supersede it: caller participation plus at most three ready helpers, job-count completion (no idle-helper barrier), bounded latest-batch metadata and per-caller ownership across concurrency, and complete mapped-copy teardown before submission. Row-repacking keeps Rayon. [Measured cadence failure](performance/0.20.7-after-copy.json).

The 0.20.7 paced correction distinguishes missing-current decode jobs from optional near-playhead refills. Workers service eligible urgent requests first and yield lookahead only to urgent work they can actually serve. Foreign worker queues and optional jobs must not globally suppress prefetch. The three-frame timestamp window, source timing, retained-memory ceiling and stable stream affinity remain unchanged.

Unpublished allocation experiment (subsequently reverted): complete opaque RGB24 tiles append converted bytes directly; partial tiles retain zero padding. This removes a redundant full-tile initialization without unsafe or uninitialized data. The mapped-storage compositor uses 8 MiB belt chunks for at-most-4 MiB source pages, reducing unused edge-cell initialization; other upload paths keep 32 MiB chunks.

The opaque-tile append and 8 MiB staging experiment regressed the actual paced workload and was reverted. Forward transport now waits asynchronously for the existing bounded near-playhead decode window before starting the playback/audio clock, with a 150 ms cap. Seek remains current-frame-only; low-memory or irregular media may start with their currently ready data at the cap. The production CLI measurement uses the same startup policy, retaining its original paced workload and target; startup wait is explicitly cold preparation.

Normal 0.20.7 from `7c17226b4e0989a55a32c963ae4f39b63afd1054` passed the focused placement preservation boundary and bounded eight-source original-4K paced measurement, then was verified, published and immediately installed from identical artifacts. Native input/scanout/audio acceptance remains manual. [Exact evidence](releases/0.20.7.md). Documentation-only follow-ups retain the immutable binary source tag and require no rebuild.


## 2026-11-02 — native playback, row gain and content-following duration

Video Timeline painting uses the same background presentation/composition path as playback. A live paint preview is identified by content revision and gesture family; the worker overlays only its captured paint target onto the newest prepared movie document. Texture publication occurs in the renderer callback, using the shared tile binding layout without rebinding; displaced resources retire on the worker. Same-frame back-buffer updates use cumulative stroke bounds. The UI consumes completed textures and keeps the previous completed frame while work is pending. Normal RGBA8 source-over stacks can stream up to 64 recognized inputs in batches of seven plus the previous accumulator; this is an optimization ceiling, not a document-layer limit or a throughput guarantee. Existing resident/staging limits and portable effect/format fallbacks remain.

Audio row volume is serialized independently from clip gain, defaults to 1.0 for older documents, and multiplies clip gain in preview/export. Row gain is 0..4 linear amplitude (Off, or -60 to approximately +12 dB in the UI); per-clip gain, fades and mute remain independent. Editing a legacy projected row separates its linked clips by owner while preserving their identities, timing and relative gains.

Video Timeline duration follows surviving timed ranges and audio ends after editor timing changes. New documents record explicit tail padding; legacy unclassified slack is preserved when first edited. Explicitly adding time reserves blank tail; content growth consumes that reservation and shrinking content preserves its remainder. Fit Timeline to Content removes the reservation. Extend Clips to Timeline End fills the current span without shifting it; videos remain source-bounded and still/Smart Object layers can hold. Off-clip keyframes and markers are retained. Custom work areas stay bounded; a full-span work area follows the new end. Frame Animation retains its separate duration semantics.

The [designs and focused native evidence plan](plans/native-playback-volume-duration-2026-11-02.md) distinguish native callback publication from CLI-only composition and from OS input/scanout acceptance. Release evidence is recorded in [0.20.8](releases/0.20.8.md).

## 2026-11-02 — Consumer activity and derived timeline thumbnails

Retained sequential movie decoders count a recent protected-window request as activity, including cache hits that queue no decode work. Keep the existing two-second inactive bound, shared memory policy and maximum eight resident sessions; no cap increase substitutes for reuse. Snapshot activity under the cache lock and retire processes after releasing it. Timeline thumbnail cache identity is separate from canvas presentation, so bounded aspect-preserving thumbnail decoding cannot be promoted as full-resolution canvas pixels. Original media and export are unchanged. Optional scalar media tracing is off by default and requires an explicit environment opt-in.

The [c150 native window candidate](performance/0.20.8-native-c150.json) improved decoder reuse and composition, but still failed cadence. The scheduling cause is separate from the cache-size policy: consumer-affine foreground workers also popped thumbnail jobs and could block behind the single background-decoder permit, leaving a required movie owner unable to run. Thumbnails now have one dedicated background worker and queued thumbnail work is suspended while native transport is active. The same shared decoder admission (at most four heavyweight decodes, one background) and memory allowance remain authoritative. In-flight thumbnail work finishes safely without occupying a foreground worker. Active transport suppresses new thumbnail work; pause/stop wakes it. This avoids creating a late-frame catch-up cycle during preroll/early playback.

Native publication counters remain ordinary scalar performance metrics. Bounded per-frame publication timing history requires `PHOTOSTORE_NATIVE_TIMING_TRACE=1`; decoder event logging separately requires `PHOTOSTORE_MEDIA_TRACE`. Both are off in ordinary startup and release installation. The owned native timing probe opts in explicitly; neither flag captures pixels or changes user preferences.

Forward native transport stages one next-frame document snapshot on the existing presentation worker while the canvas composes the current frame. Staging is not publication: it changes no document current frame, revision or history. The clock-due presentation consumes the validated snapshot. The single existing mailbox/generation guards bound work and invalidate it on authored edits/seeks; stale snapshots retire on the worker. No extra decode workers, frame window or memory allowance are added. This removes the serial decode/evaluate-then-compose start pattern that can push a near-budget frame late and trigger expensive raw-frame catch-up.


## 2026-11-02 — Compact native video frames

Eligible opaque SDR H.264 previews keep full-resolution limited-range NV12 planes through the native cache and Normal GPU stack. Original BT.601/709 conversion and existing transfer ramps run at composition; unsupported media/effects retain raster fallback. CPU readers lazily project RGBA, edits detach, and native serialization retains its existing raster format. Each surface clone owns its projection while sharing immutable planes; history counts resident planes and any realized projections without forcing allocation. Native/full-quality cache identities are separate, so export retains original RGB decoding. Compact cache windows retain at most eight frames within the unchanged shared allowance; decoder concurrency/session caps remain unchanged. This is neither zero-copy nor a throughput guarantee. See the [implementation plan and generated design](plans/compact-video-preview-2026-11-02.md). Native cadence remains pending acceptance before publication.

Compact-frame native probing exposed an identity boundary: cloned compact surfaces own separate lazy RGBA projections, so comparing projected tile pointers falsely treated unchanged linked movie pixels as edits and blocked painting on a separate drawing layer. Engine edit guards now compare immutable plane identity plus origin without creating projections; materialized edits still detach and fail the linked-source guard. GPU NV12 packing copies Y/UV rows and optional transfer ramps directly into one bounded mapped allocation, eliminating the temporary crop allocation and duplicate full payload copy.

Serial direct packing fixed drawing acceptance and reached 28.43 fps, but callback p95 remained 51.6 ms; normal active-window scheduling still exposed upload spikes ([evidence](performance/0.20.8-native-direct-before.json)). Compact Y/UV/LUT copies now reuse the existing cooperative upload pool across each bounded source batch. Allocation stays on the compositor owner; disjoint mapped ranges are packed by the caller and at most three existing helpers, with job-count completion before GPU submission. No decoder/session/memory limit or thread-pool allowance is raised.

The compact stack recognizer also permits exactly one NV12 source; its prior two-source lower bound accidentally routed a lone movie through generic RGBA projection. The single ordinary-raster path remains unchanged. Cooperative packing reached roughly 11 ms final composition/8 ms packing, but the inactive-window workload still showed live-brush publication gaps. Both online displays report asleep and an owned-process activation request did not make that application active. Foreground performance acceptance therefore remains open in #23; no synthetic/inactive-window or CLI result is represented as physical scanout or CapCut parity. [Evidence and limits](performance/0.20.8-native-assisted-pending.json).

## 2026-11-21 — Notebook View of existing layer stacks

A page is identified by its root layer ID. The Layers panel's top-to-bottom order is the notebook's reading order. Each open document owns its view mode, and the active editing layer determines the page. Rendering projects one root and its descendants, preserving their masks, visibility and locks. Navigation leaves document history and serialized data intact. Moving a page delegates to the existing undoable root-layer move. Saving and ordinary document export operate on the full layer tree. [Design](design/2026-11-21/notebook-view/prompt.md).

## 2026-11-21 — Canvas crop with linked video

A document crop clips video content to the canvas while retaining its frames. Canvas-origin changes translate resident frames or compose a translation into linked or transformed video placement, preserving playback alignment without changing position keyframes. Video content remains non-destructive even when cropped pixels are deleted from ordinary raster layers. Rotated crop with video layers is rejected before mutation until its animated placement can be transformed safely.

## 2026-11-23 — Move shortcut in the video timeline

Enable / Disable Clip has no default shortcut. The configured Move shortcut remains available after a timeline selection. In 0.21.4, other timeline assignments had priority when the timeline owned the keyboard. [Interaction design](design/2026-11-23/timeline-editing/prompt.md)

## 2026-11-23 — Tool shortcuts with a selected clip

Configured tool shortcuts take priority over conflicting video timeline bindings. A clip selection keeps its editing context while the user switches canvas tools. The same tool resolver handles primary shortcuts, alternates and grouped tools. Select and Razor have named buttons, and the shortcut reference identifies the tool assigned to each shared key. [Interaction design](design/2026-11-23/timeline-tool-priority/prompt.md)

## 2026-11-23 — Large mixed-media projects

Native project loading indexes archive entries and shares verified same-format tile storage within one load. Every logical reference still counts toward the format's existing limit. Decoded Smart Object sources use the existing media allowance and account for shared resident pixel allocations. Timed composite reuse excludes transitive linked movies. A frame with a pending linked movie can request other visible siblings before it yields.

For eligible Normal stacks above 64 sources, the GPU compositor evaluates the existing upload limits per rendering cell after removing source-over operations clipped outside that cell. Supported stacks extend to 256 sources. Static raster batches reuse resident textures and batches with compact video retain direct uploads when supported. A cell that exceeds the streaming allowance can use the general GPU renderer.

## 2026-11-24 — Window activation with mouse and pen

AppKit consumes the primary contact that activates the macOS editor. This handles mouse and tablet input before either reaches a canvas tool. The vendored egui-winit 0.36.2 bridge sets winit’s native first-mouse attribute at window creation. Once egui exposes this attribute through its viewport builder, the desktop app can set it directly. [Interaction design](design/2026-11-24/window-activation/prompt.md)

The first-mouse setting remains the AppKit fallback. For a primary contact delivered to a visible, inactive editor window, the AppKit event monitor now explicitly activates PhotoStore and makes the target window key. It consumes the associated press, drag, and release before they reach the editor. The canvas also stops tool input while unfocused and discards an interrupted live preview. [Issue #50](https://github.com/akiyamasho/PhotoStore/issues/50)

## 2026-12-12 — Background From Layer

The command reuses the persisted Background convention, an opaque raster at the bottom of the stack with transparency and position locked. It renders the selected top-level pixel layer in isolation over the current background color within the canvas, preserving layer identity and baking masks, effects and opacity into the result. The document transaction captures the pre-conversion layer for undo. A document with an existing Background or an ineligible selection disables the command.

## 2026-12-13 — Timeline track controls

`timeline.editor.setTrack` with an explicit track ID and properties but no layers edits that track independently of clip selection. Explicit layers retain assignment semantics and locked-destination protection; a bare track ID retains selection-based assignment. Lock, mute and name changes do not repack Main-track timing. Existing document fields and undo transactions remain unchanged. [Design reference](design/2026-12-13/timeline-track-controls/prompt.md)

## 2026-12-13 — Sequential video groups

Dragging a single timed clip to a clip edge uses one undoable `timeline.editor.insertVideoGroup` edit. A group uses existing visual track membership and clip ranges. The layer tree and compositing order stay intact. The destination sequence starts at its first clip and grows into available blank time before extending the project. Materializing implicit movie ranges keeps source duration separate from project duration. [Design and interaction notes](design/2026-12-13/video-group-drop/prompt.md)

## 2026-12-13 — Visual layer clips and movie export

Untimed visual layers display their existing full-project visibility as editable clips. The first timing edit stores the range. Audio rows keep their waveforms. [Design reference](design/2026-12-13/non-video-clips/prompt.md)

Linked movie imports bound declared sample counts by presentation duration at the source rate. Saved projects with a longer timeline hold the final sample beyond that duration. Eligible single-layer exports decode from the original, crop after RGBA conversion for exact odd-pixel origins, and stream the visible rectangle to the compositor. Nonlinear sampling and complex geometry retain the general path.

## 2026-12-13 — Timeline navigation and row insertion

Zoom is view state. Fit shows the project at 100% and leaves duration untouched. Wheel and pinch gestures anchor to the pointer. Keyboard and toolbar zoom keep the visible playhead in place or use the viewport center. Move previews may cross the old end and the existing move command commits the new duration. Explicit duration and Fit timeline to content remain available.

A cross-row body drag targets the closest visual clip across the destination lane. The clip midpoint selects before or after. Same-row movement retains narrow insertion targets. The existing Video Group command sequences individual layers on a shared row without reparenting the document tree.

## 2026-12-13 — Visual timeline snapping

Convert ten UI points to the nearest whole number of frames at the current scale for interactive moves and trims. The move command accepts an optional snapToleranceFrames parameter so previews and committed moves use the same distance. Omitting the parameter retains three frames for existing clients. Trims resolve a legal clip boundary before sending the exact frame to the trim command. The alignment guide is transient.

## 2026-12-19 — Agent workflows in 0.22.0

PhotoStore keeps editing authority in the existing engine registry. A headless MCP session holds explicit filesystem capabilities. A separate authenticated bridge can work in the live editor. The trusted local CLI can execute reusable JSON plans, including movie imports and exports, so a plan must be reviewed like a script. Client configuration and desktop listeners remain opt-in.

Vector ink uses existing shape layers and cubic control points. Pressure painting uses the raster brush. Cel holds use native frame visibility snapshots, and clip assembly calls the existing timeline editor so its source limits and audio handling apply. No interchange schema or duplicate project state was added. A batch has native undo steps and may stop after a successful prefix. Guard parameters on agent commands check the active document and revision in the current session. These values are not durable file locks.

Action capture remains off by default. The frame exporter reads the stored canvas edits and can shorten the sequence while preserving its endpoints. It never reconstructs drawing history from a finished image. Recorded frames are not evidence of who operated the editor.

## 2026-12-19 · Recording capacity and memory pressure

Keep the existing frame representation and 100,000-frame limit. Share one inclusive 2 GiB ceiling for encoded images between capture, native document validation and PSD/PSB metadata. Bound new work by the host memory estimate. Leave room for temporary copies, pause before expensive capture when necessary and refuse oversized loads explicitly to preserve the recording. Re-enabling capture after pressure clears keeps existing frames. See [recording behavior](action-recording.md) and the [workflow design](design/2026-12-19/recording-budget/README.md).

## 2026-12-20 — Current canvas opening for time-lapse video (#65)

The video exporter snapshots the document at invocation and uses recording framing and privacy
rules for a one-second hold and half-second dissolve. The intro counts toward the 30-second
cap. Full Length keeps every action. Replay, raw frame export and PSD history stay unchanged.

## 2027-01-01 — Duplicate a layer selection as a stack

Duplicate Layer (⌘R) and whole-layer Layer via Copy (⌘J) keep selected siblings together above the highest selected sibling in each parent. They preserve stacking order and select the copies in one undoable edit. A selected group already carries its descendants. Pixel selections retain the existing Layer via Copy behavior. With a selection tool and no pixel selection, arrows move selected layers by 1 document pixel or 10 with Shift. The shape icon is a view of the existing layer kind and adds no document data. See the [interaction designs](design/2027-01-01/selected-layers/prompt.md).
