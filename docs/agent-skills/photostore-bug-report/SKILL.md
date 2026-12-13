---
name: photostore-bug-report
description: File PhotoStore bugs or requested enhancements in akiyamasho/PhotoStore, with a reviewed GPT Image design and implementation handoff for features and UI fixes.
---

# PhotoStore Bug Report

Use this skill when the user asks to report a PhotoStore bug or file a requested enhancement. The only target repository is `akiyamasho/PhotoStore` at `https://github.com/akiyamasho/PhotoStore`, with a local PhotoStore checkout opened as the project root. Never infer a repository from the current directory or issue text, and never route to `storytold/photocraft`.

The report request authorizes creating the corresponding issue or meaningfully updating an exact duplicate without asking again. Merely selecting or automatically discovering this skill does not authorize an issue mutation.

Gather the current conversation's facts faithfully: observed bug, reproduction steps, expected behavior, actual behavior, build/version, OS/device, and error text. Mark missing values as `Unknown`; do not fabricate. Ask only for critical missing information needed to make the report useful. An optional user-provided relevant screenshot can improve the issue but never blocks a text report. Inspect it for relevance and privacy, preserve the original, and compress a copy only when useful. Do not capture unrelated screens or private artwork automatically.

Before creating an issue, check for exact or clearly matching duplicates in the fixed repository. For an observed defect use the existing `bug` label when available. For an enhancement use `enhancement` when available and describe the requested behavior and acceptance criteria. Write a concise descriptive title and a body file with exact intended newlines. Include enough context for a maintainer to reproduce the failure and preserve unknowns explicitly.

## Design handoff

For each UI fix or requested feature, inspect the affected PhotoStore interface, existing components and repository design instructions. Generate a GPT Image mockup showing the proposed interaction and essential states. For a backend-only feature, generate a workflow diagram. Pure non-UI defects use the factual report alone. Use synthetic, project-safe content and respect character-reference and privacy requirements.

Save the image and exact prompt under `docs/design/<YYYY-MM-DD>/<topic>/` with tool, date, input provenance and asset attribution. Inspect the result against the request. Correct misleading details or regenerate an unusable design. Distinguish generated design references from observed product screenshots. If generation fails, file the factual issue with a concrete design blocker and leave the affected implementation pending.

Include a short implementation handoff in the issue: entry point, normal interaction and relevant edge states, existing components or commands to reuse, document/persistence boundaries, exact requested shortcuts, and observable acceptance criteria. Attach the reviewed design to the issue so a sweep worker can see it immediately. Include repository paths for the image and prompt; link to committed files when available. An exact duplicate can receive the missing design and handoff. Check existing attachments first.

The primary agent owns the design and scope. Delegate issue creation and attachment to a named worker using the newest available Terra at medium reasoning with `fork_turns: none`. Supply the reviewed body, literal file paths and target repository. Skill editing or validation alone does not authorize a live issue.

Use the authenticated GitHub CLI against the fixed repository. Check the local command help before relying on attachment flags so the workflow remains portable across CLI versions. The preferred current command is:

```sh
gh issue create --repo akiyamasho/PhotoStore --title "TITLE" --body-file "/absolute/path/body.md"
```

For the reviewed design and any authorized relevant user screenshot, append one attachment per file, for example `--attach "/absolute/path/screenshot.png#Meaningful alt text"`; never pass a placeholder or attach an image merely because the flag is available.

Native `--attach` does not require committing the source image or publishing it elsewhere. Prefer it; keep user evidence out of repository history and public hosts; store generated design references under the repository design policy. If the CLI lacks native attachment support, use an available GitHub browser attachment flow. Do not upgrade the CLI or change credentials without separate authorization.

Attachment failure may still create the issue. Inspect command output and the new issue number or URL before any retry; never create a second issue because an attachment command returned nonzero. On an existing issue, retry attachment at most once after checking the current body. With the current CLI, an attachment-only retry is `gh issue edit NUMBER --repo akiyamasho/PhotoStore --attach "/absolute/path/screenshot.png#Meaningful alt text"`; omitting `--body` preserves the existing body. Report attachment failure truthfully while returning the text issue URL.

Verify the posted issue body and, when supplied, that the optional image was actually received and renders with a minimal check. Return the actual issue URL. Do not perform a live issue or dry-run post merely to validate this skill.

Primary references: [GitHub CLI file attachments](https://docs.github.com/en/github-cli/github-cli/attaching-files-with-github-cli) and the [gh issue create manual](https://cli.github.com/manual/gh_issue_create).
