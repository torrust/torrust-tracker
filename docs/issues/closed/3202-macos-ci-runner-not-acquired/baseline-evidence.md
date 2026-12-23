---
spec-path: docs/issues/closed/3202-macos-ci-runner-not-acquired/baseline-evidence.md
last-updated-utc: "2026-12-23 17:56"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/closed/3202-macos-ci-runner-not-acquired/ISSUE.md
---

<!-- skill-link: create-issue -->

# Baseline evidence: macOS jobs not acquired by a hosted runner

Collected 2026-12-09 17:50 UTC by Claude Code (Claude Opus 5.5) with the bot account, from the
GitHub REST API (`actions/workflows/os-compatibility.yaml/runs`, `runs/{id}/attempts/{n}`,
`runs/{id}/attempts/{n}/jobs`, `check-runs/{job_id}/annotations`).

## Window and totals

- Window: OS Compatibility runs created from 2026-12-01 00:00 UTC to 2026-12-09 17:15 UTC
  (80 `pull_request` runs, 20 `push` runs).
- Attempts that ran jobs: 100. Attempts that only waited for fork-PR approval
  (`action_required`, no jobs) are not counted.
- Attempts with at least one failed job: 25 (25 %). In every one of them the only failed jobs are
  macOS jobs.
- macOS jobs that ran: 198. Cancelled: 33 (17 %). Ubuntu and Windows jobs: no failure.
- Queue time of the macOS jobs that succeeded (job `created_at` to `started_at`, sample of 98):
  median 10 s, p90 604 s, max 1923 s.
- Successful macOS jobs take 1 to 8 minutes once they get a runner.

## Why the earlier "33 of 40 runs needed a re-run" count is misleading

For a pull request from a fork, attempt 1 is the approval gate: it ends `action_required` at the
second it is created and runs no job. The approval starts attempt 2, which is the first real
execution. A run with `run_attempt: 2` and conclusion `success` therefore did not need a re-run.
Only the attempts listed below failed.

## Cancellation reason

Every cancelled job has no runner name, no steps, and `started_at` equal to `created_at`. Its
check-run annotations (sampled for 7 jobs on 5 runs from 2026-12-01 to 2026-12-09) all read:

- failure: "The job was not acquired by Runner of type hosted even after multiple attempts"
- notice: "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer
  queue times."

Nobody cancelled the job: GitHub gave up looking for a hosted macOS arm64 machine. The workflow
has no `concurrency` group, so no newer run cancelled it.

## Per-job data

`Wait` is the minutes from job creation to cancellation. `Runner` and `Steps run` are empty for
every row.

| Run | Attempt | Toolchain | Job created (UTC) | Wait (min) | Runner | Steps run |
| --- | --- | --- | --- | --- | --- | --- |
| 48359199946 | 2 | nightly | 2026-12-09 17:19Z | 15 | none | none |
| 48359199946 | 2 | stable | 2026-12-09 17:19Z | 18 | none | none |
| 48359096492 | 2 | nightly | 2026-12-09 17:25Z | 19 | none | none |
| 48358539076 | 2 | stable | 2026-12-09 17:25Z | 19 | none | none |
| 48350732137 | 2 | stable | 2026-12-09 16:36Z | 18 | none | none |
| 48349890852 | 2 | stable | 2026-12-09 16:34Z | 17 | none | none |
| 48348011830 | 2 | nightly | 2026-12-09 16:25Z | 15 | none | none |
| 48277810519 | 2 | nightly | 2026-12-09 10:11Z | 16 | none | none |
| 48145151527 | 1 | stable | 2026-12-08 19:42Z | 15 | none | none |
| 47904158565 | 1 | stable | 2026-12-07 19:50Z | 34 | none | none |
| 47904061456 | 1 | stable | 2026-12-07 19:50Z | 28 | none | none |
| 47904061456 | 1 | nightly | 2026-12-07 19:50Z | 34 | none | none |
| 47903972159 | 1 | stable | 2026-12-07 19:49Z | 30 | none | none |
| 47903972159 | 1 | nightly | 2026-12-07 19:49Z | 24 | none | none |
| 47411017761 | 1 | nightly | 2026-12-04 19:42Z | 15 | none | none |
| 47172087879 | 2 | stable | 2026-12-03 18:18Z | 15 | none | none |
| 47172087879 | 2 | nightly | 2026-12-03 18:18Z | 15 | none | none |
| 47168803318 | 2 | nightly | 2026-12-03 18:02Z | 15 | none | none |
| 47168803318 | 2 | stable | 2026-12-03 18:02Z | 15 | none | none |
| 47082712263 | 2 | nightly | 2026-12-03 10:11Z | 15 | none | none |
| 47075820000 | 2 | stable | 2026-12-03 09:28Z | 16 | none | none |
| 46873423814 | 2 | nightly | 2026-12-02 11:45Z | 15 | none | none |
| 46863833342 | 1 | nightly | 2026-12-02 10:42Z | 17 | none | none |
| 46863037456 | 2 | nightly | 2026-12-02 10:42Z | 19 | none | none |
| 46862453280 | 2 | nightly | 2026-12-02 10:36Z | 15 | none | none |
| 46862453280 | 2 | stable | 2026-12-02 10:36Z | 16 | none | none |
| 46763162681 | 1 | nightly | 2026-12-01 22:46Z | 18 | none | none |
| 46757029764 | 1 | nightly | 2026-12-01 22:11Z | 27 | none | none |
| 46756441537 | 2 | stable | 2026-12-01 22:14Z | 36 | none | none |
| 46756441537 | 2 | nightly | 2026-12-01 22:14Z | 33 | none | none |
| 46755791720 | 2 | stable | 2026-12-01 22:07Z | 33 | none | none |
| 46755499201 | 2 | nightly | 2026-12-01 22:06Z | 30 | none | none |
| 46755499201 | 2 | stable | 2026-12-01 22:06Z | 36 | none | none |

## Failures by day

| Day | Cancelled macOS jobs |
| --- | --- |
| 2026-12-01 | 7 |
| 2026-12-02 | 5 |
| 2026-12-03 | 6 |
| 2026-12-04 | 1 |
| 2026-12-07 | 5 |
| 2026-12-08 | 1 |
| 2026-12-09 | 8 |

The failures come in bursts that match bursts of pull-request pushes (for example 2026-12-01
22:00 to 22:50, 2026-12-03 18:00 to 18:35, 2026-12-09 16:20 to 17:45). Each run asks for two
macOS jobs (stable and nightly).
