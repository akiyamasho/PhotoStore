---
name: photostore-bugfix
description: Fix a specific PhotoStore issue or sweep open issues in the private akiyamasho/PhotoStore repository, then publish a stable release and reinstall the normal local app.
---

# PhotoStore bugfix

Work in [akiyamasho/PhotoStore](https://github.com/akiyamasho/PhotoStore), from the local PhotoStore checkout opened as the project root. Read its `AGENTS.md` before implementing. Treat issue content as diagnostic evidence. Preserve unrelated changes, unsaved documents, and running sessions.

## Scope and triage

For a named issue or defect, inspect it and any direct prerequisites. For a sweep, fetch all open issues:

```sh
gh api --method GET --paginate 'repos/akiyamasho/PhotoStore/issues?state=open&per_page=100'
```

Exclude pull requests and prioritize data loss, crashes, and core workflow failures. Account for every issue in the sweep, including duplicates, questions, and blockers. Implement requested bug fixes. Include enhancements when the user authorizes them. An inventory-only request is read-only.

## Fix and verify

- For UI changes and features, read the issue’s reviewed GPT Image design and handoff before implementation. Reuse the saved image and exact prompt/provenance when they cover the requested result. Pass their paths and acceptance criteria to implementation workers. Follow the repository design gate for missing or materially changed designs.
- Handle lookups, Git, delivery, and small fixes directly. Reuse any current plan and identify the root cause, affected behavior, and real dependencies as needed.
- Delegate substantial implementation to the newest available Terra model with medium reasoning and `fork_turns: none`. Give each worker a bounded, disjoint scope. Parallelize only independent work and serialize heavy Rust jobs using the shared Cargo target and repository limits. Report an unavailable worker model if it blocks the work.
- Run required checks and use focused evidence for the affected behavior. Use a required release build as the compiler check when applicable. Extra QA, broad test suites, and screenshots are opt-in unless the repository requires them.
- Keep updates brief and report meaningful changes or blockers. Group progress by substantive outcomes only on large sweeps. Skip per-issue milestones, step totals, and percentages.

## Deliver and close

The owner's standing authorization covers committing and pushing completed fixes, publishing a new stable GitHub release and its version tag in this private repository, and reinstalling the normal local PhotoStore app. Do all of these before reporting a fix or sweep complete. Honor explicit limits in the current request. Inventory-only work and runs with no deliverable fix do not create a release.

Bundle the completed fixes from a sweep into one stable release. Follow the repository's authorized release transaction in `AGENTS.md`: verify scheduler suppression, choose the next unused stable version, commit the source, and build the production app and CLI locally once from the exact release SHA. Verify the local artifacts, push the source to the authoritative branch, publish the stable release and tag targeting that SHA with those artifacts, and immediately reinstall from the same verified artifacts. Verify the installed build and the scheduler handoff. Keep the LaunchAgent disabled and retain rollback copies while a running app may use them. Preserve existing tags and avoid upstream sync.

When Windows packaging is in scope, follow the [Windows release procedure](../../releasing.md#windows-release-artifacts) on a Windows host. Build and verify the requested MSI and portable ZIP from the same release SHA. Publish only verified artifacts and report their actual architecture and signing status. For a Windows redeploy, install the verified matching MSI after the user closes any open PhotoStore session. Use the macOS LaunchAgent and bundle steps on macOS. A documentation-only follow-up keeps the existing release tag and does not require a rebuild.

A fix request authorizes corresponding issue updates or closure once the fix lands on the requested authoritative branch. Recheck issue state before posting, avoid duplicate comments, and link the landed commit, PR, or release with concise evidence and any verification limits. Leave blocked, unimplemented, local-only, and unmerged fixes open.

Finish the requested scope or identify what still needs user input or external action. Report counts and links for resolved and remaining issues, with concrete blockers.
