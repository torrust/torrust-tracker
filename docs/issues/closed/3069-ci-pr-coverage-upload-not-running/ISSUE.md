---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3069
spec-path: docs/issues/closed/3069-ci-pr-coverage-upload-not-running/ISSUE.md
branch: "3069-ci-pr-coverage-upload-not-running"
related-pr: 3251
last-updated-utc: "2026-12-28 10:19"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3069 - ci: the PR coverage upload has not run since the generating workflow was renamed

> **Copied, not reviewed.** This spec was copied from GitHub issue #3069 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 2, sub-issue #3333). It was **not reviewed against the code** and its
> scope was not changed. The issue (author da2ce7) was closed on GitHub when it was copied,
> finished by PR #3251. `status: done` follows the state of the issue on GitHub; this spec does not check what
> PR #3251 changed.
> On 2026-12-25 the spec was moved from `docs/issues/open/` to `docs/issues/closed/`, because the issue is done (maintainer
> decision recorded in EPIC #3194).
> Source: <https://github.com/torrust/torrust-tracker/issues/3069>.

## Issue Body

The pull-request coverage upload workflow has not run since 2026-09-22, because its trigger names a workflow that no longer exists under that name.

### What the tree says (at `develop` `faf291a82`)

- `.github/workflows/upload_coverage_pr.yaml:10` triggers on `workflow_run` of `"Generate Coverage Report (PR)"`.
- `.github/workflows/generate_coverage_pr.yaml:1` is named `Generate Coverage Reports (PR)` (plural).

A `workflow_run` trigger matches the other workflow by its `name:`, so the upload workflow is never started.

### When it changed

`198c0ba57` ("ci(coverage): rename PR coverage workflow"), merged with #2293 on 2026-09-22 (`bbcb34ffa`), renamed the generating workflow and updated the #2222 spec, but not the trigger in `upload_coverage_pr.yaml`.

### What the run records say

- `Upload Coverage Report (PR)`: 1198 runs in total; the newest is from 2026-09-22T11:22:33Z, about an hour before that merge.
- `Generate Coverage Reports (PR)`: still runs on every pull request that touches code (the newest today, 2026-11-26).

So for about two months pull requests have produced coverage artifacts that nothing uploads, and no check reports the gap, because a workflow that is never triggered leaves no failed run.

### Smallest fix

Change the trigger at `.github/workflows/upload_coverage_pr.yaml:10` to `"Generate Coverage Reports (PR)"`, and the comment above it to match.

### To keep it from recurring

A lint step that resolves every `workflow_run.workflows` entry to an existing `name:` under `.github/workflows/` would fail on this kind of rename. This is the entry `implement-workflow-workflow-run-name-unchecked` in the friction register on #2003.

One thing worth checking when the trigger is fixed: the upload job runs in the `coverage` environment with write permissions, and its steps have not run against the current shape of the generating workflow's artifacts since the package-coverage change in #2293.
