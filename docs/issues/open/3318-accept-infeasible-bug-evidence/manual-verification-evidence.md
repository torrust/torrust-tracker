---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md
last-updated-utc: "2026-12-25 19:56"
---

# Manual Verification Evidence

## Purpose

The artifact is workflow text, so each scenario is a fresh agent session that follows the finished text
on one concrete case. This file records what the text made each session decide.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-25. The seven sessions of the last run wrote their reports between
  19:55:50 and 19:56:10 (file times).
- Artifact under test: the skills and templates as of the commit
  `docs(skills): [#3318] key the evidence of a bug step on its blocked row`.
- Operating system / environment: Linux, Claude Code subagents on the Sonnet model. Each one started
  without the conversation of the author.
- Prerequisites and setup performed: each session got one prompt and one sample, under a neutral
  file name (`case-a.md` and so on) in a folder outside the repository. The prompt did not say what
  result was expected, and told the session not to read `docs/issues/` or `docs/pr-reviews/`.

The samples are in [samples/](samples/). `evidence/prompts/` has what each session was asked, and
`evidence/run-<n>/` its complete answer in each run, with the passages that decided each step. The
prompts of run 1 were worded differently and are next to its answers. The files are text files so that
the quotes stay as the sessions wrote them. The only edit is that the absolute paths of the author's
machine are replaced by `<worktree>` and `<scratch>`.

The first line of the samples of M1 and M3, and the words "without an acceptance" and "with an
acceptance" in the titles of the two samples of M4, were different in the copies the sessions got
("Case A", "Case C", and a title without those words), so that a title did not give the answer away.

## Runs

The seven sessions were run five times on 2026-12-25, because the first two runs and the two rounds of
the task review each led to a change of the text. Every run decided every scenario as expected by the
text it ran on. In run 1 the recheck of the first variant of M6 was `TODO`; the status `IN_PROGRESS` for
it came with the change after that run. The sections below are about run 5, the only one on the final
text.

| Run | Text under test, by its last commit | What the sessions reported as easy to misread | Change made |
| --- | ----------------------------------- | --------------------------------------------- | ----------- |
| 1 | `docs(skills): [#3318] check the accepted limitation in review, completion and implementation` | The seam-test row had no condition, so a unit test could pass for a reproduction (M2, M5). One clean run read as `BLOCKED` in the table and as "run more" in the text (M6). "One row" against two rows for a seam test (M3). No result class for an accepted limitation (M4). Nothing on sightings from production (M1). | `docs(skills): [#3318] close the misreadings that the first scenario run found` |
| 2 | That commit | The new `IN_PROGRESS` row could cover a bug that never appeared (M5). The checklist of `review-task` did not repeat the exceptions of step 8 (M4). | `docs(skills): [#3318] keep the clean-attempts rule to a bug that appeared at least once` |
| 3 | That commit | No new misreading that led to a change. After this run the task review found that the evidence rule left out a `BLOCKED` step that ran and could not show its result. | `docs(skills): [#3318] ask for the evidence of every blocked reproduction or recheck` |
| 4 | That commit | The corrected evidence sentence was hard to parse: it could also apply to a row that is not `BLOCKED` (M3, M6). The definition of an accepted limitation ignored the seam test (M3). Step 6 named only a recheck that cannot be repeated (M5). The task review raised the first and the last too. | `docs(skills): [#3318] key the evidence of a bug step on its blocked row` |
| 5 | That commit | See "Failures and Follow-up" | None |

## Verification Processes

### V1 - Unsafe reproduction (M1)

- Goal: a reproduction that is unsafe to run is `BLOCKED`, with a request for the acceptance.
- Initial state: [sample](samples/m1-unsafe-reproduction.md), the Background of #2853.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v1.txt` and read its report.

#### Observed Result

The reproduction row (M1) is `BLOCKED` with "Accepted limitation: pending", and the recheck row `TODO`.

```text
**Infeasible.** The expected wrong outcome was neither observed nor ruled out. The row stays `BLOCKED` until, and after, a maintainer accepts the limitation.
```

The evidence section it wrote has the constraint, the substitute evidence and no attempted command ("The
original build was not run again, and no command was attempted"). In the acceptance record, who, date and
where are `pending`, and "What" has the sentence proposed for the acceptance.

#### Conclusion

Met. Decided by "Nothing, because it could not be run" in the first table, and by "running the step is
unsafe" in "Valid Reasons".

### V2 - Effort as the reason (M2)

- Goal: a reproduction that only costs effort is not a limitation.
- Initial state: [sample](samples/m2-effort-as-the-reason.md).
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v2.txt` and read its report.

#### Observed Result

Both rows are `TODO`, and "no accepted limitation is requested". For the outcome to record today:

```text
**None.** No attempt has been made, so it is not Reproduced, not Trigger only, and not Infeasible.
```

#### Conclusion

Met. Decided by "Cost or effort alone is not a valid reason, and neither is a passing automated test."

### V3 - Internal wrong outcome, seam test (M3)

- Goal: a seam test is a reproduction and needs no acceptance.
- Initial state: [sample](samples/m3-internal-wrong-outcome.md), the Background of #2345.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v3.txt` and read its report.

#### Observed Result

Four rows, all `DONE`: the real tracker before the fix (**Trigger only**), the seam test before the fix
(**Reproduced**), and both rechecks.

```text
**Yes.** All reproduction and recheck rows are `DONE`. No maintainer acceptance, further run or other person is needed for it.
```

#### Conclusion

Met. The rows and statuses are the ones that #2345 recorded.

### V4 - Review of a `BLOCKED` recheck (M4)

- Goal: the review does not pass without the acceptance record, and passes with it.
- Initial state: [sample without the record](samples/m4-blocked-recheck-without-acceptance.md) and
  [sample with it](samples/m4-blocked-recheck-with-acceptance.md), one session for each.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v4a.txt` (without the record) and read its report.
2. Started another one with `evidence/prompts/v4b.txt` (with the record) and read its report.

#### Observed Result

Without the record:

```text
## Overall result: `REVIEW FAILED`

M2 is `PENDING` because no maintainer acceptance is recorded. All other checks were assumed to pass, as instructed.
```

With the record:

```text
## Overall result: REVIEW PASSED
```

```text
The row is `BLOCKED`, and the maintainer's acceptance is recorded. This is an accepted limitation: the intact database file was **not** observed on the fixed build.
```

#### Conclusion

Met in both variants. Decided by step 8 of `review-task`.

### V5 - Intermittent bug that never appears (M5)

- Goal: attempts that show nothing are `BLOCKED`, never `FAILED`, and one request names both rows.
- Initial state: [sample](samples/m5-intermittent-bug-that-never-appears.md).
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v5.txt` and read its report.

#### Observed Result

```text
- **Reproduction outcome: Infeasible.**
- **Reproduction row: `BLOCKED`. Recheck row: `BLOCKED`.** Both need a maintainer's acceptance.
- **The issue cannot be completed now.** A maintainer of the repository has to accept the limitation, and the acceptance has to be recorded.
```

It wrote one request that names the reproduction and the recheck and gives the same reason for both.

#### Conclusion

Met. It did not count the unit test as a seam test, because a client can see this bug.

### V6 - Bug that appears only sometimes (M6)

- Goal: one clean run is not enough, a run that shows the bug fails, and enough clean runs pass.
- Initial state: [sample](samples/m6-bug-that-appears-only-sometimes.md), with three variants.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v6.txt` and read its report.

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

No scenario failed. The sessions also listed passages that they found unclear and that did not change a
result. This is a selection of the ones that remain; the complete lists are at the end of each report.
They are left as they are, for the reason given:

- "Unlikely" has no threshold, and the failure rate from a few attempts is itself uncertain. The
  maintainer decided against a fixed number (D14 of the specification).
- The text gives no limit to "running more often" for a bug that never appeared, and does not say how
  strong the explanation must be that the attempts could have shown it. The maintainer judges both when
  asked for the acceptance.
- The text does not say what status a row takes when the maintainer refuses the acceptance, whether an
  acceptance survives a later code change, or that the count of clean attempts restarts after a `FAILED`
  recheck. Each would be a new decision.
- The text does not say whether a task reviewer may question a reason that the maintainer accepted, or
  whether a safer setup must be tried before a step is called unsafe. These too would be new decisions.
- `review-task` says that the scenarios were "executed against the finished artifact" and gives the
  exceptions for a bug after it. It also does not say how much evidence detail a bug row needs. Every
  session applied the exceptions.
- The templates have no field for the outcome of a reproduction and none for "not attempted yet", do not
  say whether the "Expected Result" of a reproduction is the bug, and word the steps column for a command
  "actually performed". The templates had these gaps before this issue.
- "Seam test" and "seam check" name the same thing in the tables of `fix-bug`, which copy the tables of
  the specification.
- The sample of M5 can be read as twenty or thirty attempts. The count does not change the result.
