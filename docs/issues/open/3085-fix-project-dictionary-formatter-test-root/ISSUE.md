---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3085
spec-path: docs/issues/open/3085-fix-project-dictionary-formatter-test-root/ISSUE.md
branch: "3085-fix-project-dictionary-formatter-test-root"
related-pr: null
last-updated-utc: "2026-12-22 18:52"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3085 - Fix the project dictionary formatter test's repository root

> **Copied, not reviewed.** This spec was copied from GitHub issue #3085 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 2, sub-issue #3333). It was **not reviewed against the code** and its
> scope was not changed. The issue was open on GitHub when it was copied (author da2ce7).
> Source: <https://github.com/torrust/torrust-tracker/issues/3085>.

## Issue Body

## Observed behavior

Running `bash contrib/dev-tools/checks/tests/test-format-project-words.sh` from the repository root, as the test instructs, exits 1: fixture setup attempts to copy both scripts from `contrib/contrib/dev-tools/...`, where they do not exist (`contrib/dev-tools/checks/tests/test-format-project-words.sh:8`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:26`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:27`).

The test header says it is run manually rather than by the pre-commit hook or CI (`contrib/dev-tools/checks/tests/test-format-project-words.sh:6`). The pre-commit hook invokes the formatter itself (`contrib/dev-tools/git/hooks/pre-commit.sh:52`); no workflow under `.github/workflows/` names this test.

## Expected behavior

The documented command should find the repository's formatter and hook, run the test's assertions, and exit 0 with its success message (`contrib/dev-tools/checks/tests/test-format-project-words.sh:26`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:27`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:209`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:215`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:217`).

## Cause

`PROJECT_ROOT` climbs three levels from `contrib/dev-tools/checks/tests/`, reaching `contrib/` instead of the repository root (`contrib/dev-tools/checks/tests/test-format-project-words.sh:13`). The test originally used a four-level climb at `contrib/dev-tools/git/tests/`; commit `ffa2aa2c5` moved it alongside the formatter and changed the climb to three levels, although the new directory has the same depth.

## Proposed fix

Restore the four-level climb in `PROJECT_ROOT` (`contrib/dev-tools/checks/tests/test-format-project-words.sh:13`). Acceptance check: from the repository root, `bash contrib/dev-tools/checks/tests/test-format-project-words.sh` exits 0 and reaches the success message (`contrib/dev-tools/checks/tests/test-format-project-words.sh:217`).

## Bug-Fix Process

Use the failing documented command as the initial reproduction; correct the root calculation; rerun the same command and record the result. The existing test covers formatter and pre-commit hook behavior (`contrib/dev-tools/checks/tests/test-format-project-words.sh:2`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:209`).

## Regression Test Strategy

Keep the existing integration test as the regression check: its fixture copies use `PROJECT_ROOT`, so the documented command exercises the incorrect calculation before reaching its final success message (`contrib/dev-tools/checks/tests/test-format-project-words.sh:13`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:26`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:27`, `contrib/dev-tools/checks/tests/test-format-project-words.sh:217`).
