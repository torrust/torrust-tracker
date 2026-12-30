---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 2332
spec-path: docs/issues/open/2332-docs-index-omits-existing-areas-and-templates/ISSUE.md
branch: "2332-docs-index-omits-existing-areas-and-templates"
related-pr: null
last-updated-utc: "2026-12-22 18:52"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #2332 - docs: index and directory map omit existing docs areas and two templates

> **Copied, not reviewed.** This spec was copied from GitHub issue #2332 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 2, sub-issue #3333). It was **not reviewed against the code** and its
> scope was not changed. The issue was open on GitHub when it was copied (author da2ce7).
> Source: <https://github.com/torrust/torrust-tracker/issues/2332>.

## Issue Body

## Observed state

`docs/index.md:29` calls itself "the entry point for all project documentation". The `docs/AGENTS.md` directory map describes `index.md` as "Entry point — structured index of every document and subdirectory" (`docs/AGENTS.md:24`). At `develop` `fa698c43` (2026-09-24), both leave out existing entries:

| Entry under `docs/` | Markdown files | In `docs/index.md` | In the `docs/AGENTS.md` map (lines 22-44) |
| --- | ---: | --- | --- |
| `security/` | 16 | no | no |
| `features/` | 4 | no | no |
| `copilot-pr-reviews/` | 1 | no | no |
| `schemas/` | 1 | yes (line 46) | no |
| `application-jobs.md` | 1 | yes (line 38) | no |
| `git-hooks.md` | 1 | yes (line 41) | no |
| `testing.md` | 1 | yes (line 47) | no |

Where the omitted areas state their purpose:

- `docs/security/README.md:3`: "This directory documents security considerations for the Torrust Tracker project, organized by priority level."
- `docs/analysis/AGENTS.md:46` links `features/` as "product-oriented descriptions of desired features".
- `docs/copilot-pr-reviews/` holds one flat record, `pr-2241-copilot-suggestions.md`, and no README.

## Templates

`.github/skills/dev/planning/create-markdown-template/SKILL.md:58-59` requires adding each canonical template "to the catalog in `docs/index.md`".

- The `docs/index.md` template table (lines 156-170) lists 12 of the 14 templates in `docs/templates/`.
- `MANUAL-VERIFICATION-EVIDENCE.md` and `PR-REVIEW-RETROSPECTIVE.md` are missing. Both are catalogued in `docs/templates/README.md` (lines 27 and 29).
- The `docs/AGENTS.md:42` row describes the templates as "(ADR, agent review reports, EPIC, issue, refactor plan, security analysis)".

## Scope of the change

The change is limited to `docs/index.md` and `docs/AGENTS.md`: rows for the seven entries in the first table, and two template rows. No file moves.

## Open dependency

Whether `docs/copilot-pr-reviews/` gets an index row depends on whether that directory stays or migrates into `docs/pr-reviews/`, which is asked on #2003.

## Verification

- Every `docs/` top-level directory and guide appears in `docs/index.md` and in the `docs/AGENTS.md` map.
- Every template in `docs/templates/` appears in the `docs/index.md` template table.
- `linter all` passes.
