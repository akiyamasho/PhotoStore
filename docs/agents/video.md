# Assemble a cut

Use a trusted local plan for movie import. Keep linked sources available alongside the .pcraft project. This example cuts two movies into five seconds at 24 fps. The first shot starts one second into its source. Use footage with at least three seconds available in each file.

```json
[
  {"id":"layer.videoLayers.newVideoLayerFromFile","params":{"path":"/project/a.mov","createTimeline":false},"as":"wide"},
  {"id":"layer.videoLayers.newVideoLayerFromFile","params":{"path":"/project/b.mov","createTimeline":false},"as":"detail"},
  {"id":"agent.sequence","params":{"fps":24,"clips":[
    {"layer":{"$ref":"wide.layer"},"frames":48,"sourceInSeconds":1},
    {"layer":{"$ref":"detail.layer"},"frames":72}
  ]}},
  {"id":"timeline.setFrame","params":{"frame":48}},
  {"id":"file.export.renderVideo","params":{"path":"cut.mp4","format":"mp4","start":0,"end":119}}
]
```

Save the plan as `cut.json` after changing the paths, then run `photostore-cli apply --new '{"width":1920,"height":1080}' --plan cut.json --out cut.pcraft --preview cut.png --verbose`. The media backend must be available. Inspect the cut in the editor. For frame-accurate output use the renderer, since a live preview can be waiting for a movie frame.

With MCP, work on already imported layers. `command_run` accepts `agent.sequence` with numeric layer IDs and `agent.clips` with `offset` and `limit` (1–256). The local plan's `$ref` syntax is specific to `apply`. Scoped headless rendering accepts PNG sequences and GIF through `file.export.renderVideo` with a relative `dir` under the write root. Movie import and MP4 output use local file paths and remain unavailable through MCP, even with roots.

A sequence takes 1–256 distinct layer IDs. Duplicate a layer to reuse a source. Still layers take a frame count without a source offset. Ranges begin at zero with an exclusive end. Renderer `end` is inclusive. A video cut sets normal speed and replaces prior speed curves. The native clip editor synchronizes linked audio. Existing video timelines require `replace:true`, matching fps and a disabled main-track magnet. Unlisted layers and material outside the cut can remain visible. Use the returned `sequenceEnd` minus one when rendering only the cut.

Timeline creation and each clip edit have separate undo steps. If a later edit fails, earlier edits remain in a live session. Inspect before retrying. The CLI saves the document only after all steps succeed.
