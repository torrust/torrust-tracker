---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3202-macos-ci-runner-not-acquired/ISSUE.md
last-updated-utc: "2026-12-23 16:41"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): data collected 2026-12-22 between 16:55 and 17:21.
- Artifact under test: `.github/workflows/os-compatibility.yaml` on `develop` since PR #3215 was
  merged (`67aacb68e`, 2026-12-10 09:14 UTC).
- Operating system / environment: GitHub-hosted runners, read through the GitHub REST API with the
  bot account.
- Prerequisites and setup performed: none. All queries are read-only.

## Verification Processes

### V1 - Failure Rate After the Change (M1)

- Goal: AC1, at most 2 of at least 40 consecutive executed `pull_request` attempts fail because a
  macOS job was not acquired.
- Initial state: baseline of 25 failed attempts in 100 ([baseline-evidence.md](baseline-evidence.md)).
  The baseline mixes `pull_request` and `push` runs.
- Status: `FAILED`

#### Steps Performed

1. Listed the runs with
   `actions/workflows/os-compatibility.yaml/runs?event=pull_request&created=>=2026-12-10T09:14:38Z`.
2. Read the jobs of every attempt with `actions/runs/<run>/attempts/<n>/jobs`. Attempts without
   jobs are the fork approval gate and are not counted.
3. Read the failure annotation of every cancelled job with `check-runs/<job>/annotations`:
   "not acquired" means GitHub found no runner; "higher priority" means the concurrency group
   cancelled the job.
4. Ordered the attempts by run creation time and attempt number, and counted the first 40.

#### Observed Result

| Sample | Attempts | Not acquired | Superseded | Passed |
| --- | --- | --- | --- | --- |
| First 40 executed attempts (AC1) | 40 | 6 (15 %) | 13 | 21 |
| First 40, superseded attempts left out | 40 | 7 (18 %) | - | 33 |
| All, 2026-12-10 to 2026-12-22 | 147 | 18 (12 %) | 34 | 95 |

The last row includes one run that was still in progress when it was read (51111800722); its macOS
job had already failed. No attempt failed for any other reason.

Every attempt with a job that was not acquired:

| Run | Attempt | macOS job created (UTC) | Wait (min) | In the first 40 | Next attempt |
| --- | --- | --- | --- | --- | --- |
| 48804245184 | 2 | 2026-12-11 14:40 | 15 | yes | not re-run |
| 48810568884 | 2 | 2026-12-11 15:12 | 15 | yes | not re-run |
| 48822920584 | 2 | 2026-12-11 16:17 | 16 | yes | success |
| 48823315859 | 2 | 2026-12-11 16:21 | 19 | yes | superseded by a newer head |
| 48832002649 | 2 | 2026-12-11 17:08 | 19 | yes | not re-run |
| 48838702557 | 2 | 2026-12-11 17:40 | 15 | yes | success |
| 48859441774 | 2 | 2026-12-11 19:35 | 26 | no | success |
| 49375857734 | 1 | 2026-12-14 19:42 | 76 | no | not re-run |
| 49375898194 | 1 | 2026-12-14 19:42 | 65 | no | not re-run |
| 49618290514 | 2 | 2026-12-15 18:44 | 15 | no | success |
| 49622402322 | 2 | 2026-12-15 19:05 | 16 | no | superseded by a newer head |
| 49630459896 | 1 | 2026-12-15 19:42 | 18 | no | not re-run |
| 49631556470 | 2 | 2026-12-15 19:49 | 21 | no | success |
| 49657178075 | 2 | 2026-12-15 22:00 | 15 | no | not re-run |
| 49668395093 | 2 | 2026-12-15 22:59 | 15 | no | success |
| 50374173854 | 1 | 2026-12-18 19:42 | 18 | no | not re-run |
| 50883330217 | 1 | 2026-12-21 19:42 | 15 | no | not re-run |
| 51111800722 | 1 | 2026-12-22 16:37 | 25 | no | not re-run |

Of the 18 failures, 8 were re-run by hand. In 6 the macOS job got a runner and passed. In the other
2 a newer head cancelled the re-run. No re-run failed again for lack of a runner.

`push` runs have no approval gate and none was re-run. They were listed with
`actions/workflows/os-compatibility.yaml/runs?event=push&created=2026-12-10T09:14:00Z..2026-12-22T17:30:00Z`,
and their jobs and annotations were read as in steps 2 and 3. 15 of 40 runs failed: 8 of 27 on
`develop` and 7 of 13 on Dependabot branches. They lost 18 of the 80 macOS jobs (22.5 %). Every job
that did not succeed is a macOS job with the "not acquired" annotation:

| Run | Created (UTC) | Branch | macOS jobs not acquired |
| --- | --- | --- | --- |
| 48512524940 | 2026-12-10 09:14 | develop | nightly |
| 48861581969 | 2026-12-11 19:45 | Dependabot | nightly |
| 49353405985 | 2026-12-14 17:53 | develop | stable |
| 49375749121 | 2026-12-14 19:42 | Dependabot | nightly |
| 49375768895 | 2026-12-14 19:42 | Dependabot | stable |
| 49603314569 | 2026-12-15 17:30 | develop | nightly, stable |
| 49619786274 | 2026-12-15 18:50 | develop | nightly |
| 49624630136 | 2026-12-15 19:13 | develop | stable |
| 49652110088 | 2026-12-15 21:30 | develop | stable |
| 50141215096 | 2026-12-17 19:42 | Dependabot | nightly, stable |
| 50374164073 | 2026-12-18 19:42 | Dependabot | nightly |
| 50883319598 | 2026-12-21 19:42 | Dependabot | nightly, stable |
| 51069497995 | 2026-12-22 13:28 | develop | stable |
| 51111134602 | 2026-12-22 16:34 | develop | nightly |
| 51111694524 | 2026-12-22 16:36 | Dependabot | stable |

#### Conclusion

AC1 is not met. In the pull requests, the share of macOS jobs that were not acquired, leaving out
the superseded attempts, is 18 of 113 (16 %). In the `push` runs it is 18 of 80 (22.5 %). Together that is 36 of 193 (19 %).
In the baseline, which covers both events, it was 33 of 198 (17 %). The change halved the macOS
jobs of each pull request, but one job fails about as often as before.

### V2 - Superseded Run Is Cancelled (M2)

- Goal: AC3.
- Initial state: before PR #3215 the workflow had no concurrency group.
- Status: `DONE`

#### Steps Performed

1. Used the runs of V1 instead of pushing two test heads: real pull requests received newer heads
   during the period.

#### Observed Result

In 34 attempts, the jobs that had not finished were cancelled with a "higher priority" annotation.

#### Conclusion

The concurrency group cancels the older run of a pull request.

### V3 - Matrix per Event (M3)

- Goal: AC2 and AC4.
- Initial state: before PR #3215 both events ran six jobs.
- Status: `DONE`

#### Steps Performed

1. Counted the job names of the 147 `pull_request` attempts of V1.
2. Read the jobs of `push` run 51111134602 on `develop`.
3. Counted the changed lines with `cargo build` in the workflow diff of `67aacb68e`.

#### Observed Result

- `pull_request`: every attempt has the same five jobs: Ubuntu nightly and stable, Windows nightly
  and stable, macOS stable.
- `push`: six jobs, with macOS nightly.
- No changed line contains `cargo build`.
- The maintainer confirmed on 2026-12-10 that "Build on macos-latest (nightly)" is not a required
  status check.

#### Conclusion

The job lists match the adopted options and the build command is unchanged.

## Failures and Follow-up

V1 failed. Fewer jobs do not change the chance that GitHub finds a runner for one job. A re-run
does recover it, so the follow-up is an automatic re-run (option 4):
issue #3337, `docs/issues/open/3337-rerun-macos-jobs-without-runner/ISSUE.md`.
