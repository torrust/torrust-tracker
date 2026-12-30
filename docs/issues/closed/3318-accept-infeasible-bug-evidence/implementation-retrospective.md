---
semantic-links:
  skill-links:
    - fix-bug
    - review-task
  related-artifacts:
    - docs/issues/closed/3318-accept-infeasible-bug-evidence/ISSUE.md
---

# Implementation Retrospective — Accepted limitation of a bug's reproduction or recheck (#3318)

## Purpose

Record what the implementation of issue #3318 showed about writing and checking workflow text. This is a
blameless review of the approach.

## Outcome

`fix-bug` has the section "Accepted Limitations", with the status of each reproduction and recheck row,
the valid reasons and the acceptance record. The other skills and templates point to it. The
[evidence](manual-verification-evidence.md) has the reports of every scenario run.

## What Went Well

1. The scenarios were run by fresh sessions that did not know the expected result, and each one was asked
   to quote the passage that decided each step and to name what was unclear. The answers were right from
   the first run, and the "unclear" lists were still worth more than the answers.
2. The independent task review compared the text with the maintainer's quoted answers, and found that a
   change described as a clarification replaced part of a decision.

## What Changed During Implementation

- **The rule changed.** After one clean run of a bug that appears only sometimes, the table gave
  `BLOCKED` and the text below it said to run more attempts. The recheck is now `IN_PROGRESS` while more
  attempts can be run. This replaces part of decision D14, and the maintainer confirmed it as D16.
- **"Seam test" got a definition.** Read alone, the first table let an ordinary unit test pass for a
  reproduction, which would have completed a bug without the acceptance that this issue adds.
- **A correction added a new misreading.** The first `IN_PROGRESS` row could also cover a bug that never
  appeared. Run 1 had already said that the rule did not fit such a bug, and that was not answered;
  run 2 repeated it.
- **The evidence rule was too narrow.** It named steps that are "infeasible" and left out one that ran and
  could not show its result. Run 2 reported the same gap in two other sentences, which was not answered
  either; the task review found it.
- **An unanswered point came back in the review of the pull request.** Sessions of runs 3 to 5 said that
  the checklist of `review-task` could be read as not asking for the commands and output of a bug row.
  It was listed as open, and a reviewer of pull request #3375 raised it as a finding.

## Root Cause

The specification has the rule twice, as ten points and as two tables, and `fix-bug` has it as tables and
bullets. The reviews of the specification compared the two forms as text. Nobody applied one form alone
to a case until the scenarios ran, and a reader of a skill does exactly that.

The change to D14 was recorded as made "explicit" because its author judged it by the intent of the rule and
did not compare it with the quoted answer.

## Improvements for Future Work

1. When a skill or template changes what a person or an agent decides, verify it with fresh sessions that
   get the finished text and a case, are not told the expected result, and must list what was unclear.
   Give every "unclear" point a recorded answer, and repeat after each correction. Owner: the "Verification Types" section of `docs/testing.md`, which has no
   example for workflow text. Not changed here, because it is outside the scope of this issue.
2. Keep the reports of every run from the start. Those of the first run had to be recovered later.
3. Before describing a change as a clarification, compare it with the quoted decision it touches. If any
   word of the decision no longer holds, it is a new decision. Owner: "Statements in Your Own Records" in
   `.claude/skills/process-pr-review/SKILL.md`. Not changed here either.

## Avoiding Overcorrection

- A numeric threshold for "unlikely" is not justified: the maintainer decided against a fixed number, and
  every session classified the three variants correctly without one.
- Text corrections that change no decision (a typo, a link) do not need new scenario runs.

## Evidence

- [Specification](ISSUE.md), decisions D14 and D16
- [Manual verification evidence](manual-verification-evidence.md) and the reports in `evidence/`
- [Task review, round 1](agent-replies/task-reviewer-t6-r1.json)
