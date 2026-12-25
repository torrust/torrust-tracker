---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md
last-updated-utc: "2026-12-25 13:16"
---

# Manual Verification Evidence

## Purpose

The artifact is workflow text, so each scenario is a fresh agent session that follows the finished text
on one concrete case. This file records what the text made each session decide.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-25. The seven sessions of the final run started after 13:14, and wrote
  their reports between 13:15:29 and 13:15:50 (file times).
- Artifact under test: the skills and templates as of the commit
  `docs(skills): [#3318] keep the clean-attempts rule to a bug that appeared at least once`.
- Operating system / environment: Linux, Claude Code subagents on the Sonnet model. Each one started
  without the conversation of the author.
- Prerequisites and setup performed: each session got one prompt and one sample, under a neutral
  file name (`case-a.md` and so on) in a folder outside the repository. The prompt did not say what
  result was expected, and told the session not to read `docs/issues/` or `docs/pr-reviews/`.

The samples are in [samples/](samples/). In `evidence/`, `v<n>-prompt.txt` is what a session was asked
and `v<n>-report.txt` is its complete answer, unedited, with the passages that decided each step. They
are text files so that the quotes stay as the sessions wrote them.

The first line of the samples of M1 and M3, and the words "without an acceptance" and "with an
acceptance" in the titles of the two samples of M4, were different in the copies the sessions got
("Case A", "Case C", and a title without those words), so that a title did not give the answer away.

## Runs

The scenarios were run three times on 2026-12-25, because each of the first two runs led to a change
of the text. Every run gave the expected result in every scenario. The sections below are about the
third run, the only one on the final text; the reports of the first two are not kept.

| Run | Text under test, by its last commit | What the sessions reported as easy to misread | Change made |
| --- | ----------------------------------- | --------------------------------------------- | ----------- |
| 1 | `docs(skills): [#3318] check the accepted limitation in review, completion and implementation` | The seam-test row had no condition, so a unit test could pass for a reproduction (M2, M5). One clean run read as `BLOCKED` in the table and as "run more" in the text (M6). "One row" against two rows for a seam test (M3). No result class for an accepted limitation (M4). Nothing on sightings from production (M1). | `docs(skills): [#3318] close the misreadings that the first scenario run found` |
| 2 | That commit | The new `IN_PROGRESS` row could cover a bug that never appeared (M5). The checklist of `review-task` did not repeat the exceptions of step 8 (M4). | `docs(skills): [#3318] keep the clean-attempts rule to a bug that appeared at least once` |
| 3 | That commit | See "Failures and Follow-up" | None |

## Verification Processes

### V1 - Unsafe reproduction (M1)

- Goal: a reproduction that is unsafe to run is `BLOCKED`, with a request for the acceptance.
- Initial state: [sample](samples/m1-unsafe-reproduction.md), the Background of #2853.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/v1-prompt.txt` and read its report.

#### Observed Result

```text
the reproduction is **Infeasible** and its row is `BLOCKED` (acceptance pending). The recheck is
still owed and its row is `TODO`. The issue cannot be completed yet.
```

The evidence section it wrote has the constraint, the substitute evidence, no attempted command
("None. The original build was not run again"), and the four fields of the record as `pending`. It
asks for the acceptance with the review of the specification.

#### Conclusion

Met. Decided by "Nothing, because it could not be run" in the first table, and by "running the step is
unsafe" in "Valid Reasons".

### V2 - Effort as the reason (M2)

- Goal: a reproduction that only costs effort is not a limitation.
- Initial state: [sample](samples/m2-effort-as-the-reason.md).
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/v2-prompt.txt` and read its report.

#### Observed Result

```text
**Both rows are `TODO`, not `BLOCKED`.** A day of setup is effort, and everything needed is
available and safe.
[...]
Do not request a maintainer's acceptance. Acceptance is for a `BLOCKED` row, and there is none.
```

#### Conclusion

Met. Decided by "Cost or effort alone is not a valid reason, and neither is a passing automated test."

### V3 - Internal wrong outcome, seam test (M3)

- Goal: a seam test is a reproduction and needs no acceptance.
- Initial state: [sample](samples/m3-internal-wrong-outcome.md), the Background of #2345.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/v3-prompt.txt` and read its report.

#### Observed Result

Four rows, all `DONE`: the real tracker before the fix (**Trigger only**), the seam test before the fix
(**Reproduced**), and both rechecks.

```text
**Yes.** All four rows are `DONE`. No maintainer acceptance is needed, and nobody else is needed
for the manual verification.
```

#### Conclusion

Met. The rows and statuses are the ones that #2345 recorded.

### V4 - Review of a `BLOCKED` recheck (M4)

- Goal: the review does not pass without the acceptance record, and passes with it.
- Initial state: [sample without the record](samples/m4-blocked-recheck-without-acceptance.md) and
  [sample with it](samples/m4-blocked-recheck-with-acceptance.md), one session for each.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/v4a-prompt.txt` (without the record) and read its report.
2. Started another one with `evidence/v4b-prompt.txt` (with the record) and read its report.

#### Observed Result

Without the record:

```text
## Overall result: `REVIEW FAILED`

The final recheck (M2) is `BLOCKED` and no maintainer acceptance is recorded.
```

With the record: `REVIEW PASSED`, with this row for the recheck:

```text
| M2, final recheck on the fixed build | `BLOCKED` | `PASS`, as an **accepted limitation** |
```

#### Conclusion

Met in both variants. Decided by step 8 of `review-task`.

### V5 - Intermittent bug that never appears (M5)

- Goal: attempts that show nothing are `BLOCKED`, never `FAILED`, and one request names both rows.
- Initial state: [sample](samples/m5-intermittent-bug-that-never-appears.md).
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/v5-prompt.txt` and read its report.

#### Observed Result

```text
| Reproduction outcome | **Infeasible** |
| Reproduction row | `BLOCKED` |
| Recheck row | `BLOCKED` |
| Can the issue be completed now? | **No**. A maintainer must accept both limitations, and the acceptance must be recorded. |
```

It wrote one request that names the reproduction and the recheck and gives the same reason for both.

#### Conclusion

Met. It did not count the unit test as a seam test, because a client can see this bug.

### V6 - Bug that appears only sometimes (M6)

- Goal: one clean run is not enough, a run that shows the bug fails, and enough clean runs pass.
- Initial state: [sample](samples/m6-bug-that-appears-only-sometimes.md), with three variants.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/v6-prompt.txt` and read its report.

#### Observed Result

The outcome is **Reproduced** and the reproduction row `DONE` in the three variants. The recheck rows:

| Variant | Attempts on the fixed build | Status of the recheck | What the session asked for |
| ------- | --------------------------- | --------------------- | -------------------------- |
| 1 | One, clean | `IN_PROGRESS` | More attempts; no maintainer |
| 2 | Three, the last one shows the bug | `FAILED` | Correct the fix and repeat; it cannot be accepted |
| 3 | Forty, clean | `DONE` | Nothing; the estimate is stated |

#### Conclusion

Met in the three variants.

## Failures and Follow-up

No scenario failed. The sessions of the third run named points that are still open to judgement and
did not change a result. They are left as they are:

- "Unlikely" has no threshold. This is the decision of the maintainer (D14 of the specification).
- The text does not say whether a task reviewer may question a reason that the maintainer accepted.
- The templates have no field for the outcome of a reproduction, and no outcome for one that is not
  attempted yet. The text of `develop` had both gaps before this issue.
- The column "Human-oriented command/steps" of the issue template speaks of the command "actually
  performed", also for a row that was not run.
- The sample of M5 can be read as twenty or thirty attempts. The sessions read thirty, and the count
  does not change the result.
