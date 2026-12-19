# Three PhotoStore plans

Use PhotoStore 0.22.0 or later. Run the examples from the root of this checkout with a fresh output directory. Each JSON line is an engine command. The CLI interprets result references in a single local session. Read any locally supplied plan before running it. Commands can access files and create outputs before the final project save.

## Breakwater · editable speedpaint

```sh
mkdir -p take/replay
photostore-cli apply --new '{"width":960,"height":540,"background":"#ffefd6","recording":{"enabled":true,"quality":"good"}}' \
  --plan examples/agents/breakwater.jsonl --out take/breakwater.pcraft --preview take/breakwater.png
photostore-cli run take/breakwater.pcraft --cmd recording.exportFrames --params '{"dir":"take/replay"}'
```

The first strokes are a pressure sketch. The plan keeps that layer, hides it by ID and adds editable paths for the sky, mountain, water, foam and spray. Open the project to change individual shapes. Canvas recording is explicitly enabled for this document. Use `recording.status` to check for a pause. To make a short version, export into another empty directory with `"maxFrames":12`. The sampler includes the finished image.

## Impact · frame animation

```sh
mkdir -p take
photostore-cli apply --new '{"width":640,"height":360}' --plan examples/agents/impact.jsonl \
  --out take/impact.pcraft --verbose
photostore-cli run take/impact.pcraft --cmd file.export.renderVideo --params '{"format":"gif","path":"take/impact.gif"}'
```

The 21 named cels occupy 45 project frames at 24 fps. A six-frame pause leads into a fall on twos. Spacing increases, the impact flashes on ones and the embers settle into longer holds. Change a hold in the exposure list to retime the shot. The skyline and moon stay fixed. The final sheet lists visible layer IDs for every frame. The GIF encoder rounds playback delays to centiseconds.

## Cut · two linked movies

Place two of your own 640 × 360 MP4 files, each at least two seconds long, in a fresh `take` directory under the names `establishing.mp4` and `detail.mp4`. The local media backend must be available. Keep the original movies in place for later editing.

```sh
cd take
photostore-cli apply --new '{"width":640,"height":360}' --plan ../examples/agents/cut.jsonl \
  --out cut.pcraft --verbose
```

The cut skips a quarter second of the first movie and an eighth second of the second. Both shots run for 36 frames at 24 fps. The plan renders frames 0 through 71 to `cut.mp4` and saves the timeline and linked sources in `cut.pcraft`. The native editor can apply additional trims or audio edits. Use a trusted local CLI for movie paths.

## Use from a coding agent

Ask Codex or Claude Code to read `photostore-cli skill` and the corresponding topic. For example, ask it to change the sunset palette in a copy of Breakwater, retain the editable ink and return the new project with a preview. CLI plans can generate many marks in a single call. A live client uses `command_run` or `command_batch` with numeric IDs, without the plan's local `as` and `$ref` fields.
