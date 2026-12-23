---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: null
github-issue: 3124
spec-path: docs/issues/open/3124-shared-cli-output-contract-crate/ISSUE.md
branch: "3124-shared-cli-output-contract-crate"
related-pr: null
last-updated-utc: "2026-12-22 18:52"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3124 - Create the shared crate for the CLI output contract (JSON formatter, standalone records, panic hook)

> **Copied, not reviewed.** This spec was copied from GitHub issue #3124 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 2, sub-issue #3333). It was **not reviewed against the code** and its
> scope was not changed. The issue was open on GitHub when it was copied (author josecelano-bot).
> Source: <https://github.com/torrust/torrust-tracker/issues/3124>.

## Issue Body

Follow-up of #2766 (EPIC #2758), decision D3 of its `decisions.md`.

The flat JSON formatter, the standalone records (`startup_failure`, `usage_error`, `help`, `panic`) and the panic hook live in the tracker application (`src/bootstrap/logging`). The second consumer now exists: `tracker_client` (see the sibling follow-up) and the e2e runners of #2769 need the same code. Create a small shared crate for the CLI output contract and move that code there, so each binary depends on one implementation.

Done when:

- a new package, named and placed with the package conventions of `docs/packages.md`, holds the formatter, the standalone records and the panic hook, with their unit tests;
- the tracker, `hung-component-tracker`, the profiling binary and `tracker_client` use it, with no behaviour change (the records and exit codes of #2766 stay byte for byte);
- the package catalog and the layer rules (`deny.toml`) are updated, and `cargo machete` and `cargo deny check bans` pass.

Keep the packages cohesive and loosely coupled, and usable on their own by third-party projects (the maintainer's condition in D3).
