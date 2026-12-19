# Local CLI plans

`photostore-cli apply (<file> | --new <json>) --plan <file|-> [--out <file>] [--preview <file.png>] [--max-side <n>] [--verbose] [--overwrite]` runs commands in order in a trusted local session. The plan is a JSON array or JSON Lines (one object per nonblank line), limited to 4 MiB and 1,000 nonempty steps. Named results are limited to 8 MiB in total, and references may expand to at most 8 MiB per step. Unknown step fields are rejected. Each step has an `id`, optional `params` (default `{}`), and optional unique `as` name. A nested `{"$ref":"name.field"}` substitutes a field from a prior named command result; missing names or fields fail the step. Names cannot contain dots. Zero-based array references work too, for example `{"$ref":"ink.layers.0"}`. New outputs use exclusive hard links on the destination volume. Use a local folder that supports them.

```json
[{"id":"layer.new.layer","params":{},"as":"created"}]
```

For example: `photostore-cli apply --new '{"width":512,"height":512}' --plan plan.json --out result.pcraft --preview result.png`. Use `--plan -` to read stdin. Use the command registry (`photostore-cli commands --json`) to discover commands and their result shapes. `--verbose` prints each result; otherwise output is a compact summary. A preview defaults to a maximum side of 1024 pixels; `--max-side` accepts 1–4096. Existing outputs require `--overwrite`, and outputs cannot name the input document, plan, or one another, and symbolic-link output paths are rejected. Saving and previewing occur after all steps succeed; a failure identifies its step. An output failure can still leave another output already written.

This is a trusted local workflow: commands themselves can perform file or other side effects, and those side effects are not rolled back if a later step fails. Only run plans you trust. This command does not change MCP workspace permissions.
