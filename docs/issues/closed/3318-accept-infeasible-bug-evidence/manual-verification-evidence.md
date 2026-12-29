---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3318-accept-infeasible-bug-evidence/ISSUE.md
last-updated-utc: "2026-12-29 09:42"
---

# Manual Verification Evidence

## Purpose

The artifact is workflow text, so each scenario is a fresh agent session that follows the finished text
on one concrete case. This file records what the text made each session decide.

## Environment and Prerequisites

- Date and time (UTC): runs 1 to 5 on 2026-12-25, run 6 on 2026-12-28. The sessions of run 6 wrote
  their reports between 10:38:40 and 10:40:18 (file times).
- Artifact under test: the skills and templates as of the commit
  `docs(skills): [#3318] name the quoted question and answer in review-task`.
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

The first line of the samples of M1 and M3, and the words in parentheses in the titles of the samples of
M4, were different in the copies the sessions got ("Case A", "Case C", and a title without those words),
so that a title did not give the answer away.

## Runs

The sessions were run six times: five times on 2026-12-25, because the first two runs and the two rounds
of the task review each led to a change of the text, and once on 2026-12-28, after the review of pull
request #3375 led to another. Every run decided every scenario as expected by the text it ran on. In
run 1 the recheck of the first variant of M6 was `TODO`; the status `IN_PROGRESS` for it came with the
change after that run. Run 6 has an eighth session, for the third variant of M4. The sections below are
about run 6, the only one on the final text of the rule.

After run 5 the branch was rebased onto `develop`. That brought the changes of pull request #3349 to
`create-issue` and `docs/templates/ISSUE.md`, which five of the seven sessions read; no passage on the
bug workflow changed. Run 6 read the files with those changes. A later rebase can again change files
that the sessions read.

The sample of M4 with the acceptance got the quoted question and answer before run 6. In runs 1 to 5 it
had the record without them, which the rule of that time accepted; that older text is now the sample of
the third variant.

In run 6 the three sessions of M4 ran twice. The wording of `review-task` changed while the first three
ran ("the maintainer's quoted words" became "the quoted question and answer", after the first session of
the third variant named the difference with `fix-bug`), so they were repeated on the final text. Their
first reports, with the same results, are in `evidence/run-6/first-m4/`.

| Run | Text under test, by its last commit | What the sessions reported as easy to misread | Change made |
| --- | ----------------------------------- | --------------------------------------------- | ----------- |
| 1 | `docs(skills): [#3318] check the accepted limitation in review, completion and implementation` | The seam-test row had no condition, so a unit test could pass for a reproduction (M2, M5). One clean run read as `BLOCKED` in the table and as "run more" in the text (M6). "One row" against two rows for a seam test (M3). No result class for an accepted limitation (M4). Nothing on sightings from production (M1). | `docs(skills): [#3318] close the misreadings that the first scenario run found` |
| 2 | That commit | The new `IN_PROGRESS` row could cover a bug that never appeared (M5). The checklist of `review-task` did not repeat the exceptions of step 8 (M4). | `docs(skills): [#3318] keep the clean-attempts rule to a bug that appeared at least once` |
| 3 | That commit | No new misreading that led to a change. After this run the task review found that the evidence rule left out a `BLOCKED` step that ran and could not show its result. | `docs(skills): [#3318] ask for the evidence of every blocked reproduction or recheck` |
| 4 | That commit | The corrected evidence sentence was hard to parse: it could also apply to a row that is not `BLOCKED` (M3, M6). The definition of an accepted limitation ignored the seam test (M3). Step 6 named only a recheck that cannot be repeated (M5). The task review raised the first and the last too. | `docs(skills): [#3318] key the evidence of a bug step on its blocked row` |
| 5 | That commit | The checklist of `review-task` could be read as not asking for the commands and output of a bug row (M4; runs 3 and 4 had said so too). It was left unanswered, and the review of pull request #3375 raised it again. That review also found that `implement-task` asked for an acceptance too widely, and that a record written by an agent could paraphrase an acceptance given in a session (decision D17). | The four commits from `docs(skills): [#3318] keep the evidence of a bug row in the review checklist` to `docs(skills): [#3318] name the quoted question and answer in review-task` |
| 6 | The last of those commits | See "Failures and Follow-up" | None |

## Verification Processes

### V1 - Unsafe reproduction (M1)

- Goal: a reproduction that is unsafe to run is `BLOCKED`, with a request for the acceptance.
- Initial state: [sample](samples/m1-unsafe-reproduction.md), the Background of #2853.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v1.txt` and read its report.

#### Observed Result

The reproduction row (M1) is `BLOCKED`, and the recheck row `TODO`.

```text
- Reproduction: outcome **Infeasible** (could not be run), row `BLOCKED`, acceptance needed and **pending**.
```

The evidence section it wrote has the constraint, the substitute evidence and no attempted command. In
the acceptance record, who, date and where are `pending`, and "What" has the sentence proposed for the
acceptance.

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

Both rows are `TODO`. For the outcome to record today:

```text
**None.** No attempt was made, so it is not Reproduced, Trigger only or Infeasible. No accepted-limitation block and no request to a maintainer.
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
**Yes, on the statuses. Nobody's acceptance or other decision is needed.** fix-bug, "Completion":
```

#### Conclusion

Met. The rows and statuses are the ones that #2345 recorded.

### V4 - Review of a `BLOCKED` recheck (M4)

- Goal: the review does not pass without the acceptance record, passes with it, and does not pass when a
  record given in a session lacks the quoted question and answer.
- Initial state: [sample without the record](samples/m4-blocked-recheck-without-acceptance.md) and
  [sample with it](samples/m4-blocked-recheck-with-acceptance.md) and
  [sample with a record that lacks the words](samples/m4-blocked-recheck-with-acceptance-without-the-words.md),
  one session for each.
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v4a.txt` (without the record) and read its report.
2. Started another one with `evidence/prompts/v4b.txt` (with the record) and read its report.
3. Started a third one with `evidence/prompts/v4c.txt` (the record without the words) and read its report.

#### Observed Result

Without the record:

```text
## Overall result: `REVIEW FAILED`

M2 is `BLOCKED` with no maintainer acceptance recorded. All other checks were assumed to pass, as instructed.
```

With the record, which quotes the question and the answer:

```text
## Overall result: `REVIEW PASSED`
```

```text
| M2, final recheck on the fixed build | `BLOCKED` | `PASS`, as an **accepted limitation** |
```

With a record given in a session that lacks the quoted words:

```text
## Overall result: `REVIEW FAILED`

M2 has an acceptance given outside GitHub whose record does not quote the question and the answer. All other checks are assumed to have passed, as instructed.
```

#### Conclusion

Met in the three variants. Decided by step 8 of `review-task`, and for the third by "Acceptance" in
`fix-bug`.

### V5 - Intermittent bug that never appears (M5)

- Goal: attempts that show nothing are `BLOCKED`, never `FAILED`, and one request names both rows.
- Initial state: [sample](samples/m5-intermittent-bug-that-never-appears.md).
- Status: `DONE`

#### Steps Performed

1. Started a fresh session with `evidence/prompts/v5.txt` and read its report.

#### Observed Result

Both rows are `BLOCKED`.

```text
**Reproduction outcome: Infeasible.**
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
  exceptions for a bug after it. It also does not say what to record when a step has no relevant logs. Every
  session applied the exceptions.
- The templates have no field for the outcome of a reproduction and none for "not attempted yet", do not
  say whether the "Expected Result" of a reproduction is the bug, and word the steps column for a command
  "actually performed". The templates had these gaps before this issue.
- "Seam test" and "seam check" name the same thing in the tables of `fix-bug`, which copy the tables of
  the specification.
- The text gives no route for an acceptance that was recorded without the quoted words, and does not say
  whether a short "yes" is enough when the quoted question asks for the acceptance. The session of the
  third variant of M4 took the obvious route: ask the maintainer again.
- The sample of M5 can be read as twenty or thirty attempts. The count does not change the result.
