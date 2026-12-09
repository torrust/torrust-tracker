---
semantic-links:
  skill-links:
    - create-issue
    - cleanup-completed-issues
  related-artifacts:
    - docs/issues/README.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/cleanup-completed-issues/SKILL.md
---

# Open Issues

This folder contains folder-style issue specifications for GitHub issues that are currently open.
New primary specs use the allowed uppercase `ISSUE.md` (or `EPIC.md` for an EPIC), allowing
issue-local evidence, plans, and retrospectives to remain in the same directory. Legacy standalone
files are migrated in the planned archive batches tracked by issue #2159.

## Purpose

Open specs are the active implementation backlog for work that has already been formalized in
this repository.

Notes:

- An open GitHub issue opened by a maintainer (josecelano, its bot account josecelano-bot, or da2ce7) must have a spec
  here. A **legacy issue**, filed before the repository became the source of truth, gets its spec copied from the
  issue and marked as not reviewed (some legacy issues are still being synced by EPIC #3194, "Give Every Maintainer Issue Its Spec in the Repository"; its spec is
  the `3194-sync-missing-issue-specs` folder in `docs/issues/`); the issue is analysed again and compared with the current code when work on it starts. A legacy issue that is already done gets
  its spec in [`closed/`](../closed/) in a spec-only pull request that says `Closes #<number>`.
- An issue opened by someone who is not a maintainer can stay GitHub-only. When a maintainer decides to work on it, he
  creates the official spec here.

## References

- Issues index: [../README.md](../README.md)
- Create and update specs: [`.claude/skills/create-issue/SKILL.md`](../../../.claude/skills/create-issue/SKILL.md)
- Move completed specs to closed: [`.claude/skills/cleanup-completed-issues/SKILL.md`](../../../.claude/skills/cleanup-completed-issues/SKILL.md)
