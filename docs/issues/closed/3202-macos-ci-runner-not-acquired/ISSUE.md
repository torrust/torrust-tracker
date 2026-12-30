---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3202
spec-path: docs/issues/closed/3202-macos-ci-runner-not-acquired/ISSUE.md
branch: "3202-macos-ci-runner-not-acquired"
related-pr: 3215
last-updated-utc: "2026-12-23 17:56"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - update-github-workflow-actions
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .github/workflows/os-compatibility.yaml
    - .github/workflows/testing.yaml
    - docs/issues/closed/3202-macos-ci-runner-not-acquired/baseline-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3202 - macOS jobs of the OS Compatibility workflow fail when no hosted runner is found

## Goal

A pull request's OS Compatibility run does not go red because GitHub could not find a hosted
macOS machine in time, so nobody has to re-run it by hand.

## Background

The maintainer saw the "Build on macos-latest (stable)" job fail often and pass after a re-run.
It delayed the merge of PR #3172. Re-runs waste runner time and the maintainer's attention, and
red checks that go away on a re-run teach contributors to ignore red checks.

The investigation of 2026-12-09 ([baseline-evidence.md](baseline-evidence.md)) found:

- From 2026-12-01 to 2026-12-09, 25 of the 100 attempts that ran jobs failed (25 %). Every
  failed job was a macOS job (stable or nightly) that ended `cancelled`. Ubuntu and Windows never
  failed.
- No cancelled job got a runner or ran a step. GitHub's annotation on each one says the job "was
  not acquired by Runner of type hosted even after multiple attempts", with a notice about
  capacity constraints for macOS arm64 runners. GitHub gave up after 15 to 36 minutes.
- So the failure is not caused by the code, a hanging step, a `concurrency` cancellation (the
  workflow has no `concurrency` group), or the self-hosted runner. `macos-latest` is a
  GitHub-hosted arm64 image.
- The earlier count "33 of the last 40 runs needed a second attempt" mostly measures the fork-PR
  approval gate: attempt 1 of a fork pull request ends `action_required` without running a job,
  and the approval starts attempt 2. That is normal and not part of this bug.
- Failures come in bursts that match bursts of pull-request pushes. Each run asks for two macOS
  jobs, and a superseded head of the same pull request keeps its macOS jobs queued.

### Causes, ranked

| Rank | Hypothesis | Status |
| --- | --- | --- |
| H1 | GitHub-hosted macOS arm64 capacity: GitHub cannot assign a machine and cancels the job. | Confirmed by GitHub's own annotation on every sampled job. Outside our control. |
| H2 | Our own demand makes it worse: two macOS jobs per run, no cancellation of superseded runs, bursts of agent pushes, and possibly an organization limit on concurrent macOS jobs shared with other Torrust repositories. | Plausible: failures cluster in bursts. The organization limit and other repositories' macOS use are not checked (needs the maintainer's account). |
| H3 | A step hangs. | Ruled out: no step started. |
| H4 | A `concurrency` group cancelled the job. | Ruled out: none is set, and the annotation names the runner. |
| H5 | The gatekeeper's re-run or approval policy. | Ruled out as a cause of failures: it only explains the attempt numbers. |

## Scope

### In Scope

- Change `.github/workflows/os-compatibility.yaml` so pull requests ask for fewer macOS jobs and
  superseded runs release them.
- Decide, with the maintainer, how a run recovers when GitHub still does not assign a macOS
  machine.
- Measure the failure rate before and after, with the method of
  [baseline-evidence.md](baseline-evidence.md).

### Out of Scope

- Dropping macOS coverage altogether.
- Self-hosted macOS runners or paid larger runners (a separate decision for the maintainer).
- The fork-PR approval gate and the gatekeeper's policy.
- Other workflows.

## Proposed Fix

The maintainer adopted options 1 to 3 in the spec review (2026-12-09). Option 4 is a possible follow-up only if AC1 fails.

1. **Cancel superseded pull-request runs.** Add the `concurrency` block that
   `.github/workflows/testing.yaml` already uses (issue #2402): one group per pull request,
   `cancel-in-progress` only for `pull_request`. A new push frees the old head's queued macOS
   jobs. Low risk, same pattern as an existing workflow.
2. **One macOS job per pull request.** Keep `macos-latest` with `stable` on `pull_request`, and
   run `macos-latest` with `nightly` only on `push` (to `develop` and `main`). This halves the
   macOS demand of each pull request. Trade-off: a nightly-only macOS break is found after merge.
3. **Bound the job.** Add `timeout-minutes` (for example 30) to the job. Successful jobs take 1 to
   8 minutes. This does not fix acquisition; it keeps a hung job from holding a runner for six
   hours.
4. **Retry once when not acquired (only if 1 to 3 are not enough).** A small `workflow_run` job
   that re-runs the failed jobs of an OS Compatibility run once, only when every failed job has
   no runner and the annotation says "not acquired". It needs `actions: write` and a careful
   review because it runs in the base repository's context for fork pull requests. Proposed as a
   second step, not part of the first change.

No option changes what the build checks.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260612000000_adopt_sccache_for_ci_bare_builds.md` (the workflow's
  sccache setup stays as it is).
- ADRs to create: none known. Option 2 changes when nightly macOS is checked; this spec records it. Option 4 may need an ADR if adopted, because it adds a privileged workflow.

## Design and Ownership Review

Not applicable: no child processes, asynchronous I/O, or test fixtures.

## Bug-Fix Process

Following `.claude/skills/fix-bug/SKILL.md`:

- Analysis: done, see Background and [baseline-evidence.md](baseline-evidence.md).
- Reproduction: the bug is a property of GitHub's capacity, so it cannot be reproduced on demand.
  The baseline (25 % of executed attempts, 33 cancelled macOS jobs in 9 days) is the reproduction.
- Regression test boundary: there is no unit-test seam for runner assignment. The check is a
  measurement of real runs after the change (scenario M1).
- Fix: the options chosen above.
- Final recheck: the same measurement over the acceptance window.

## Regression Test Strategy

No maintained automatic test can fail for this defect: it depends on GitHub's hosted runner pool.
The regression check is the measurement in M1, repeated with the same API queries as the
baseline, recorded in issue-local `manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T0 | TODO | Maintainer checks the organization's concurrent macOS job limit and whether other Torrust repositories use macOS runners. | Not done here. Moved to T9 of issue #3337. Confirms or rules out the organization-limit part of H2. Needs the maintainer's account; the bot cannot read it. |
| T1 | DONE | Add the pull-request `concurrency` block (option 1). | Same expression as `testing.yaml`. |
| T2 | DONE | Restrict macOS nightly to `push` (option 2). | Matrix `exclude` for `pull_request`, or an `include` list; the job names of the other four jobs stay the same. |
| T3 | DONE | Add `timeout-minutes` (option 3). | 30 minutes: the longest successful job from 2026-12-01 to 2026-12-09 took 10 minutes (Windows); queue time does not count. |
| T4 | DONE | Check whether any required status check names a removed job. | If a required check is "Build on macos-latest (nightly)", the maintainer updates the branch rules before merge. |
| T5 | DONE | Measure for the acceptance window and record the result. | `manual-verification-evidence.md`, same method as the baseline. |
| T6 | DONE | If AC1 fails, write the follow-up for option 4. | AC1 failed. Follow-up: issue #3337, `docs/issues/open/3337-rerun-macos-jobs-without-runner/ISSUE.md`. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 to T3 | One workflow change in `.github/workflows/os-compatibility.yaml` with a comment linking this issue. | One commit after `linter all` passes. |
| T5 | Evidence document and spec progress. | Separate commit after the window closes. |

Every commit is GPG-signed and uses a Conventional Commit message (`ci(os-compatibility): ...`).

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/macos-ci-runner-not-acquired/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes (no separate reviewer check of AC2 to AC4 is recorded; the maintainer accepted AC1 as not met)
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification (none: no reply file was produced)
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-09 17:54 UTC - Claude Code (Claude Opus 5.5) - Investigated the OS Compatibility
  failures of 2026-12-01 to 2026-12-09 and drafted this spec. Cause: GitHub-hosted macOS arm64
  runners not acquired. - [baseline-evidence.md](baseline-evidence.md)
- 2026-12-09 19:03 UTC - Claude Code (Claude Opus 5.5) - Maintainer chose a standalone issue
  (not under EPIC #1840), adopted options 1 to 3 and approved the spec. - this session
- 2026-12-09 19:03 UTC - Claude Code (Claude Opus 5.5) - Created issue #3202 (type Bug) and moved
  the spec to `docs/issues/open/` for the spec-only PR. - https://github.com/torrust/torrust-tracker/issues/3202
- 2026-12-09 20:02 UTC - Maintainer - Merged spec-only PR #3203. - https://github.com/torrust/torrust-tracker/pull/3203
- 2026-12-09 21:12 UTC - Claude Code (Claude Opus 5.5) - T1 to T3 done in `.github/workflows/os-compatibility.yaml`
  (pull-request `concurrency` group, macOS nightly excluded on `pull_request`, `timeout-minutes: 30`).
  T4 blocked: the bot account cannot read the branch rules; the maintainer checks whether
  "Build on macos-latest (nightly)" is a required status check. - implementation PR
- 2026-12-10 09:14 UTC - Maintainer - Merged PR #3215 (T1 to T3), after confirming that "Build on
  macos-latest (nightly)" is not a required status check (T4).
  - https://github.com/torrust/torrust-tracker/pull/3215
- 2026-12-22 17:23 UTC - Claude Code (Claude Opus 5.6) - T5 done: AC1 is not met, 6 of the first 40 executed
  attempts failed (target: at most 2). Every manual re-run that was not superseded got a runner.
  Started T6, the draft for an automatic re-run.
  - [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-22 20:09 UTC - Claude Code (Claude Opus 5.6) - T6 done: issue #3337 created. The maintainer decided in this
  session to close this issue with AC1 recorded as not met; issue #3337 carries the target.
  - https://github.com/torrust/torrust-tracker/issues/3337
- 2026-12-22 20:49 UTC - Claude Code (Claude Opus 5.6) - T0 was never done. Moved it to T9 of issue #3337, after a review
  finding on PR #3338. The completion review of this issue is settled in the pull request that moves
  this folder to `docs/issues/closed/`.
- 2026-12-23 16:41 UTC - Claude Code (Claude Opus 5.6) - PR #3338 was merged on 2026-12-23, which closed this
  issue. Close-out: `status: done`, folder moved to `docs/issues/closed/`, checkpoints and acceptance
  criteria updated. AC1 stays unticked because it is not met, and T0 stays `TODO` because it moved to
  T9 of issue #3337. No retrospective: see the completion review below.
  - https://github.com/torrust/torrust-tracker/pull/3338
- 2026-12-23 17:54 UTC - Claude Code (Claude Opus 5.6) - Correction of the entry above, after a review of PR #3347: the
  acceptance criteria boxes are open again, because their author had ticked them. The evidence for
  AC2 to AC4 did not change. - https://github.com/torrust/torrust-tracker/pull/3347
- 2026-12-23 17:55 UTC - Claude Code (Claude Opus 5.6) - Evidence for the automatic verification checkpoint: the pre-commit
  gate, which runs `linter all`, passed on 2026-12-23 for the commit that moved this folder. The
  pre-push gate passed for the same commit.

## Acceptance Criteria

The boxes are open because no reviewer check of each criterion is recorded. The table in Acceptance
Verification is the author's evidence.

- [ ] AC1: Over at least 40 consecutive executed `pull_request` attempts after the change is
      merged (approval-gate attempts not counted), at most 2 (5 %) fail because a macOS job was
      not acquired. Baseline: 25 %. **Not met** (6 of 40, 15 %). The maintainer decided on
      2026-12-22 to close the issue with this result; issue #3337 carries the target.
- [ ] AC2: The Ubuntu and Windows jobs, and the macOS stable job, still run on every pull request
      with the same build command.
- [ ] AC3: Pushing a new head to a pull request cancels the older head's OS Compatibility run
      (option 1).
- [ ] AC4: macOS nightly still runs on every `push` to `develop` and
      `main`, and no required status check refers to a job that no longer runs on pull requests.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all` (includes the workflow linters)

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Failure rate after the change | Repeat the API queries of [baseline-evidence.md](baseline-evidence.md) for the acceptance window. | AC1 holds. | FAILED | `manual-verification-evidence.md` section V1 |
| M2 | Superseded run is cancelled | Push two heads to one pull request in quick succession and read both runs. | The older run ends `cancelled` by the concurrency group. | DONE | `manual-verification-evidence.md` section V2 |
| M3 | Matrix per event | Read the jobs of one `pull_request` run and one `push` run after the change. | The job list matches the options adopted. | DONE | `manual-verification-evidence.md` section V3 |

Notes:

- Manual verification is mandatory even when automated checks pass.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.

### Disposable Verification Scripts

None planned. The measurement uses the GitHub API queries listed in the baseline.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | M1: not met, 6 of 40. Closed with this result; the target moved to issue #3337 |
| AC2 | DONE | M3 |
| AC3 | DONE | M2 |
| AC4 | DONE | M3, maintainer confirmation of 2026-12-10 |

## Risks and Trade-offs

- GitHub's capacity can stay bad, and AC1 can fail even with fewer jobs. Mitigation: T6 (option 4).
- Option 2 moves nightly macOS breakage to after merge. Mitigation: nightly is already allowed to
  break more often than stable, and the push run reports it on `develop`.
- `cancel-in-progress` also cancels the Ubuntu and Windows jobs of a superseded head. That is
  what `testing.yaml` already does and is the intended behavior.
- The acceptance window depends on pull-request traffic. If 40 executed attempts take more than
  three weeks, the maintainer may accept a smaller sample.

## Implementation Completion Review

- Retrospective: `Not needed`
- Review (2026-12-23 16:41 UTC): AC2 to AC4 are met (M2, M3 and the maintainer's confirmation of 2026-12-10).
  AC1 is not met: fewer macOS jobs per pull request did not bring the failure rate down to the target.
  GitHub's annotation names its macOS capacity as the cause. Whether the organization's own limit on
  concurrent macOS jobs (H2) adds to it is not known; T9 of issue #3337 checks it. No retrospective was needed: that lesson
  and the design it led to are in the background and the plan of issue #3337, and the measurements
  are in `manual-verification-evidence.md`.
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory.
- If no retrospective is needed, add a concise progress-log entry explaining why.
- When an independent reviewer receives this folder-style specification, it writes its result as
  a JSON reply file in the `agent-replies/` folder of the specification, named
  `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #2402 (concurrency group in `testing.yaml`), EPIC #1840 (PR workflow
  performance; not a sub-issue: the maintainer chose a standalone issue on 2026-12-09)
- Related PRs: #3172 (delayed by this failure)
- Workflow: `.github/workflows/os-compatibility.yaml`
