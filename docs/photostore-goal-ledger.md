# PhotoStore goal ledger

Updated 2026-10-25. This is an operational ledger for the independent PhotoStore fork. It records evidence and next actions; it does not convert inherited menu wiring into behavior parity or claim that the product is complete.

Current handoff and remaining priorities: [handoff.md](handoff.md). Current published production receipt: [0.18.2 release notes](releases/0.18.2.md).

## Product and provenance

- Origin source: `git@github.com:storytold/photocraft.git`; original history, licenses, `NOTICE`, attribution records, and provenance are retained.
- Product identity: PhotoStore, with the independent executable/configuration/package identity already established in the repository.
- Established GitHub repository: private `akiyamasho/PhotoStore`, with `origin` as the only remote.
- Milestone references: `photostore-foundation-2026-10-10` at `d83f8323`; `photostore-animation-smart-objects-2026-10-10` at `06e736db`; `photostore-animation-media-2026-10-11` at `4019c6ce28966236e070a3d894a56c2968643820`.
- Icon direction: PhotoStore icon with the requested twist; keep the asset provenance row with the icon work.
- README/AGENTS direction: keep badges, install, run, and contributor guidance lean and operational.
- Branding release completed: tag `photostore-branding-2026-10-11` points to `e3703d4be2ceba37e04b81b2761f7b3acc27235b`; the [PhotoStore 0.6.1 release](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-branding-2026-10-11) contains the Apple Silicon DMG, CLI ZIP, and `SHA256SUMS`.
- Audio/video source commit `405d102f1ddc8f13ed7ae8b6ce8779db0c0f28ec` is pushed on `origin/main`; the earlier `287f7c94c065d37d3bdc177c3e44f28719490e84` is archived WIP. The integrated audio/clip milestone is documented in [audio-timeline.md](audio-timeline.md); it is compiler-verified and included in the packaged, installed 0.8.0 release.
- Photoshop-facing scope: timeline/frame animation and Smart Objects are first product priorities, while the inherited feature surface remains evidence to audit rather than a completeness claim.

## Evidence rules

- `docs/parity.md` currently reports 627/627 menu items live. This measures command dispatch only; it does not establish Photoshop behavior, interaction quality, file fidelity, or user readiness.
- `docs/roadmap.md` records a historical caution that menu and feature-surface counts overstate behavior parity, and identifies AI, missing tools, professional workflow depth, and the plug-in ecosystem as major gaps. Do not carry its historical aggregate estimate forward as a current PhotoStore measurement.
- `docs/scorecard.md` is inherited historical evidence and a useful signal for areas to revalidate; its PhotoStore labels and measurements are not independent PhotoStore evidence. Revalidate each claim before treating it as current PhotoStore status.
- `docs/animated-smart-objects.md` records implemented child-timeline persistence, playback synchronization, bounded caches, nested refresh limits, and transform reset; its stated gaps remain open.
- A milestone is `implemented` only when the behavior and persistence path are present in the source of truth. `unverified` means code exists but acceptance evidence is missing. `pending` means the capability or integration is still absent.

## Integration evidence (2026-10-11)

- All-targets Cargo check passed after the source repairs, including compiler coverage for the documented timeline, Smart Object, KYS, and native media paths.
- The exact external KYS API integration checks passed 3/3; the KYS library checks passed 4/4.
- The 8×8 MP4/MOV/WebM media smoke passed 1/1 for colors, frame order, range selection, cancellation, and alpha handling.
- The new Smart appearance regression passed 1/1, and the post-repair engine check passed.
- The exact Photoshop fixture imported 152 primary rows, 3 alternates, and 51 nonempty tool keys. Unknown scripts, Bridge, Smart Object, filtering/minimize/hide, and UI-only candidates are reported rather than silently substituted.
- These are compiler/function and targeted integration results. They do not establish visual UI QA, Photoshop behavior parity, or full PSD/external-format compatibility.
- Release record: annotated tag `photostore-animation-media-2026-10-11` was pushed at `4019c6ce28966236e070a3d894a56c2968643820`.
- Published prerelease: [PhotoStore 0.6.0 prerelease](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-animation-media-2026-10-11) includes the Apple Silicon DMG, CLI ZIP, and `SHA256SUMS`; artifacts are ad hoc signed and not notarized.
- The existing `0.6.0` release record and tag `4019c6ce` remain historical; the completed `0.6.1` branding release supersedes it for the current product identity.
- Branding release integrity: the ARM64 build and package checks passed for bundle ID, version, baked SHA, icon, licenses, strict signatures, and checksums. The artifacts are ad hoc signed and not notarized; no broad visual QA or new feature tests were run.
- Local install record: `/Applications/PhotoStore.app` version 0.6.1, bundle `ai.photostore.app`, installed with the matching source SHA; strict signature validation passed, startup was confirmed, and the app remains open as PID 54840. The previous app backup is preserved at `/private/tmp/photostore-reinstall-20261011.qcBCXU/previous-PhotoStore.app`.
- This release record does not claim full visual or Photoshop acceptance; the remaining Photoshop scope and active goal are unfinished.

## Historical 0.7.0 action-recording milestone

Action recording was the 0.7.0 milestone, ahead of further animation backfill. Its scope and
constraints are documented in [action-recording.md](action-recording.md). Compiler verification
passed with the locked offline native targets, and the prerelease is published and installed; broad UI
acceptance, native visual QA, and parity remain pending. The full Photoshop scope remains active and
unfinished.

The compiler check passed with `cargo check --locked --offline -j1 -p photostore -p photostore-cli
--features heif`; the final result is recorded in `/private/tmp/photostore-recording-check-20261011-final.log`.

The annotated tag `photostore-action-recording-2026-10-11` points to
`56aede3295b1e344b709c79043ef608a1b21e855`. The [PhotoStore 0.7.0 prerelease](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-action-recording-2026-10-11) is published with the ARM64 HEIF DMG, CLI ZIP, and two-entry `SHA256SUMS`; artifacts are ad hoc signed and not notarized. Package integrity passed for bundle ID, version, exact SHA, icons, licenses, strict signatures, and checksums.

The DMG is 26,112,401 bytes with SHA-256 `bb76f515c58434e7974db115ff9298893176d82179c543081d52b3ae76a9af2f`; the CLI ZIP is 16,145,049 bytes with SHA-256 `81f662080e85e988d41f69bdc38257a823db2651e9e5e4164ea961288f249d67`.

Installation record: canonical `/Applications/PhotoStore.app` is version 0.7.0, bundle `ai.photostore.app`, binary SHA-256 `84103a6c087c2ee786e4b785f48e72e9fa3c2424a21b3abc5aa8e2ce4d5067f`, and source SHA `56aede3295b1e344b709c79043ef608a1b21e855`; strict signature validation passed, the canonical executable started as PID 36046, and startup was confirmed. The retained old bundle is `/Applications/PhotoStore-0.6.1-recovery-20261011-111423.app`; the previous-app backup is `/private/tmp/photostore-reinstall-0.7.0-20261011-111423/previous-PhotoStore-0.6.1.app`.

The prior 0.6.1 process (PID 57432) remained alive with its artwork untouched after a native save stalled in the final directory. The attempted target `/Users/computer/Desktop/dev/PhotoStore/recovered-artwork/Untitled-1-before-0.7.0-20261011-110908.pcraft` has not appeared, so no artwork recovery or backup is claimed. The sample log is `/private/tmp/photostore-save-stall-20261011.sample.txt`; it shows the save blocked in `photostore-job-1 save_file → atomic_write_with → sync_dir → File.open → open`, with no TCC prompt.

## Historical 0.8.0 release pass

The completed 0.8.0 release combined Audio, Smart Filter Masks, and the New Document Fix. Status is explicit:

1. Recording release installed — complete as the historical 0.7.0 milestone; the 0.8.0 release below is also historical, with 0.9.0 now current.
2. Audio source integrated and pushed — complete (`405d102f1ddc8f13ed7ae8b6ce8779db0c0f28ec`).
3. New Document Fix — implemented, compiler-verified, and confirmed after reinstall with a normal 64×64 recording document creation.
4. Smart Filter mask engine — implemented, compiler-verified, and included in the 0.8.0 release.
5. Smart Filter mask UI — implemented, compiler-verified, and included in the 0.8.0 release.
6. Movie reload/audio reprobe and split-envelope fixes — implemented, compiler-verified, and included in the 0.8.0 release; arbitrary split-segment replacement remains open.
7. Native compiler gate — complete; the earlier gate exited 0 in 30.41 seconds, and the final live-mask/target-aware gate exited 0 in 4.27 seconds. Final log: `/private/tmp/photostore-smart-mask-newdoc-check-20261011-final.log`.
8. Documentation and version update — complete for 0.8.0.
9. Commit and push — complete at source commit `711e73995ac23b5a408a6a07e458ebfc3df91d12`.
10. Tag — complete: `photostore-animation-smart-masks-2026-10-11`.
11. Build and publish release — complete as the published 0.8.0 prerelease.
12. Reinstall and confirm New Document creation — complete. After reinstall, the native app showed `Untitled-1 — PhotoStore`, `64 px ×64 px (72ppi)`, Background on, and `Untitled-1 @200% (RGB/8)` with no unknown `recording` parameter error; the blank document was left visible.

The 0.8.0 source/tag is `711e73995ac23b5a408a6a07e458ebfc3df91d12`. The [published prerelease](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-animation-smart-masks-2026-10-11) contains the ARM64 DMG (26,309,368 bytes, SHA-256 `b91990e7164d6114199a6aa6fe7d258cecec5469765c1634ce05b6e0094f875e`) and CLI ZIP (16,277,058 bytes, SHA-256 `1d52d4c8a671cd8a2b16ea68401196db4738609458df739c30c0d8de7777c198`); `SHA256SUMS` is 206 bytes and contains only those two entries. The optimized build completed in 5m24s on 2026-10-11 UTC; its log is `/private/tmp/photostore-0.8.0-build.log`. Artifacts are ad hoc signed and not notarized.

The canonical `/Applications/PhotoStore.app` is version 0.8.0 with bundle `ai.photostore.app`, strict signature validation, binary SHA-256 `40d09d7cf3a0374a5debc933d268ccdc9ce0894304228d381e5e0657f88168fa`, and running PID 86439. The previous app backup is `/private/tmp/photostore-reinstall-0.8.0-20261011-115045/previous-PhotoStore-0.7.0.app`; the retained recovery sibling is `/Applications/PhotoStore-0.7.0-recovery-20261011-115045.app`. No artwork save or recovery is claimed.

Further Photoshop backfill is the next pass and is outside this twelve-step count. Exact UI parity,
unknown PSD filters, audio latency/master-clock behavior, and broader acceptance remain unverified;
the 0.9.0 mask transfer and Channels implementation is tracked below.

## Historical 0.9.0 mask, Channels, and keyframe pass

This source pass follows the installed and published 0.8.0 release. The 0.9.0 release pass is now
complete:

1. Public specification and architecture — complete.
2. Mask transfer engine — implemented: same-document ID guards, inherited locks, copy-on-write copy,
   default no-overwrite, one atomic undo edit, and self no-op.
3. Filter-mask channel sources — implemented for selection, Apply Image/Calculations, and duplicate
   alpha channels, with document-index channel sources and document-ID mask/property guards.
4. Mask transfer UI — implemented for plain move, Option copy, named destinations, overwrite prompt,
   and preserved thumbnail modifiers.
5. Channels UI — implemented for the temporary Filter Mask row, scoped normal target, overlay/gray
   eyes, footer load/delete, and ordinary-channel exit from filter view.
6. Video keyframe command/UI repairs — implemented for typed pending x/y/opacity values, document
   timeline bounds, target and lock guards, atomic Set/Delete, and no-op handling.
7. Compiler gate — complete; the initial rerun passed in 12.18 seconds and the final transfer-chooser gate passed in 3.71 seconds. Final log: `/private/tmp/photostore-mask-channels-keyframes-check-20261011-final.log`.
8. Version and documentation — complete; version 0.9.0 is prepared.
9. Commit and push — complete at source commit `3c905b47444cb71a9137572859d7a84cdffdb125`.
10. Tag — complete: `photostore-mask-channels-keyframes-2026-10-11`.
11. Build and publish — complete as the published 0.9.0 prerelease.
12. Reinstall and confirmation — complete; the canonical 0.9.0 app passed strict signature validation and started successfully. The prior 0.8.0 app was retained cleanly.

Empty Copy/Move menus, the palette, and assigned shortcuts open the named-destination chooser. A
captured document ID works across tabs; no-eligible-destination errors are explicit; transfer IDs
are limited to known values; overwrite defaults false; failures retain the form with an inline
`status_error`, and success closes it. Remaining scope includes general sparse tracks, stopwatches,
full transform/style controls, transitions, groups, exact audio master-clock synchronization,
coalesced external key-edit refresh, and broad UI/Photoshop acceptance. The 0.9.0
mask/Channels/keyframe release is historical. No new broad QA or Photoshop parity claim is made.
The prior 0.8.0 targeted 64×64 New Document confirmation remains historical
evidence.

The immutable 0.9.0 source/tag is `3c905b47444cb71a9137572859d7a84cdffdb125`. The [published
prerelease](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-mask-channels-keyframes-2026-10-11)
is an ARM64, ad hoc signed, not notarized build. The DMG is 26,334,832 bytes with SHA-256
`6441ca5f6636b2f517cdda0a7eff3201b6a02627ffe5a06e1998db14a13c7c2d`; the CLI ZIP is 16,278,953
bytes with SHA-256 `8662222462dcaf7d7bbdc0cab147f72badd07267864e57bc3c3c7405a50273f0`.
`SHA256SUMS` is 206 bytes and contains exactly those two assets. The build log is
`/private/tmp/photostore-0.9.0-build.log`.

The canonical `/Applications/PhotoStore.app` is version 0.9.0 with bundle `ai.photostore.app`,
binary SHA-256 `cecb44e45488e0f82c61c11b8579f1aef7a0a1655a00fa49872a955911b6d8bf`, strict signature
validation, and running PID 11312. The previous-app backup is
`/private/tmp/photostore-reinstall-0.9.0-20261011-121622/previous-PhotoStore-0.8.0.app`; the
retained recovery sibling is `/Applications/PhotoStore-0.8.0-recovery-20261011-121622.app`.
The old 0.8.0 `Untitled-1` was left cleanly and no artwork recovery is claimed.

## Completed 0.10.0 animation playback release pass

Version 0.10.0 is published and installed. The repeat/onion pass is documented in
[animation-playback.md](animation-playback.md). Its twelve steps:

1. Architecture and public specification — complete.
2. Persisted repeat/onion model — implemented.
3. Strict repeat/onion commands — implemented.
4. Finite playback, Smart Object, and GIF behavior — implemented.
5. Native UI editors and editable bindings — implemented.
6. Bounded canvas onion compositing — implemented.
7. Compiler gate — complete; the required check passed in 8.21 seconds with warnings and the existing 0.1.6 future-incompatibility notice. Final log: `/private/tmp/photostore-animation-repeat-onion-check-20261011-final.log`.
8. Version and documentation — prepared; implementation/compiler evidence is complete.
9. Commit and push — complete at source commit `f3a749978f72c91c0f0d4b4aa5d3e5e79ce7ec3e`.
10. Tag — complete: `photostore-animation-repeat-onion-2026-10-11`.
11. Build and publish — complete as the published 0.10.0 prerelease.
12. Reinstall and confirmation — complete; the canonical 0.10.0 app passed strict signature validation and started successfully. The prior 0.9.0 app was retained cleanly.

The New Document fix and historical 0.8.0 64×64 confirmation remain recorded above. No new broad
UI or Photoshop parity claim is made for 0.10.0.

The immutable 0.10.0 source/tag is `f3a749978f72c91c0f0d4b4aa5d3e5e79ce7ec3e`. The [published
prerelease](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-animation-repeat-onion-2026-10-11)
is an ARM64, ad hoc signed, not notarized build. The DMG is 26,361,008 bytes with SHA-256
`e94a86862a0157c22bf29db4789b67613a2dfb440441ad4650158c98fbd22137`; the CLI ZIP is 16,293,312
bytes with SHA-256 `834925e42a5613bdefea0157b9585e08957fd0e9bd293912ffec1fe5b4a8de6a`.
`SHA256SUMS` is 208 bytes and contains exactly those two assets. The UTC build log is
`/private/tmp/photostore-0.10.0-build.log`.

The canonical `/Applications/PhotoStore.app` is version 0.10.0 with bundle `ai.photostore.app`,
binary SHA-256 `90f90eae31f8043577323e4138cf694c2a4d3167b1f103f55d55e76c934bc969`, strict signature
validation, and running PID 24533. The previous-app backup is
`/private/tmp/photostore-reinstall-0.10.0-20261011-123258/previous-PhotoStore-0.9.0.app`; the
retained recovery sibling is `/Applications/PhotoStore-0.9.0-recovery-20261011-123258.app`.
The old 0.9.0 window had no document or unsaved marker and quit cleanly without a prompt.

## Completed 0.11.0 Smart Contents reliability release pass

Version 0.11.0 is published and installed. The scope is
documented in [smart-contents-editing.md](smart-contents-editing.md). Its twelve steps:

1. Architecture and public specification — complete.
2. Fallible close paths — implemented.
3. Batch/discard validation and parent-child guards — implemented.
4. Save/Don't Save/Cancel intent — implemented.
5. Contents context and parent navigation — implemented.
6. Integration — implemented in source.
7. Compiler gate — complete; the required check passed in 12.13 seconds. Final log: `/private/tmp/photostore-smart-contents-check-20261011-final.log`.
8. Version and documentation — prepared; implementation/compiler evidence is complete.
9. Commit and push — complete at source commit `3ebf38f77bd55bb57fc6c0f3cea3e9ead04667b9`.
10. Tag — complete: `photostore-smart-contents-2026-10-11`.
11. Build and publish — complete as the published 0.11.0 prerelease.
12. Reinstall and confirmation — complete; the canonical 0.11.0 app passed strict signature validation and started successfully. The prior 0.10.0 app was retained with its unsaved workspace preserved.

The recording, audio, repeat/onion, New Document, mask, Channels, and keyframe milestones remain
historical and preserved. The old 0.10.0 `Untitled-1` process remained alive after its quit prompt
was canceled; no artwork save or recovery file is claimed. Full Smart Object, linked external PSD,
and Photoshop parity scope remains unfinished.

The immutable 0.11.0 source/tag is `3ebf38f77bd55bb57fc6c0f3cea3e9ead04667b9`. The [published
prerelease](https://github.com/akiyamasho/PhotoStore/releases/tag/photostore-smart-contents-2026-10-11)
is an ARM64, ad hoc signed, not notarized build. The DMG is 26,373,589 bytes with SHA-256
`5921bf6b85934ecf82876dceb85c7086a74912eebb2ab4d04f10bf8d46252dd0`; the CLI ZIP is 16,299,958
bytes with SHA-256 `0e7c15286128056b0849aed9c923d754094b4d5b33fe2ab785b6a5985392073f`.
`SHA256SUMS` is 208 bytes and contains exactly those two assets. The UTC build log is
`/private/tmp/photostore-0.11.0-build.log`.

The canonical `/Applications/PhotoStore.app` is version 0.11.0 with bundle `ai.photostore.app`,
binary SHA-256 `2f386c3daa780d69304163dbce2ad469b02b92eef63b97f87abce7b0df027037`, strict signature
validation, and running PID 42277. The previous-app backup is
`/private/tmp/photostore-reinstall-0.11.0-20261011-125054/previous-PhotoStore-0.10.0.app`; the
retained recovery sibling is `/Applications/PhotoStore-0.10.0-recovery-20261011-125054.app`.

## Current 0.12.0 recording default-off pass

Version 0.12.0 is published and installed; 0.11.0 is historical.
The current recording policy defaults New Document recording off and resets the checkbox on each
opening, while explicit API/preset opt-in and existing stored enabled documents remain supported.
The twelve-step status is:

1. Scope and plan — complete.
2. Default-off source behavior — complete.
3. Screenshot rules — complete.
4. Version preparation — complete.
5. Required compiler gate — complete; exit 0 in 33.99 seconds, log `/private/tmp/photostore-default-off-check-20261011.log`.
6. Preview build and screenshot evidence — complete; marker `preview-0.12.0-default-off`, preview build 5m33s, log `/private/tmp/photostore-0.12.0-preview-build.log`.
7. Actual screenshots — complete: approved compressed WebP captures and evidence are recorded under `docs/screenshots/0.12.0`.
8. README and release evidence — complete; published prerelease and image embeds verified.
9. Commit and push — complete at source commit `0ac6e812f1ded55e9a12c3a1fa0230c8fdbe3c6d`.
10. Tag — complete: `photostore-recording-default-off-2026-10-11`.
11. Final build, exact SHA, and publish — complete; reinstall is complete below.
12. Reinstall and confirmation — complete; canonical `/Applications/PhotoStore.app` version 0.12.0 passed strict signature validation and started successfully. Targeted New Document creation for `0.12-install-demo` showed 64×64, recording off, canvas/background/timeline controls, and no error.

The approved captures are `new-document-recording-default-off.webp` (900×700, 51,972 bytes) and
`recording-settings-zero-frames.webp` (530×320, 24,036 bytes), with accompanying `evidence.md`.
Images show the unchecked New Document control and Settings Frames: 0. The capture flow confirmed
successful Create and observed the unchecked Time-lapse Recording menu item in accessibility data.
The global disable control is unchecked and is not evidence of per-document enabled state. The native preview instance quit normally without open user documents. The 0.12.0 reinstall backup is `/private/tmp/photostore-reinstall-0.12.0-20261011-132022/previous-PhotoStore-0.11.0.app`; the retained recovery sibling is `/Applications/PhotoStore-0.11.0-recovery-20261011-132022.app`.

The old 0.11.0 unsaved `名称未設定のアートワーク.psd` quit prompt was canceled, then its process disappeared after bundle replacement; no force-kill or discard was used. No recovery artifact was found or compared. The existing `/Users/computer/Downloads/名称未設定のアートワーク.psd` is 964,199 bytes but was not opened or compared, so unsaved changes are not claimed recovered or preserved alive. This is an unresolved closing/recovery reliability limit, not a proven root cause. No broad UI QA claim is made; the full Photoshop goal remains active and unfinished.

The final 0.12.0 build completed in 3m21s on 2026-10-11 UTC; log `/private/tmp/photostore-0.12.0-build.log`.
The ARM64 DMG is 26,374,248 bytes with SHA-256
`288f9fa82dcee66caea531f1b318d0e9bdce368877f56a32a2be0d578d1925ca`; the CLI ZIP is 16,301,062
bytes with SHA-256 `a4dccee5fbd95b5eb061793bc1e61b5cfdb53a6addb5f185e380989a05fccf58`.
`SHA256SUMS` is 208 bytes with exactly those two entries. The canonical app bundle is
`ai.photostore.app`, binary SHA-256 `c26ed6afcf0577355bf51d88324f94d9d54bd281706e40ac29c2b7d66329a6b6`, strict signature validation passed, and it ran as PID 80169. The backup is `/private/tmp/photostore-reinstall-0.12.0-20261011-132022/previous-PhotoStore-0.11.0.app`; recovery sibling `/Applications/PhotoStore-0.11.0-recovery-20261011-132022.app`.

## Current 0.13.0 tool-shortcut and marquee pass

Version 0.13.0 is published and installed side by side; canonical 0.12.0 remains untouched because it was dirty.
Issues [#1](https://github.com/akiyamasho/PhotoStore/issues/1) and [#2](https://github.com/akiyamasho/PhotoStore/issues/2) are bounded in this pass. Primary/alternate tool and subtool shortcuts, clear/default/sort behavior, shared keys, native JSON export/import drafts, existing KYS import, and rectangular marquee peer cycling are implemented and compiler-verified. Targeted captures cover the editor, selected rectangular flyout, live brush/eraser states, and E/K/M behavior; they do not claim full sorting, import-cancel, alternate-edit, or Photoshop parity. The required check passed in 34.02 seconds; log `/private/tmp/photostore-tool-shortcuts-check-20261011.log`. The preview captures, final build, prerelease publication, and side-by-side installation are complete. The immutable tag is `photostore-tool-shortcuts-2026-10-11`; broad acceptance remains unverified.

The bounded twelve-step pass is: 1 Inventory+architecture; 2 Canonical bindings+dispatch; 3 Editable tool editor+sort; 4 Live labels+shared-key clearing; 5 Native JSON export/import; 6 Integration; 7 Compiler; 8 Version/docs; 9 Preview+actual captures; 10 Commit/push/tag; 11 Final build+publish; 12 Safe install+issue outcomes — all complete. Issues #1 and #2 are closed with milestone comments; sort/import-cancel remain unverified beyond the captured states. The 0.13.0 app is installed at `/Applications/PhotoStore-0.13.0.app` from source `94751b66e9683aec52276fed789fcd26f39fce01`, with binary SHA-256 `c0e44b69cf6920cb20d58067c64dff5b9f5b4c512b43261d55ec7da0bd3a2bd6`, bundle `ai.photostore.app`, strict signature validation, and PID 19812. Its isolated config is `/private/tmp/photostore-0.13.0-install-demo/config`. The canonical `/Applications/PhotoStore.app` 0.12.0 process (PID 80169) was dirty and left untouched; canonical promotion and owner-workspace migration are not claimed.

## Current 0.14.0 close and timeline persistence pass

Version 0.14.0 is prepared in source; 0.13.0 remains the latest immutable published milestone.
The bounded pass covers close safeguards and selective same-playhead timeline persistence. Version/docs,
preview, and actual screenshot evidence are complete: the compiler check passed in 33.04 seconds,
the preview build completed in 5m32s with marker `preview-0.14.0-timeline-safety`, and the native
demo `.pcraft` is 8,314 bytes with one tile on frame 0 and blank frames 1 and 2 before seeking.
Dense-property runtime behavior remains unverified. The earlier consolidated development compiler
exited 0; log `/private/tmp/photostore-0.14.0-dev-check-20261011.log`, but that gate predates and
does not cover the new namespace. The goal-specific compiler exited 0; log
`/private/tmp/photostore-0.14.0-goal-rc-check-20261011.log`. Three standard-only namespace tests
passed with zero failures; log `/private/tmp/photostore-build-rs-test-20261011.log`. The local RC
source is `08e285ea80ea160af9661596ceee9449b4122f8f`; its 5m22s development package is installed
at `/Applications/PhotoStore-dev-timeline-safety.app` with binary SHA-256
`5d677b261e2ddf7c281fbcf11fb4fd0458a3d5682db4cd4b219cabb439720168`. Focused runtime evidence is
`/private/tmp/photostore-dev-timeline-safety-repair-20261011/runtime-evidence.json`. Nine of nine
RC steps are complete: 1–6, 7, 8, and 9; the private branch push is complete at remote SHA
`da874a22738885cef9cee37094f6251a3fd65cfc`. There is no production tag, release, publication, or
production reinstall. The RC namespace is `PhotoStore-dev-timeline-safety`, bundle ID
`ai.photostore.app.dev.timeline-safety`, default macOS configuration
`~/Library/Application Support/PhotoStore-dev-timeline-safety`. No production tag or release is
planned.

Milestones: close safeguards and timeline persistence are implemented for this checkpoint, with
prior compiler/evidence recorded above. RC delivery has 9 steps: version/docs, preview, actual
screenshots/docs, development namespace authoring, goal-specific compiler/tests, local commit,
push, exact-SHA package and local installation, and focused background runtime test; all 9 steps are
complete for this bounded pass.
Stopwatches and full Photoshop parity remain future work.

## Current 0.15.0 opacity stopwatch pass

Version 0.15.0 is prepared on isolated branch `codex/opacity-stopwatch`; 0.14.0 remains the latest
bounded close/timeline milestone. Engine/native opacity stopwatches and timeline-UI controls are
implemented; the goal-specific compiler passed, and the local package/runtime receipt is complete.
Engine steps 1–5 of 5 and UI controls/wiring steps 1–3 are complete; all three bounded candidate
milestones are complete (100%). Development delivery has four steps: docs/source commit, exact-source package,
goal install, and delivery record; all four are complete locally. Compiler log:
`/private/tmp/photostore-opacity-app-check-20261011.log`. No production tag, release, publication,
promotion, or production install is claimed.

The pass covers ordinary-layer and Smart opacity with sparse copy-on-write keys, Linear/Hold modes,
typed-property auto-key, UI static-disable confirmation (explicit direct API false deletes without
prompt), previous/next markers, editable default-unassigned shortcuts, and native backward-compatible
persistence. Limits are 256 owned tracks, 100,000 keys total per document, maximum frame index 999,999
(timeline capacity 1,000,000 frames), and a 64 MiB estimated property-snapshot limit; Smart root
curves preserve parent state through unpack/group. Coupled video XY/opacity behavior is implemented
and unchanged. Only independent video-opacity stopwatch UI/migration, dense acceptance, PSD temporal export, audio acceptance, and full Photoshop
parity remain future work. Candidate dev identity is `PhotoStore-dev-opacity-animation` with bundle
ID `ai.photostore.app.dev.opacity-animation`.

Local receipt: source `c57ee914f11cc410d1b1f13900e0104770462256`, package 5m50s, installed at
`/Applications/PhotoStore-dev-opacity-animation.app`, executable SHA-256
`3ae43f985eeedc18633eb2445cebe3a69886ec81b9e830839ea53ec961ce292b`. The focused hidden native
check confirmed fresh default configuration, zero initial documents, recording off, Linear/Hold
values and native ZIP keys, real close/reopen preservation, and disable clearing keys. No screenshot
was produced because the focus=false attempt timed out; visual interaction acceptance remains
unverified.

## Current 0.16.0 independent video-opacity pass

Version 0.16.0 is prepared as a local development candidate on isolated branch `codex/video-opacity`.
The engine and timeline UI source work is implemented. The baked source is
`d66ddbcbed3989f66cb568b1f6d8f7f30fc9d464`. The combined compiler passed in 45.07 seconds with exit
0; log `/private/tmp/photostore-video-opacity-check-20261011.log` records 7 engine warnings and 1
existing UI warning with no errors. This completes the compiler step (milestone 2/3, 67%); package
and source commit work are complete, and development delivery is at step 4/4 (100%). The package
completed in 6m13s and the candidate is installed at `/Applications/PhotoStore-dev-video-opacity.app`
with bundle ID `ai.photostore.app.dev.video-opacity` and executable SHA-256
`597d2e4da6e32cbaf12f0bcfb6db592ac70dc5dfbcdd9670f82250d0bcad89c6`. Installer verification
matched the hash and confirmed signature, ARM64 architecture, no document association, no goal
process, no default configuration, and no other applications touched. The focused native runtime
receipt passed on the installed candidate: a fresh hidden launch reported PID 61599, the gate enforced
finished launching, hidden, inactive, and non-frontmost state, and the final flow produced 42 RPC
responses, including one expected rejection (`id18`, `timeline.addKeyframe` with owned opacity) and
41 successful responses before a clean quit with the listener closed. Screenshot, release, publication,
promotion, and production install remain pending. The development branch checkpoint is prepared on
`codex/video-opacity`.

The pass adds an independent owned video-opacity track while preserving the coupled legacy XY/opacity
behavior untouched; the ignored-alpha editor is hidden whenever an owned track exists.
First enable preserves the legacy opacity curve and dense opacity snapshots. Sparse unique legacy
curves migrate to Linear interpolation; duplicate or dense curves use bounded exact integer-frame
Hold migration, including finite out-of-unit legacy alpha values, retaining raw interpolation before
integer clamping. After the dense extent, migration restores the legacy/static value at frame extent
when the extent is at most 999,999. Sparse unique unit keys preserve future keys. Invalid or
non-finite input and limits above 1,000,000 frames, 100,000 owned keys, or 256 tracks fail atomically. The UI renders
the video opacity row and retains the legacy position-only editor when any owned track exists;
editable default-unassigned shortcuts remain available.

Candidate development identity: `PhotoStore-dev-video-opacity`, bundle ID
`ai.photostore.app.dev.video-opacity`; production remains untouched. Full Photoshop Smart Object/
PSD parity, audio behavior, and visual interaction acceptance remain unverified. Screenshot evidence
is required before any published release; the hidden 0.15.0 screenshot attempt produced no image.

## Current 0.16.0 Position animation development pass

The current candidate is documented in [position-animation.md](position-animation.md). It targets
the separate `PhotoStore-dev-position-animation` identity with bundle ID
`ai.photostore.app.dev.position-animation`, its own executable/settings/recovery process, and no
registered file associations. Production and consolidated goal applications remain untouched.
Development version remains 0.16.0. The baked source commit SHA is
`a4c52a3f2ec39e122ab5d145b6dd8b6b398b4316`, read from
`/Applications/PhotoStore-dev-position-animation.app/Contents/Info.plist` as `PhotoStoreBuildCommit`;
the base planning reference is exactly `fd414d2ed15c27ff323b19fcf6ae84351b3a4557` and is not the
candidate SHA.

The implementation covers native `Layer.PositionAnimation` with backward-compatible missing data,
applied Position anchors, signed whole-pixel XY keys through frame 999,999 with bounds of
±1,000,000, Linear/Hold modes,
100,000 total Position keys and 256 Position tracks, typed key commands, timeline guards, and
actual-movement keying for layer operations: movement updates the first owned Position ancestor,
adding or updating a key when enabled and changing static Position when disabled; unowned groups
recurse, and a direct child move keys that child. This prevents duplicate parent-wrapper and
child-curve movement. It includes
first-enable migration, disable/delete freeze behavior, Smart Object curve ownership, Video-to-Frame
and Frame-to-Video conversion rules,
and atomic rejection for unrepresentable empty or clipped positional geometry. Independent video
Position and full Smart affine transforms remain future work; legacy video XY and independent
Opacity remain unchanged. See the design record for the complete contract and limits.

The source is frozen, implemented, root-reviewed, compiled, packaged, installed, and runtime-tested
for this local delivery. Version is 0.16.0 development at `/Applications/PhotoStore-dev-position-animation.app`,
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

## Animation and timeline

### Implemented milestone

- Persisted video timelines and frame animation state in `.pcraft`, including timing, playback state, layer states, frame stacks, and native UI/CLI command integration.
- `FrameLayerState` now carries position, blend, fill opacity, and effects snapshots, while `Timeline.property_frames` preserves editable property tracks (`crates/doc/src/video.rs`, `crates/engine/src/video_cmds.rs`).
- Parent playback advances animated Smart Object children with time conversion and explicit frame-delay handling.
- Cumulative CFR time conversion and configurable tweening are wired through the timeline command/UI path (`crates/engine/src/video_cmds.rs`, `crates/engine/src/timeline_cmds.rs`, `crates/ui-egui/src/timeline_ui.rs`).
- Smart conversion keeps property-track ownership explicit when animated layers become embedded Smart Objects (`crates/engine/src/smart_cmds.rs`, `crates/engine/src/video_cmds.rs`).
- Optional Photoshop `.kys` import supports a primary set and alternates, stable command IDs including Japanese-labelled commands, and default preservation for unmapped or default-equivalent shortcuts (`crates/engine/src/kys.rs`, `crates/engine/src/prefs.rs`, `crates/ui-egui/src/kys_import.rs`).
- Native FFmpeg movie probing, RGBA8 frame decode/export, async job handling, and movie/timeline UI integration are present (`crates/engine/src/media_backend.rs`, `crates/engine/src/video_cmds.rs`, `crates/ui-egui/src/movie_ui.rs`, `crates/ui-egui/src/timeline_ui.rs`).
- Animated source conversion preserves the embedded child timeline, full document canvas, animated visibility/opacity ownership, and frame-qualified source caches.
- Smart Object refresh is bounded to depth 16, releases locks before decode/refresh, and preserves the last valid cached appearance on nested decode failure.

### Unverified or incomplete

- Persisted audio tracks/clips, linked movie audio, editing commands, shared FFmpeg preview/export, and streamed playback are present in the packaged 0.8.0 source. The locked offline native app/CLI HEIF compiler check passed in 7.88 seconds; its log is `/private/tmp/photostore-audio-clip-check-20261011-rerun2.log`. Sparse-track behavior, exact output latency/master-clock synchronization, and full UI/audio acceptance remain unverified.
- Transitions are not implemented or accepted.
- Position and Opacity stopwatches are implemented for ordinary layers and video (0.15.0–0.16.0); full affine/style tracks, clip groups, transitions, arbitrary split-segment replacement envelopes, and full Photoshop timeline/group/filter-mask scope remain open.
- Complex tween interpolation is configurable and carries position/opacity/effects properties, but required acceptance evidence is pending.
- Rational source rate is probed by the media backend but stored as `f32` in the existing document model (`crates/doc/src/video.rs`).
- Eager decoded movie surfaces are capped at 512 MiB; the native import range is currently command parameters rather than a dedicated picker form.
- Movie decode/export pixel transfer is RGBA8. Long-video lazy decode, sustained memory behavior, render work-area behavior, and source-rate fidelity need acceptance evidence.
- Loop counts and onion skins are implemented in 0.10.0; broader playback-control and UI acceptance remains open.
- Photoshop Video Timeline and Frame Animation need broader interaction coverage beyond the current command-driven foundation.
- Required integration checks passed: all-targets Cargo check, exact `.kys` API 3/3 plus library 4/4, 8×8 MP4/MOV/WebM smoke 1/1, Smart appearance regression 1/1, and the post-repair engine check. Broader tween, native UI, audio/timeline, and PSD acceptance remain unverified.

### Exact next steps

1. Prioritize Smart Object shared/embedded/linked contents editing and identity; linked child “Save Contents” currently embeds native content instead of updating the external file. Define missing/relink/update behavior, then verify nested animation, cache ownership, transforms/styles, Smart Filters, and external PSD workflows.
2. Continue timeline/media acceptance: Position and Opacity stopwatches are implemented for ordinary layers and video, and loop counts/onion skins are implemented. Remaining work includes full affine/style tracks, clip groups/transitions, arbitrary split-segment replacement envelopes, sparse audio and latency/master-clock sync, rational frame-rate persistence, long-video lazy decode, and broader timing/UI acceptance.
3. Add deterministic timing fixtures covering mismatched FPS, explicit frame delays, seek/playback boundaries, nested animated Smart Objects, and frame-animation export.
4. Add interaction acceptance for the Photoshop Video Timeline and Frame Animation panels after the engine contracts are stable.
5. Keep the alternate `.kys` mapping optional. If supplied at `/Users/computer/Desktop/dev/tools/Animation/photoshop_keys.kys`, use the primary/alternate API with stable Japanese IDs and preserve PhotoStore defaults for unmapped shortcuts.

Official Photoshop references for future workflow comparison:

- [Create timeline animations](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/use-keyframes/create-timeline-animation-workflow.html)
- [Edit video clips and audio in the timeline](https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/organize-and-manage-video-groups/edit-video-clips-and-audio-in-the-timeline.html)

## Smart Objects

### Implemented milestone

- Embedded and linked source handling, persistent source identity, animated child timelines, source/cache invalidation, nested refresh limits, and undoable `Layer > Smart Objects > Reset Transform` exist in the native document model.
- PSD mapping infrastructure preserves embedded Smart Objects and Smart Filters in the inherited compatibility path; the scorecard records embedded Smart Object export as done.

### Unverified or incomplete

- Contents editing and shared contents identity workflows need product-level acceptance.
- Smart Filter rows now support collapse, context menu, move/reorder, blend options, delete, and the 0.9.0 mask transfer/Channels paths in the engine/UI; full acceptance remains open.
- Smart Object corner skew and perspective/homography are present in the current model; transform reset clears warp/perspective while preserving source contents and identity. Their external-file fidelity remains unverified.
- Linked-source workflows need explicit relink/update/missing-source behavior and acceptance.
- PSD external acceptance remains incomplete: fidelity is masked by filter math, unsupported/unmapped Camera Raw settings, and other format-specific gaps. Do not describe Smart Object PSD parity as complete.

### Exact next steps

1. Define source identity and contents-editing UX for embedded, linked, and shared sources, including stale/missing source behavior.
2. Continue post-0.9.0 keyframe UI coverage, sparse-track handling, editable parameter round trips, source refresh invalidation, and broader Smart appearance/animation coverage; retain mask transfer and Channels as implemented while broader acceptance remains open.
3. Exercise the existing perspective/homography and transform-reset paths against source contents, masks, filters, identity, undo, and external-file round trips.
4. Expand PSD acceptance fixtures for live Smart Objects, multiple instances, Smart Filters, masks, transforms, external sources, and Photoshop reopen/render checks.

## Remaining Photoshop feature families

The full Photoshop scope is tracked by family. Prioritize animation and Smart Objects first; use the historical scorecard as a signal source, then create PhotoStore-specific evidence for each family:

- Color and document foundations: color management, profiles, depth, HDR, channels, print, metadata, and document setup.
- Core editing: layers, groups, masks, selections, transforms, crop, canvas/view, undo/history, and layer comps/artboards.
- Adjustments and filters: adjustment layers, destructive adjustments, Smart Filters, blur/sharpen, distortion, noise, stylize, and filter galleries.
- Vectors and shapes: paths, pen tools, shape layers, fills/strokes, masks, and vector editing.
- Retouch and measurement: healing, clone, patch, remove, content-aware operations, rulers, guides, notes, and sampling.
- Brush dynamics and tablet behavior: pressure, tilt, rotation, smoothing, presets, deterministic replay, and native tablet edge cases.
- Typography: type on path, RTL and complex-script shaping, OpenType controls, variable-font axes, kerning, and PSD round trips.
- File formats and print workflows: PDF, RAW and XMP sidecars, spot plates, PSB/large documents, layered TIFF, and acceptance corpora.
- Automation and ecosystem: document-independent Actions, `.atn` import, richer batch workflows, plug-in ABI/panels, and automation acceptance.
- Native UI and preferences: floating/restored panels, scale and theme controls, remembered tool/preset settings, shortcut presentation, and elimination of unread preferences.
- Packaging and reliability: fallible allocation, large-file progress, cancellation, memory budgets, signing, and repeatable release artifacts.

## Ledger discipline

For each future entry, record the capability, status (`implemented`, `unverified`, or `pending`), evidence path or fixture, known limitation, and the next concrete action. Keep inherited history and licensing intact. Update status only after the corresponding implementation or acceptance evidence exists; never use the 627/627 menu-liveness figure as a substitute for behavior parity.

## 2026-10-11: 0.16.0 independent video Position source checkpoint

The current source-stage pass adds independent Position ownership for video clips. Canonical clip
translation persists as `base_translation` and `applied_translation`; `FrameLayerState.video_position`
keeps snapshots independent from changing source-frame bounds. Position and Opacity are separate
owned tracks. Whole-pixel Linear/Hold keys, navigation, and deletion are available; stopwatches are
off by default. Animation tracks are bounded to 100,000 keys, 256 tracks, frame 999,999, and
±1,000,000 coordinates. First enable migrates
legacy placement with exact bounded integer-frame Hold samples, rejects ambiguous dense bbox snapshots
and owned Position ancestors, and preserves raw XY for alpha-only edits. Rendering and source painting
use canonical offsets without baking motion into footage; destructive timeline operations freeze the
shown pose into the base translation while preserving alpha.

Candidate identity is `PhotoStore-dev-video-position`, bundle ID `ai.photostore.app.dev.video-position`,
branch `codex/video-position`, base `2b93f6dd260291f9f49c8a5efda0698d3eb6cef8`, and version 0.16.0
development. Code and authored controls are implemented and source-reviewed. At this source
checkpoint, compiler, package, install, native-runtime, and private-push evidence were pending; the
delivery receipt below records completion. Screenshot/UI-pixel, Smart visual, PSD, full-affine,
release, and parity evidence remain pending. The full product backfill is unfinished; future work includes
animated parents, full Smart affine support, and external PSD temporal acceptance. See
[video-position.md](video-position.md).

## 2026-10-11: 0.16.0 video Position delivery receipt

The `PhotoStore-dev-video-position` candidate is installed at
`/Applications/PhotoStore-dev-video-position.app`; its bundle ID is
`ai.photostore.app.dev.video-position`, version 0.16.0 development, baked source SHA
`2c3fd1099d516587b5893d08f2734832cbcd8751`, and installed executable SHA-256
`514f390dba78eb664a8ebd904db076c820eba1c15e5bd6b727f9c73ab3c7f632`. The final compiler/package
passed exit 0 in 3m00s, and installer evidence is retained in
`/private/tmp/photostore-video-position-install-20261011.log`.

The corrected bounded native flow passed 107 requests/responses with 106 successes, one expected
legacy XY ownership rejection, and zero unexpected failures. It verified three in-app source frames
(including an empty frame), painted placement [26,18,12,12], opacity 1.0/0.4/0.5, save/reopen,
Video↔Frame conversion, alpha preservation, recording off, and disabled Position freeze at [10,6]
with zero keys. Runtime cleanup confirmed the candidate process absent and listener closed. No
screenshot/UI-pixel, Smart visual, animated-parent, PSD, full-affine, release, or full-product
parity acceptance is claimed.

## 0.16.0 published production receipt (2026-10-11)

The released integration combines the 0.14.0 close guard and timeline persistence, 0.15.0
ordinary opacity animation, 0.16.0 raster and video Position animation, and independent video Opacity,
with shortcut-file autosave and the consolidated development workflow already present in the source
history. Historical captures retain their 0.13.1 and 0.14.0 provenance; they are not presented as
0.16.0 UI evidence. Reviewed 0.16.0 preview screenshots now document raster Position/Opacity and video Position/Opacity; their exact capture provenance and known limits are recorded in [0.16.0 evidence](screenshots/0.16.0/evidence.md). The 0.15.0 hidden capture attempt produced no image and is not reused.

The combined candidate preview source was `8b07e3bfd067f27c396e5475646d33b0c58e2e59`. Its thin ARM64 preview
bundle is `/private/tmp/photostore-production-preview-0.16.0-20261011/PhotoStore-dev-release-0-16.app`,
bundle ID `ai.photostore.app.dev.release-0-16`, executable SHA-256
`75e54f59bf87f1fc73fbba40055af2e97b65e80e7a70b9d930e2084b3e1b200b`. The preview build completed in
13m14s; log: `/private/tmp/photostore-production-preview-build-20261011.log`. This is preview evidence
only. The immutable tag `v0.16.0` points to exact source `a87fd1049844a41d456cbdce9d5fb0fa5038ab3c`, published as release ID `409665038` and installed at `/Applications/PhotoStore.app`. The release’s mounted DMG app, CLI, signatures, full source, licenses, architecture, and checksums passed. ARM64 executable SHA-256 is `9bf8fea3b609532c6ef2e08959e17477166b4aa485701384e667945ab190faf6`; DMG SHA-256 is `396c880ec9b4c6a092a2dbee54b872e8f2936aac0f445758102e8ea5c143ccb8`; CLI ZIP SHA-256 is `5a6ab30230490c8b5e0c1b9df58126605a9b7cc96b0a28be9f3c46029ce143b5`. The artifact-only APFS UDZO regeneration fixed synthesized HFS FinderInfo without source rebuild or retag. The bundle is ad hoc signed and not notarized. Previous backup: `/Applications/.PhotoStore.backup.v0.16.0.1791723317.97155.app`; preferences, recovery, and artwork were untouched, and the app was not launched during promotion. Packaging follow-up: `package.sh` still creates an HFS hybrid image and `verify.sh` does not mount-check its bundled app. See [handoff.md](handoff.md) for remaining priorities. The broader PhotoStore backfill remains unfinished; no full-product completion percentage is claimed.


## 2026-10-18: Generative Fill 0.17.0 delivery

- Implemented: local Codex/default and custom argv providers; versioned full-image/mask/crop
  contract; exact placement; undoable top-level result layer; default configurable boundary matching.
- Final artifact source: `7bcc810ace56320943da02c5c40b3dc4f72ecb4d`, version 0.17.0, ARM64 app and CLI.
- Package/version/SHA/architecture/signature/checksum checks passed; exact artifacts installed.
- Requested screenshots and scoped Codex/replay capture evidence: [0.17.0 evidence](screenshots/0.17.0/evidence.md).
- Source tag retained; publication superseded by 0.17.1. Scheduler remains disabled/unloaded.
- Stable-release receipt and limitations: [0.17.0 release notes](releases/0.17.0.md).


## 2026-10-18: Prompt-only Generative Fill 0.17.1

- Provider setup, adapter arguments, timeout, and color matching moved to Preferences.
- Prompt-only dialog links directly to Settings when local setup is incomplete; prompt preserved.
- Bounded background setup check verifies executable availability and Codex sign-in without images.
- Final artifact source: `9b96ad80ad2d5222ca6fa790754c62e48dc733a1`; exact verified ARM64 app/CLI installed.
- Requested captures: [0.17.1 evidence](screenshots/0.17.1/evidence.md).
- [Published stable/latest 0.17.1](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.17.1), release ID `416252633`; server asset sizes/digests match the local receipt.
- Scheduler remains disabled/unloaded with no supported no-replay handoff; no publication build ran.
- Receipt/limitations: [release notes](releases/0.17.1.md).

## 2026-10-25: PhotoStore 0.18.2 published stable release

- Published stable ARM64 macOS app and CLI from immutable source/tag `142f4704f5f9645d56d35208e75fdae12aa27246` / `v0.18.2`; source was pushed to `main`.
- The app and CLI were compiled once; package signing and verification reused those binaries. The uploaded DMG and CLI ZIP match the [release receipt](releases/0.18.2.md).
- Installed app and CLI both report 0.18.2 and the exact source SHA. Previous 0.18.1 app and CLI bundles remain at the rollback paths recorded in the receipt.
- The release adds linked movie import with a bounded asynchronous 160 MiB preview cache, and Brush curve reconstruction that preserves pressure and timing. Native format v2 readers support v1 files; v1-only builds refuse v2 documents. The source file must remain available; Frames to Layers retains its 512 MiB eager-conversion limit.
- The local certificate is persistent and certificate-bound designated-requirement matching passed across disposable 0.18.1 and 0.18.2 copies. It is not Developer ID or notarized. Migration from the previous ad-hoc identity may trigger consent again for protected folders/services; native consent behavior and native tablet/mouse input were not manually tested.
- Three focused tests passed against pre-version-bump source `f2a3fe86e8c29f040537b5374ffecf47eb8d7d1b`; see the release receipt for exact scope and limits.

## 2026-10-25: PhotoStore 0.18.3 published stable release

- Prepared version `0.18.3` from the reviewed `main` source containing the selection-scoped,
  non-modal Generative Fill context bar fix for issue #22. `Command-K` is selection/document
  guarded; the default shortcut is removed from Settings while custom overrides retain precedence,
  and setup retry remains available.
- `Cargo.toml` and `Cargo.lock` were updated with the existing `xtask version set` command. The
  exact source commit is `111a95a4551df25ce926968a62009fed4822e79d`; the app and CLI were compiled
  once, packaged, verified, and published as `v0.18.3`.
- The verified ARM64 DMG SHA-256 is `e44bbc6b79a96598fbe0af55cfb66b3f157be7b5061e2e39dd54263d776b2f67`;
  the CLI ZIP SHA-256 is `6f2d1167475769518d6d5998adfcf5877565895bbefeedf306301eb674f745b7`. The
  installed app and CLI read back 0.18.3 and the exact source SHA; rollback identities are recorded
  in the [release receipt](releases/0.18.3.md).
- Scheduler remains disabled and unloaded with no pending local-ci job. The pre-existing `.DS_Store`
  remains untracked and preserved. Issue #22 remains closed; the release follow-up records the actual
  stable publication and source commit.

## 2026-11-01: PhotoStore 0.19.0 all-issue and enhancement delivery

- Published stable [v0.19.0](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.19.0) from immutable
  source `8aaacce50eccee3eb6d6261b21910cce7fe32545`, pushed to `main`. The single successful production
  ARM64 app-and-CLI build took 726.091 seconds; checked server asset digests match the local receipt.
- Installed those same binaries as normal `/Applications/PhotoStore.app` and
  `/Users/computer/tools_bin/photostore-cli`. The user's direct overwrite/reinstall policy replaces
  routine dev builds/watchers. Atomic replacement preserved rollback bundles, running sessions,
  artwork, preferences and recovery. Existing sessions need a restart to load the new version.
- Included the seven-issue source inventory: smoothing, PSD/PSB recording persistence, cursor
  focus recovery, layer/group rename clipboard, 1 px brush decrease, GPT Image design policy, and
  the timeline overhaul plus layout/media/ripple enhancements. Issue #23 remains open for native
  visual/interaction/export acceptance and clearly marked future architecture proposals.
- One targeted ripple regression passed 1/1, and a synthetic tiny FFV1 held-frame fixture passed.
  No broad QA, screenshots, computer use or native manual acceptance was performed. Artifacts use a
  persistent local certificate, not Developer ID, and are not notarized.
- Packaging fallback reused the signed app after an image-size failure; supported DiskImages2
  verified the final image. No repeated compiler pass, release-triggered build or source retag was
  used. Documentation/packaging-workflow follow-ups retain the artifact SHA. Scheduler remains
  disabled/unloaded with no pending jobs and no supported safe-resume handoff.
- Full hashes, source/version readback, rollback paths and limits: [release receipt](releases/0.19.0.md).
- Delivery comments were read back on all seven issues; #20, #24, #25, #26, #27 and #28 are closed.
  The complete paginated open non-PR inventory contains only #23.

## 2026-11-21 — Notebook View

- [Stable release v0.21.1](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.1) ships the app and CLI from `d33595b5549c89ce6aa05a9d330cb1ca9943b9ab`, including the corrected Pages dialog layout. [Issue #40](https://github.com/akiyamasho/PhotoStore/issues/40).
- Installed the verified release at `/Applications/PhotoStore.app` and `/Users/computer/tools_bin/photostore-cli` by atomic replacement. The previous 0.21.0 app and CLI were retained as rollback copies.
- SHA-256 of the Apple Silicon DMG is `232a7f17005b0d13618c94f50c9724f681a761fa6554452b34faf0c7395e9295`. SHA-256 of the CLI ZIP is `59ed09fdc90fce8b80a23a8895a9ae8f73630cf5f74654541175021246299d33`.
- [Release captures and verification scope](screenshots/0.21.1/evidence.md).

## 2026-12-12 — Background From Layer

- [Stable release v0.21.8](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.8), release ID `479517493`, was published for Apple Silicon from `bf16184acaa36853ff8350e169e67eb727c672fb`. It includes Background From Layer ([issue #51](https://github.com/akiyamasho/PhotoStore/issues/51)) and the pending macOS window activation fix.
- GitHub reports the same asset sizes and SHA-256 hashes as the verified local packages. DMG (`45,834,514` bytes): `ca985c21b544fcc9b49e32cb3417d19d96fc1677866d2aac2a706c0aabbb0216`. CLI ZIP (`34,627,882` bytes): `e4cb679760ce181ba03a4e8703e2187db59628d7e5e56730ffbf23b591554c44`. The release includes `SHA256SUMS`.
- The DMG-mounted app and extracted CLI passed identity, commit, architecture, and strict signature verification. The local signing certificate uses hardened runtime. The packages are unnotarized. Native menu interaction awaits manual testing.
- Installed those exact executables at `/Applications/PhotoStore.app` and `/Users/computer/tools_bin/photostore-cli`. Installed app executable SHA-256: `b307064e34dcecb29234c0a02847e1fcb3eab593537e4dc6b65fbe9c446e4a6c`. Installed CLI SHA-256: `f949bf47b28bda2c42335887259a58b9aaef086c8e031f504b45238df3be860d`. Both previous installations were retained for rollback.
- The release build preserved the bundled Japanese fallback fonts. Scheduler suppression covered the build, publication, and installation. The release tag identifies the source of the binaries.

## 2026-12-13 — Document tabs, Japanese labels, and video frame copy

- [Stable release v0.21.12](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.12), release ID `480410890`, targets `843efc7e3cce151892c761d7b8ec77c740571bf2`. It includes Ctrl+Tab document cycling, Japanese catalog and UI fixes, and pixel copy from the video frame at the playhead.
- GitHub reports the same sizes and SHA-256 digests as the verified local Apple silicon artifacts. DMG (45,871,318 bytes) `c77df07e6b2903d4a4255c25afc6df17db692ebd250b30e6793ef94b265efe50`. CLI ZIP (34,638,351 bytes) `507c4826b2674c618ae0497f5f3a963fdcc1dd312f754da7ba8b6992e10b9a0a`. The release includes `SHA256SUMS`.
- The mounted app and extracted CLI matched the exact source and production build identity. The artifacts use the local signing certificate with hardened runtime and are unnotarized. Native UI interactions await manual testing.
- Installed the verified app at `/Applications/PhotoStore.app` with executable SHA-256 `1c54616de52d2d3342bec689d306307ad076ae7fba211bf6d01374f3484732bd`. The previous app remains at `/Applications/.PhotoStore.rollback.20261213-220011.76704.app`. The local scheduler remained disabled.

## 2026-12-13 — Photo-print branding and README

- [Stable release v0.21.13](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.13), release ID `480462485`, targets `6b5489539777c2ce77afd4e556ec627fdcf783fd`. The mounted production app contained the new PhotoStore icon.
- The audited Apple silicon app and CLI matched the full source SHA and the published asset sizes and digests. DMG (45,324,408 bytes) `ca374daad754dda9ed600306ab1ba4a925102e3a2d21fe2ce95a67a1da2598fb`. CLI ZIP (34,637,078 bytes) `cfe6fd381f53c8e7203fca0c2f67086ba821d99b3076f47526d77cbf6a4bd533`. The release includes `SHA256SUMS`.
- Both binaries use the local release certificate with hardened runtime and are unnotarized. Delivery covered publication. The local build scheduler stayed disabled.

## 2026-12-13 — Single export approval and About layout

- [Stable release v0.21.14](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.14), release ID `480490555`, targets `41c2fbfcee474f90c022d5d7be2d4d67dee9b549`. The mounted app contained the photographic-print icon.
- A separate instance of the signed app used temporary preferences and a disposable document. The native Render Video flow refused unapproved replacement. The approved Render Video and Export Time-lapse flows each replaced their test file with a readable H.264 MP4. The About logo and version were inspected in English and Japanese.
- Signatures, bundle identity, architecture, source SHA, checksums, and published asset digests matched. DMG (45,329,078 bytes) `27f2e21477fecb9c8b6a852463878989469f79238ce3adc951e3b3b53c358dc9`. CLI ZIP (34,648,050 bytes) `69458aa1d5b06124187d3c36fd5866a04d625f68967ef60468b82b02413c0e56`. The artifacts are locally signed and unnotarized.
- Installed the verified app at `/Applications/PhotoStore.app`. Its executable SHA-256 is `d9f3a4fa0ba6fe4c1c4d5484ff6c148fbc6d3ea2b19ddd69100557b3891d8d87`. The prior bundle was preserved at `/Applications/.PhotoStore.rollback.20261213-232242.9492.app`. The local build scheduler stayed disabled.

## 2026-12-14 — macOS pen activation

- [Stable release v0.21.15](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.21.15), release ID `480545046`, targets `b671c755eb0b872b71cd4cb29af5db7db9176eef`. The AppKit monitor requests activation on a primary contact addressed to an inactive PhotoStore window and suppresses the activating gesture. Physical Cintiq input awaits confirmation in [issue #50](https://github.com/akiyamasho/PhotoStore/issues/50).
- The mounted Apple silicon app and extracted CLI matched the full source SHA and passed strict local signature and integrity checks. The published DMG (45,327,020 bytes) matches `ad3758142c2c38300c7b3b71d18530ca243f92f329e8d3432607f0d160caa9d9`. The published CLI ZIP (34,638,311 bytes) matches `2b7c75e24adc6156fcb5e62b66e2e3e69601a46702ac0cc0057d58bebd56c873`. The release includes `SHA256SUMS`.
- Installed the verified app at `/Applications/PhotoStore.app`. Its executable SHA-256 is `d8693dec2c55e0a700edd785b52cfa3ceb0c9d9d8b7eb1dd4091d97adea517c0`. The prior bundle was preserved at `/Applications/.PhotoStore.rollback.20261214-003053.80121.app`.

## 2026-12-19 — Codex and Claude Code workflows

- [Stable release v0.22.0](https://github.com/akiyamasho/PhotoStore/releases/tag/v0.22.0), ID `488772771`, and its immutable tag target `f7fe2f053002deed2bb4975784908a792bcf518c`. One local production compilation with one Cargo job, one Rayon thread and nice 10 produced the ARM64 app and CLI. Local hardened signatures, full commit identity, version, package integrity and checksums were verified. Both binaries are unnotarized.
- GitHub asset digests matched the local DMG `72ad62db16fc4badca6e14cc9374fa37cb6675be73525faa762e0bd6a006dcff`, CLI ZIP `b0af4d41e11d2499f20bd6432714cce3295cc40ea376bbf3d4904b09bb2d140e` and SHA256SUMS `e14802a03389c2e65181351400441663f2f950fd27bf9950130402055a443f5a`.
- The verified production app and CLI replaced the installed copies atomically. App executable SHA-256 `d2f5dad0f68dba7a97c426edd8f50ed0a177fc87b5a37b25a90370c6166994a9`, CLI `550082f98b138e7e1a7fd82bd5b8e89fb79b79dbedbc34682373de9dc5e6d3ae`. The prior bundle remains at `/Applications/.PhotoStore.rollback.20261219-132530.94282.app`. No running app was terminated. The local scheduler remained disabled.
- [CLI output and limitations](media/agents-0.22.0/README.md) cover the drawing, animation and video plans. Live MCP clients, native note completion, tablet routing and audio are unverified. Documentation and media follow the immutable source tag without a rebuild.
