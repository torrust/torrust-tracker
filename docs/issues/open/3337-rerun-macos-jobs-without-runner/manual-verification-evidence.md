---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3337-rerun-macos-jobs-without-runner/ISSUE.md
last-updated-utc: "2026-12-23 16:41"
---

# Manual Verification Evidence

## Verification Processes

### V0 - Reproduction Before the Change

- Goal: show that a run stays red when GitHub finds no macOS runner, and that a re-run recovers it.
- Status: `DONE`
- Outcome: **Reproduced** in real runs. It cannot be triggered on demand, because it depends on
  GitHub's runner pool.

#### Steps Performed

1. Read the runs, attempts, jobs and annotations of the OS Compatibility workflow from 2026-12-10
   to 2026-12-22. The queries and the tables of failed attempts and runs are in section V1 of the
   [evidence of issue #3202](../../closed/3202-macos-ci-runner-not-acquired/manual-verification-evidence.md).
2. Read attempt 3 of the six recovered runs with `actions/runs/<run>/attempts/3/jobs`.

#### Observed Result

- 18 of 147 `pull_request` attempts and 15 of 40 `push` runs failed only because a macOS job was not
  acquired. The 15 `push` runs were never re-run and are still red.
- 8 of the 18 pull-request attempts were re-run by hand. 6 passed and 2 were cancelled by a newer
  head. No re-run failed again for lack of a runner.
- In the six recovered runs only the macOS job ran again: the other four jobs keep the start time
  of the earlier attempt.

| Run | First macOS job gave up (UTC) | Re-run created (UTC) | Runner found after |
| --- | --- | --- | --- |
| 48822920584 | 2026-12-11 16:33 | 2026-12-11 16:38 | 604 s |
| 48838702557 | 2026-12-11 17:56 | 2026-12-11 18:04 | 231 s |
| 48859441774 | 2026-12-11 20:01 | 2026-12-11 20:28 | 303 s |
| 49618290514 | 2026-12-15 18:59 | 2026-12-15 19:05 | 670 s |
| 49631556470 | 2026-12-15 20:09 | 2026-12-15 20:55 | 304 s |
| 49668395093 | 2026-12-15 23:14 | 2026-12-16 12:28 | 4 s |

#### Conclusion

One re-run recovered every run that was not superseded. The sample is small (6), and the shortest
time between the failure and the re-run was 5 minutes, so it does not show what an immediate re-run
does.
