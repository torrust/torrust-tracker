---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3337
spec-path: docs/issues/open/3337-rerun-macos-jobs-without-runner/ISSUE.md
branch: "3337-rerun-macos-jobs-without-runner-spec"
related-pr: null
last-updated-utc: "2026-12-23 18:07"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - implement-workflow
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/implement-workflow/SKILL.md
    - .github/workflows/os-compatibility.yaml
    - contrib/dev-tools/checks/ci-gate/Cargo.toml
    - docs/issues/closed/3202-macos-ci-runner-not-acquired/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3337 - Re-run macOS jobs automatically when GitHub finds no runner

Follow-up of issue #3202 (option 4 of its proposed fix).

## Goal

When an OS Compatibility run fails only because GitHub found no hosted macOS runner, it is re-run
once without a person, on pull requests and on `develop`.

## Background

In plain words: GitHub sometimes has no free macOS machine. It waits at least 15 minutes, gives up
and marks our job as cancelled. The run turns red although nothing is wrong with the code. A person
has to notice it and press "re-run", and then it passes.

Issue #3202 reduced the number of macOS jobs. That was not enough. From 2026-12-10 to 2026-12-22
([evidence](manual-verification-evidence.md)):

- 6 of the first 40 pull-request attempts failed for this reason (target: at most 2).
- 15 of 40 `push` runs failed for this reason, 8 of them on `develop`. Nobody re-ran them, so those
  commits still show a red check.
- One macOS job fails about as often as before: 19 % (16 % in pull requests, 22.5 % in `push`
  runs) against 17 %.
- All 6 manual re-runs that were not superseded got a runner and passed.

## Scope

### In Scope

- A workflow that starts when an OS Compatibility run completes and re-runs its failed jobs once,
  only when the missing runner is the only cause.
- The decision, as a tested Rust tool.
- Runs from `pull_request` (forks included) and `push`.

### Out of Scope

- Re-running jobs that failed for any other reason. A real failure must stay red.
- Other workflows. No other workflow uses macOS runners today.
- Explicit permissions for `os-compatibility.yaml` and the other existing workflows: issues #2495
  and #2496.
- Paid or self-hosted macOS runners.

## Proposed Fix

A new workflow, `.github/workflows/rerun-jobs-without-runner.yaml`, triggered by `workflow_run`
(`completed`) of "OS Compatibility". It collects the run data as JSON, passes it to the tool, and
calls `POST /repos/{owner}/{repo}/actions/runs/{run_id}/rerun-failed-jobs` when the tool says so.

### Decision Rules

Re-run only when all of these are true:

1. The run's conclusion is `failure`.
2. At least one job of the last attempt did not succeed, and every such job is `cancelled`, has no
   runner name, and has a failure annotation that contains "was not acquired by Runner of type
   hosted".
3. No earlier attempt of the run had a job that was not acquired. This is the limit of one automatic re-run.
4. For a pull request, the run's head is still the pull request's head.

The decision is valid only for the attempt it judged. `decide` passes on that attempt number, and
`rerun` stops when the run's current `run_attempt` is different. Otherwise a person could re-run the
run between the two jobs, and a real failure of that new attempt would be re-run. The same check
stops a manual re-run of the `rerun` job alone, which reuses the old decision.

Anything unexpected (no jobs in the last attempt, missing annotation, unknown conclusion) means no
re-run. An earlier attempt without jobs is normal: it is the approval gate of a fork.

Why these rules:

- **The attempt number cannot be the limit.** For a fork, attempt 1 is often the approval gate, so
  the first real execution is attempt 2.
- **An old run must not be re-run.** All runs of a pull request share one concurrency group. A
  re-run of an old head would cancel the run of the new head. `docs/self-hosted-runner.md` gives the
  same warning for manual re-runs.
- **`workflow_run.pull_requests` is empty for forks**, so the workflow finds the pull request by
  head repository and branch.

### Security

The workflow runs in the base repository's context, also for fork pull requests. It needs no secret
and no stored token: it uses the `GITHUB_TOKEN` that GitHub creates for each job and that expires
when the job ends. The work is split into two jobs, so the job that runs our code cannot write:

| Job | Permissions | What it does |
| --- | --- | --- |
| `decide` | `actions: read`, `checks: read`, `pull-requests: read`, `contents: read` | Checks out the default branch, reads the run data, runs the tool. |
| `rerun` | `actions: write`, `pull-requests: read` | Runs only when `decide` says so. Repeats the head check, checks the attempt, and sends the re-run request. No checkout, no third-party action, no tool. |

The top-level `permissions` are empty (`permissions: {}`). As issues #2495 and #2496 ask for the
existing workflows, every grant has a consumer:

| Grant | Consumer |
| --- | --- |
| `actions: read` | Reading the run, its attempts and its jobs. |
| `checks: read` | Reading the annotations of the cancelled jobs. |
| `pull-requests: read` | Finding the pull request and its current head. |
| `contents: read` | Checking out the default branch. |
| `actions: write` | The re-run request. |

Other rules:

- It never checks out, builds or runs pull-request code, and downloads no artifacts.
- It uses no build cache.
- Values that a fork controls, such as the branch name, reach the shell only through environment
  variables, never through `${{ }}` inside a script.

What `actions: write` allows: re-run, cancel, start, approve and delete workflow runs, and delete
caches and artifacts. It does not allow changing code, releases, issues or pull requests, and it
does not show secrets. GitHub has no smaller permission for a re-run.

The largest thing it can start is a package release. `deployment-packages.yaml` can be started by
hand and publishes a crate to crates.io. Its `deployment` environment asks for no approval; it only
accepts branches that match `releases/**/*` (environment settings read on 2026-12-22, not tested).
So the token could start a release from an existing branch of that kind. It cannot create one,
because it has no `contents: write`. This is why the job that holds the token runs no checkout, no
tool and no third-party action.

What a hostile pull request can gain: one extra run of its own code, which had already been allowed
to run. It cannot fake the condition with a step, because rule 2 needs a job without a runner. T1
checks that a re-run is not a way around the approval of fork runs.

### Workflow Name

`workflow_run` finds the other workflow by its `name:`. If "OS Compatibility" is renamed, the re-run
stops without any failed check. This happened to the coverage upload for more than two months
(issue #3069). A test compares the name in the trigger with the `name:` in `os-compatibility.yaml`.

### Alternatives Considered

| Alternative | Why not |
| --- | --- |
| Keep re-running by hand | This is today's cost, and `push` runs are not re-run at all. |
| Run macOS only on `develop` or on a schedule | No red pull requests, but macOS breaks are found after merge, and `develop` stays red. It is the fallback if the re-run does not work. |
| A service outside GitHub, or an AI agent | It needs a long-lived token with write access to Actions, a machine and monitoring. An agent also reads text that outsiders write and does not always decide the same way. The rules here are fixed, so a workflow is enough. |
| Decide in an inline script in the workflow | The `implement-workflow` skill asks for decisions in a tested tool. |
| Intel macOS runners | GitHub's notice names only arm64 capacity. Not tested: availability and remaining lifetime of those images are unknown. |

## Decisions of the Maintainer

The maintainer approved this specification and both recommendations below on 2026-12-22, in the
Claude Code session that wrote it.

1. **Dependabot branches.** The workflow has no branch filter on `push`, so each Dependabot pull
   request runs twice: once for `push` (two macOS jobs) and once for `pull_request` (one). Limiting
   `push` to `develop`, `main` and `releases/**/*`, as `container.yaml` does, removes those two
   jobs. Decision: include it here as T5.
2. **Fate of issue #3202.** Its AC1 is not met. Decision: close it with that result recorded, and
   let this issue carry the target.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: "Re-run CI jobs automatically only when no runner was acquired", in `docs/adrs/`.
  It records the privileged workflow, what its token could start (package releases included), its
  limits and the rule that real failures are never retried.

## Design and Ownership Review

- The workflow owns the trigger, permissions, API calls and the re-run request.
- The tool owns the decision. It reads JSON, writes one JSON object with the decision and the
  reason, and uses no network, token or GitHub environment variables.
- Preferred location: a subcommand of `contrib/dev-tools/checks/ci-gate`, which already holds CI
  decisions. If its command-line contract does not fit, a separate package next to it.
- The job has a `timeout-minutes` limit. If it fails, the original run stays red, as today.
- Design-review checkpoint: after the first passing decision test.

## Bug-Fix Process

Following `.claude/skills/fix-bug/SKILL.md`:

- Analysis: see Background and issue #3202.
- Reproduction: **Reproduced** in real runs ([evidence](manual-verification-evidence.md), V0).
- Regression-test boundary: unit tests of the decision, with JSON based on real runs.
- Red evidence: the decision tests run before the rules exist (T2).
- Fix: T3 and T4.
- Final recheck: the measurement of T7.

## Regression Test Strategy

The decision is the only part that can be tested without GitHub, so the tests are there:

| Case | Expected |
| --- | --- |
| Only macOS not acquired, first execution | re-run |
| Same, but first execution is attempt 2 after the approval gate | re-run |
| macOS not acquired, and an earlier attempt had the same failure | no re-run |
| macOS not acquired, and another job failed in a step | no re-run |
| macOS job failed in a step on a runner | no re-run |
| macOS not acquired, and another job `cancelled` or `timed_out` on a runner | no re-run |
| `pull_request` run whose pull request is not found | no re-run |
| Job cancelled by the concurrency group | no re-run |
| Pull request has a newer head | no re-run |
| Cancelled job without annotations, or no jobs in the last attempt | no re-run |
| Cancelled job that had a runner and carries the annotation text | no re-run |
| `push` run with both macOS jobs not acquired | re-run |
| Three executions: not acquired, then a real failure, then not acquired | no re-run |
| A real failure first, then only macOS not acquired | re-run |
| A real failure together with a job not acquired first, then only macOS not acquired | no re-run |
| Failed run in which every listed job succeeded | no re-run |

One more test checks the workflow name (see Workflow Name).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Check in a fork that a `workflow_run` job with `actions: write` can re-run the failed jobs of a completed run. | A job cancelled by hand can stand in for the missing runner. Record whether a re-run of a fork pull request waits for approval again; if a fork cannot show it, T6 does. |
| T2 | TODO | Write the decision tests. | Red output recorded in the evidence file. |
| T3 | TODO | Implement the decision. | Tests green. |
| T4 | TODO | Add the workflow, first in report-only mode: it prints the decision and does not re-run. | Only the `decide` job, so the workflow has read permissions only. |
| T5 | TODO | Limit `push` to `develop`, `main` and `releases/**/*`. | Approved, see Decisions of the Maintainer. |
| T6 | TODO | Read the report-only decisions on real runs, then add the `rerun` job with `actions: write` in a second pull request. | Before that pull request: M3 is done, and there is at least one correct "re-run" and one correct "no re-run" decision. |
| T7 | TODO | Measure and record the result. | AC1. |
| T8 | TODO | Write the ADR and document the behavior for contributors. | |
| T9 | TODO | Maintainer checks the organization's limit on concurrent macOS jobs and whether other Torrust repositories use macOS runners. | Moved from T0 of issue #3202. Expected output, recorded in `manual-verification-evidence.md` of this folder: the limit, the list of repositories, and how many macOS jobs they ran at the same time during at least one burst of failures. If the last part cannot be obtained, record that the question stays open. It answers whether our own demand adds to GitHub's lack of capacity: if the Torrust repositories together reach the limit, a re-run during a burst joins the same queue (see Risks). Needs the maintainer's account. It does not block T1 to T6. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T2, T3 | The decision tool with its tests. | Commit after focused tests and the design review. |
| T4, T8 | The workflow in report-only mode, the ADR and the documentation. | Commit after `linter yaml`. |
| T5 | The `push` filter. | Separate commit. |
| T6 | The `rerun` job and its `actions: write` permission. | Separate pull request, after M3. |
| T7 | Evidence and spec progress. | Separate commit. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/rerun-macos-jobs-without-runner/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification (the independent reviewers are
      named in [Agents and Artifacts](../../../agents/orchestration.md#agents-and-artifacts))
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-22 17:24 UTC - Claude Code (Claude Opus 5.6) - Drafted the spec after AC1 of issue #3202 was not
  met. - [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-22 18:08 UTC - Claude Code (Claude Opus 5.6) - Split the workflow into a read-only job and a job with
  `actions: write`, after a security question from the maintainer in the spec review.
- 2026-12-22 18:10 UTC - Claude Code (Claude Opus 5.6) - Aligned the permissions with issues #2495 and #2496, at
  the maintainer's request, and added the workflow-name test because of issue #3069.
- 2026-12-22 20:09 UTC - Claude Code (Claude Opus 5.6) - The maintainer approved the spec and both recommendations in
  this session. Created issue #3337 (type Bug) and moved the spec to `docs/issues/open/` for the
  spec-only PR. - https://github.com/torrust/torrust-tracker/issues/3337
- 2026-12-22 20:49 UTC - Claude Code (Claude Opus 5.6) - Changed the spec after the first review of PR #3338: attempt
  check before the request, package release named as the largest risk of the token, four more test
  cases, read-only report mode, M3 before T6, rates split by event, and T9 taken over from #3202.
  - docs/pr-reviews/pr-3338-review/PR-REVIEW.md
- 2026-12-22 21:20 UTC - Claude Code (Claude Opus 5.6) - Changed the spec after the second review of PR #3338: rule 3 names
  jobs that were not acquired, four more test cases, M5 for the attempt check, and the order of M3
  in AC2. - docs/pr-reviews/pr-3338-review/PR-REVIEW.md
- 2026-12-23 17:57 UTC - Claude Code (Claude Opus 5.6) - T9 now names its expected output, where to record it and the
  question it answers, after a review of PR #3347. - https://github.com/torrust/torrust-tracker/pull/3347
- 2026-12-23 18:07 UTC - Claude Code (Claude Opus 5.6) - T9 also asks for the macOS jobs that ran at the same time during a
  burst, after the second review of PR #3347. - https://github.com/torrust/torrust-tracker/pull/3347

## Acceptance Criteria

- [ ] AC1: Of at least 40 consecutive executed OS Compatibility runs (`pull_request` and `push`,
      superseded runs left out) after the re-run is enabled, at most 2 (5 %) end red because a macOS
      job was not acquired, without any manual re-run.
- [ ] AC2: A run with any other failed job is never re-run automatically, and M3 was recorded before
      the `rerun` job was added.
- [ ] AC3: A run is re-run automatically at most once.
- [ ] AC4: A run of an old pull-request head is not re-run, and no request is sent when the run has a
      newer attempt than the one judged.
- [ ] AC5: Each job has only the permissions listed in Security, the job with `actions: write` checks
      out nothing and uses no third-party action, and no job checks out pull-request code.
- [ ] AC6: Every case in Regression Test Strategy has a passing test, and a test fails when the
      workflow name in the trigger does not match `os-compatibility.yaml`.
- [ ] AC7: Code Scanning reports no new finding for the workflow.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- The tests of the decision tool's package
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M0 | The fault before the change | Read the real runs. | Red runs caused only by a missing runner. | DONE | `manual-verification-evidence.md` section V0 |
| M1 | Re-run on a fork pull request | Read a real run whose macOS job was not acquired. | One automatic re-run of the macOS job only. | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Re-run on `develop` | Same, for a `push` run. | One automatic re-run. | TODO | `manual-verification-evidence.md` section V2 |
| M3 | Real failure, before T6 | Read the decision for a run with a compile error, for example in a fork. | The decision is "no re-run"; the run stays red. | TODO | `manual-verification-evidence.md` section V3 |
| M4 | Failure rate | Repeat the measurement of issue #3202. | AC1 holds. | TODO | `manual-verification-evidence.md` section V4 |
| M5 | Old decision | After an automatic re-run, re-run only the `rerun` job by hand. | It stops at the attempt check and sends no request. | TODO | `manual-verification-evidence.md` section V5 |

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | M4 |
| AC2 | TODO | Tests, M3 |
| AC3 | TODO | Tests, M1 |
| AC4 | TODO | Tests, M5 |
| AC5 | TODO | Workflow review |
| AC6 | TODO | Test output |
| AC7 | TODO | Code Scanning after merge |

## Risks and Trade-offs

- **The re-run may not find a runner either.** The sample is 6 re-runs, all at least 5 minutes after
  the failure. If the limit is the organization's own (T9), a re-run during a burst joins the same
  queue. If AC1 fails, consider a delay before the re-run or the fallback in Alternatives.
- **Later results.** A failed run stays red for a moment, then waits again, possibly 15 minutes or
  more.
- **The annotation text is not a documented contract.** If GitHub changes it, nothing is re-run and
  we are back to today's behavior.
- **A new head or attempt can arrive between the checks and the re-run.** The re-run could then
  cancel the new head's run or repeat a real failure. The window is seconds; the checks run
  immediately before the request.
- **Privileged workflow.** See Security. The decision input is data only.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #3202 (cause, baseline and first fix), #2402 (concurrency groups),
  #2495 and #2496 (explicit workflow permissions), #3069 (trigger lost by a rename)
- Related PRs: #3215 (first fix)
- Workflows: `.github/workflows/os-compatibility.yaml`, `.github/workflows/upload_coverage_pr.yaml`
  (existing `workflow_run` example)
