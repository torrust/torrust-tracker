---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 1457
spec-path: docs/issues/open/1457-docker-security-overhaul/EPIC.md
epic-owner: null
last-updated-utc: "2026-12-28 20:43"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# EPIC #1457 - Docker Security Overhaul

**Parent EPIC:** none.

> **Copied, not reviewed.** This spec was copied from GitHub issue #1457 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 5, sub-issue #3399). It was **not reviewed against the code** and its
> scope was not changed. The issue was open on GitHub when it was copied (author josecelano).
> The GitHub labels of the issue are `Security` and `EPIC`.
> Source: <https://github.com/torrust/torrust-tracker/issues/1457>.

## Issue Body

Relates to: https://github.com/torrust/torrust-demo/issues/40

Enhance the security of Docker containers used in the Torrust Tracker repository, ensuring robust protection against vulnerabilities and attacks.

If you are a security expert in docker, please consider contributing by adding more subtasks.

Other tasks/practices are specific to running the container. I have added them to the [demo tracker repo](https://github.com/torrust/torrust-demo/issues/40).

cc @da2ce7

## Subissues

The five sub-issues that GitHub links to #1457. Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`. The status
column follows the state of each issue on GitHub when this spec was copied (2026-12-28).

| Order | Issue | Local Spec | Status | Notes |
| ----- | ----- | ---------- | ------ | ----- |
| 1 | #1458 - Docker Security Overhaul: Create Secure Credentials Guide | `docs/issues/open/1458-1457-create-secure-credentials-guide/ISSUE.md` | TODO | Open |
| 2 | #1459 - Docker Security Overhaul: Set Up Security Scanning Workflow | `docs/issues/closed/1459-docker-security-overhaul/ISSUE.md` | DONE | Closed |
| 3 | #1460 - Docker Security Overhaul: Add a linter step to the `container.yaml` workflow | `docs/issues/closed/1460-1457-add-hadolint-to-container-workflow/ISSUE.md` | DONE | Closed |
| 4 | #1461 - Docker Security Overhaul: Implement Image Signing | `docs/issues/open/1461-1457-implement-image-signing/ISSUE.md` | TODO | Open |
| 5 | #1463 - Docker Security Overhaul: Consider using `docker.io/library/rust:slim-trixie` | `docs/issues/closed/1463-1457-use-rust-slim-builder-image/ISSUE.md` | DONE | Closed |

## Progress Tracking

### Progress Log

- 2026-12-28 12:00 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Copied the body of issue #1457 into this spec (EPIC #3194, batch 5, sub-issue #3399); no review against the code.
- 2026-12-28 20:27 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Correction of the entry above, written without reading a clock: the body of issue #1457 was copied into this spec at 18:07:12 UTC (commit time, `git log`). `last-updated-utc` was corrected to 18:07.
- 2026-12-28 20:43 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - `last-updated-utc` is the time of the last edit of this file, from the clock; it now says so, and it follows each later edit (the entry above said it was corrected to the time of the copy, which was not the rule).

## References

- Source issue: <https://github.com/torrust/torrust-tracker/issues/1457>
- Related issues: #3194 (the sync EPIC that created this record), #3399
