# Agent workflow examples

Made on 2026-12-19 with the installed Apple silicon PhotoStore CLI 0.22.0 from [f7fe2f05](https://github.com/akiyamasho/PhotoStore/commit/f7fe2f053002deed2bb4975784908a792bcf518c). All source drawings are original synthetic content authored as [PhotoStore command plans](../../../examples/agents). They use no imported artwork. The images and movies below are canvas output. They contain no desktop screenshots, simulated editor UI, recorded user sessions or personal documents.

| Asset | Production and attribution |
|---|---|
| [Breakwater](breakwater.gif) | Codex-authored pressure sketch and vector layers. The drawing plan opted into recording on a disposable 960 × 540 canvas. After reopening the .pcraft, `recording.exportFrames` wrote 44 JPEGs. FFmpeg scaled them to 720 × 405 and encoded the GIF at 8 fps with a final hold. |
| [Impact](impact.gif) | Codex-authored sky, landscape and 21 original cel layers. `agent.expose` placed 45 frames at 24 fps. The installed CLI rendered the reopened 640 × 360 project directly to GIF. GIF delays round to centiseconds. |
| [Cut](cut.mp4) · [Frame strip](cut.png) | FFmpeg made two H.264 inputs from the Breakwater frames and Impact animation. PhotoStore imported the two silent movies, skipped 0.25 and 0.125 seconds respectively, assembled two 36-frame ranges with `agent.sequence`, and rendered 72 frames at 24 fps. FFmpeg extracted frames 30, 36 and 54 for the strip. |

These examples demonstrate the local CLI with synthetic input. They do not establish live client connectivity, manual pen routing, audio synchronization or performance on a larger project. The time-lapse shows committed agent edits, with no claim of human authorship. The two GPT Image diagrams in [the design folder](../../design/2026-12-19) describe the proposed workflows, separately from these renders. Original project examples are distributed under the repository licenses.
