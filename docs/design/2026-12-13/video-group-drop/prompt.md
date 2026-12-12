# Video group drop design

Generated 2026-12-13 Asia/Tokyo using built-in GPT Image. Input images: none.
Attribution: original synthetic GPT Image interface concept, OpenAI. No private artwork
or known characters. Output `design.png` is a design reference, not a product screenshot.

## Exact prompt

Use case: ui-mockup. Create a PhotoStore dark gray native timeline interaction design board, labeled 'Design reference — not a product screenshot'. Three compact horizontal stages: 1 'Drag Clip B beside Clip A': two separate rows with gray geometric video thumbnails, Clip A from 0s to 5s on top, Clip B from 0s to 3s below, pointer dragging B toward right edge of A, a blue vertical insertion marker at 5s. 2 'Release to create Video Group': one row named 'Video Group 1' containing adjacent Clip A 0–5s and Clip B 5–8s, blue selection border on B, empty space from 8s to 13s; preserve a compact left gutter with lock eye mute icons. Show toolbar controls 'Duration (frames) 390', 'Add 5 seconds', 'Fit timeline to content' above 30fps ruler. 3 'Insert into an existing group': same row contains Clip A, Clip C, Clip B with no overlap and an insertion marker between A and C. Footer notes: 'One drop, one undo. Keep clip source trims and linked audio.' and 'Locked tracks reject drops. Extra timeline space remains editable.' Use synthetic abstract geometric thumbnails only, no people, known characters, or private artwork. Aligned rails, subdued separators, blue accents, legible labels. Conceptual interaction reference, no new modal dialogs.

## Review and handoff

Reviewed rendered board: sequential clips share a timeline row, insertion is visibly
marked, and extra timeline space remains available. Gray padlocks denote existing
unselected controls, not locked destinations; highlighted locked tracks reject drops.
The preview ghost in stage 1 is conceptual; implementation must draw it on the target row.
Use existing native icons/layout. Do not copy the decorative logo or add new toolbar controls.

Implement dragging the body of a clip to another clip's left/right insertion edge:
show an insertion marker, then put clips consecutively on a shared named Video Group
track on release. Support insertion/reordering in existing groups, one undo, and reject
locked source/destination or invalid source-bound operations atomically. Preserve source
trim, keys, linked audio, Smart Object contents, editable layers, and serialization.
Reuse VisualTrack membership without reparenting or flattening layer content, consistent
with docs/plans/video-timeline-2026-11-01.md. Grow timeline for inserted content, preserving
the user's extra editable space policy. Ordinary same-row moves and edge trims remain available.
No shortcuts requested. `Add 5 seconds` and `Duration (frames)` already provide extension.

Reference: Adobe's edit-video-clips-and-audio-in-the-timeline documentation describes
sequential video groups; PhotoStore implementation uses its own existing document model.
https://helpx.adobe.com/photoshop/desktop/add-video-and-animation/organize-and-manage-video-groups/edit-video-clips-and-audio-in-the-timeline.html
