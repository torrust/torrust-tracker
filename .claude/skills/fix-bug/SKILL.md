---
name: fix-bug
description: "Investigate and fix a bug: analysis, reproduction, a regression test seen red, the fix, then a like-for-like recheck. Use when the work is a bug, whatever its labels say."
metadata:
  author: torrust
  version: "1.2"
  semantic-links:
    related-artifacts:
      - .claude/skills/create-issue/SKILL.md
      - .claude/skills/write-unit-test/SKILL.md
      - .claude/skills/implement-task/SKILL.md
      - .claude/skills/review-task/SKILL.md
      - .claude/skills/commit-changes/SKILL.md
      - .claude/agents/implementer.md
      - docs/templates/ISSUE.md
      - docs/templates/MANUAL-VERIFICATION-EVIDENCE.md
      - "issue #2226"
      - "issue #2345"
      - "issue #2673"
      - "issue #2853"
---

# Fixing Bugs

Use this skill whenever the requested work is substantively a bug: observed behavior is broken,
incorrect, stale, misleading, unexpectedly failing, or regressed. Apply it even when the issue type,
GitHub label, branch name, or user wording does not say `bug`.

This skill is the canonical bug-fix workflow. Other artifacts should state when to load it and what
sections or evidence are required, but should not duplicate the operational process.

## Required Sequence

Complete these steps in order unless a step is infeasible. When a step is infeasible, record why,
what was attempted, and the strongest substitute evidence before moving on. When that step is the
reproduction (step 2) or the final recheck (step 6), its scenario is `BLOCKED`, never `DONE`, and the
issue is not complete until a maintainer accepts it: see [Accepted Limitations](#accepted-limitations).

1. **Analyze the defect.** Read the issue, reproduction notes, nearby code, and relevant tests.
   Identify the code path that decides the broken behavior and write down the current local
   hypothesis.
2. **Reproduce against a real artifact.** Run the application, CLI, test binary, script, or command
   that demonstrates the bug as a user or operator would see it. Record the exact command,
   toolchain/runtime, relevant output, and logs in issue-local `manual-verification-evidence.md`.
3. **Select the regression-test boundary.** Choose the smallest deterministic maintained test that
   can fail for the defect and pass for the fix. Prefer a unit test at the causal seam. Use an
   integration or end-to-end test only when it is the clearer or only practical boundary, and record
   the rationale.
4. **Prove the regression test is red.** Add the maintained automatic test before changing
   production behavior when practical, run it against the broken implementation, and record the
   failing command and output. If the fix already exists, use the `write-unit-test` skill's
   mutate-then-restore method: reintroduce the bug without staging it, observe the test fail, and
   restore the production file. Try the nearest plausible bug variants when stale or cached state
   could make a weaker test pass.
5. **Fix the code.** Make the smallest production change that addresses the root cause. Keep the
   change scoped to the behavior under investigation.
6. **Verify green and recheck like-for-like.** Rerun the regression test and any focused affected
   tests. Then rerun the original real-artifact reproduction. If it cannot be repeated, or if
   [Status of Each Row](#status-of-each-row) makes its row `BLOCKED` because it could not show its
   result, record the blocking constraint and the strongest substitute evidence, and follow
   [Accepted Limitations](#accepted-limitations).

A passing automated test is not a substitute for the final real-artifact recheck. The recheck proves
that the artifact-level symptom observed at the start is gone. One case differs: when the wrong outcome
is internal and only a seam test can show it (see [Reproduce Before Review](#reproduce-before-review)),
the same observation at the seam on the fixed code is the recheck that decides. The real-artifact
rerun is still recorded, in its own row.

Run the final recheck, and the after measurement when the issue plans one, after the last
production change, including changes made to answer review findings. If production code changes
after them, repeat both, and name in the evidence the commit whose build they ran on. In issue #2505
both were labelled final although later review fixes changed the code they measured, and a reviewer
had to ask for them to be repeated.

## Evidence Requirements

Record evidence in the issue folder so later reviewers can audit what happened without relying on
chat history or retained agent state.

For every bug, create or update `manual-verification-evidence.md` from
`docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`. Include:

- the original symptom and the current hypothesis;
- the real-artifact reproduction command or interaction, with actual output and relevant logs;
- the toolchain, runtime, configuration, database backend, container image, service URL, or other
  environment details that can affect behavior;
- the regression-test boundary selected and why it is the smallest deterministic maintained test;
- red regression-test output for every maintained regression test;
- green regression-test output after the fix;
- the final like-for-like manual recheck output;
- for every `BLOCKED` reproduction or recheck row, whether the step could not be run or ran without
  showing its result: the attempted commands, the blocking constraint (what prevented observing the
  result), and the strongest substitute evidence;
- when no maintained regression test is practical, the same three things for that test; and
- for a `BLOCKED` reproduction or recheck, the acceptance record that
  [Accepted Limitations](#accepted-limitations) describes.

Keep every artifact the evidence relies on in the issue folder, never only under a git-ignored
path such as `.tmp/`; the template's "Preserving Verification Artifacts" section says where.

Identify PR-branch code states by Conventional Commit subject, never by branch commit id: every
rebase onto `develop` rewrites the ids and orphans the cited objects, so a merged evidence file
would point at commits no clone of `develop` carries. Commit ids are durable only for commits
already on `develop`, tags, or external repositories.

Use issue-local notes, not memory, as the source of truth. Traceability and accountability are part
of the project quality bar.

## Accepted Limitations

An **accepted limitation** is a reproduction or a final recheck whose row is `BLOCKED`, because it could
not show its result, and that a maintainer explicitly accepted. The fix changes behavior, so manual verification still applies to it;
one part of it could not be observed. This section covers those two kinds of row only. It adds no way
to finish, and no new condition, for any other scenario.

### Status of Each Row

The manual scenarios table of the specification always has at least one row for the reproduction and one
for the recheck, also when the step cannot be run. A bug with a seam test has two of each: the
real-artifact run and the seam test. Each reproduction row has its own outcome. The outcome and the
status of the row are separate records: a blocked recheck does not change the outcome of the
reproduction. A step that is still owed is `TODO`, or `IN_PROGRESS` once it has started.

A "seam test" in these tables is only the temporary test of an internal wrong outcome that
[Reproduce Before Review](#reproduce-before-review) describes. A unit test for a bug that a client
response, a metric or a log can show is not one, and does not replace either row.

| What the reproduction showed                                                              | Outcome          | Row status | Acceptance needed |
| ----------------------------------------------------------------------------------------- | ---------------- | ---------- | ----------------- |
| The wrong outcome, in all or only some attempts, or in a recorded CI failure (see below)  | **Reproduced**   | `DONE`     | No                |
| The wrong value of an internal outcome, in a seam test                                    | **Reproduced**   | `DONE`     | No                |
| The faulty path, while a seam test in its own row observed the wrong value                | **Trigger only** | `DONE`     | No                |
| The faulty path, and nothing observed the wrong outcome                                   | **Trigger only** | `BLOCKED`  | Yes               |
| Neither the wrong outcome nor the faulty path, in the recorded attempts                   | **Infeasible**   | `BLOCKED`  | Yes               |
| Nothing, because it could not be run                                                      | **Infeasible**   | `BLOCKED`  | Yes               |

| What the recheck showed on the fixed artifact, or at the seam for a seam test                      | Row status | Acceptance needed                    |
| -------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------ |
| The wrong outcome                                                                                  | `FAILED`   | Not possible: the bug is still there |
| A result that bears on the bug and that the broken artifact would not, or would hardly, have shown | `DONE`     | No                                   |
| The same as before the fix, in a real-artifact rerun, while the seam check in its own row shows the right value | `DONE` | No                          |
| Too few clean attempts for a bug that the reproduction showed in some attempts, and more can be run | `IN_PROGRESS` | No: run more attempts             |
| A result that the broken artifact could as well have shown, in any other case                      | `BLOCKED`  | Yes                                  |
| Nothing, because it could not be run                                                               | `BLOCKED`  | Yes                                  |

- `FAILED` means that the run showed a result that contradicts the expected one. `BLOCKED` means that
  the result could not be observed. A reproduction that does not show the bug observed nothing, so it
  is never `FAILED`.
- After an **Infeasible** or **Trigger only** reproduction there is no wrong outcome to compare with. The
  recheck can still be `DONE`: in issue #2853 the build that exhausted the memory of the host could not be
  repeated, but the build with the new default ran and showed the limit in effect, which the broken
  build could not show.
- **A bug that appears only sometimes.** One clean run after the fix proves little, because the broken
  artifact also runs clean sometimes. Record how often the bug appeared before the fix, how many clean
  attempts followed it, and the estimate that connects them. After two failures in ten attempts, ten
  clean runs in a row still happen about one time in nine on the broken artifact (0.8 to the power of
  ten), and thirty about one time in eight hundred. The recheck is `DONE` when the clean runs would be
  unlikely on the broken artifact. Until then it is `IN_PROGRESS`: run more attempts. It is `BLOCKED` only
  when no more can be run. This applies only to a bug that the reproduction showed at least once. For one
  that never appeared there is no such estimate: after the attempts that
  [Valid Reasons](#valid-reasons) asks for, its recheck is `BLOCKED` when it shows the same as the broken
  artifact did.
- **A recorded CI failure** counts as **Reproduced** only when the same test failed on the broken code. Link
  the run, name the commit it ran on, and copy the relevant output, because a linked log can disappear.
  Any other earlier sighting, such as a report or a log from production, is substitute evidence and not
  a reproduction, as in issue #2853.

### Valid Reasons

The maintainer decides. A valid reason is a constraint that the author cannot remove, for example:

- running the step is unsafe: it would damage a machine, data or a production service;
- it needs an environment, hardware or a permission that the author does not have; or
- the bug did not appear in the recorded attempts, and the author knows no way to make it appear.

For the last one, make the attempts convincing: say where and how often the bug was seen before, how
many attempts were made and under which conditions, and why they could have shown it. Running more
often, or under the load where the bug was seen, is a known way to make a bug appear: try it first.

Cost or effort alone is not a valid reason, and neither is a passing automated test. Such a step is still
owed: its row stays `TODO`.

### Acceptance

Ask a maintainer of the repository as soon as the limitation is known: for the reproduction, when the
specification is presented for review; for the recheck, before the completion commit.

- The acceptance is a decision by a person, and it says that the limitation is accepted. Approving the
  specification or the pull request is not an acceptance by itself.
- A comment or a commit from an account that an agent operates only records the decision. It is never
  the acceptance.
- A maintainer may accept a limitation of a fix that they wrote or directed.
- One acceptance may cover the reproduction and the recheck when it names both and the reason is the
  same. Do not ask again before the completion commit then.

Record it in the evidence section of the scenario and in one line of the progress log:

- who accepted it;
- the date (UTC);
- where it was given: the URL of the comment, or a statement of where when it was given outside GitHub,
  for example "maintainer's session with the implementer" (see policy 9 of
  [`AGENTS.md`](../../../AGENTS.md));
- when it was given outside GitHub, the maintainer's words: the question that the maintainer was asked
  and the answer, both quoted and not paraphrased. The record is then the only trace of the decision,
  and an answer that only says to go on is not an acceptance. The quotes go in the evidence section; the
  line of the progress log need not repeat them; and
- what was accepted, in one sentence: the result that could not be observed, and the reason.

The row keeps the status `BLOCKED` after the acceptance, and its evidence cell names the accepted
limitation. In issue #2673 the row for a trigger that could not be reproduced stayed `BLOCKED` with the
maintainer's decision on record. That row was neither the first reproduction nor the final recheck, so it
is an example of the record, not of this rule, and it lacks the date and the place.

### Completion

The manual verification of a bug is complete when each reproduction row and each recheck row is `DONE`,
or `BLOCKED` with its acceptance recorded. A `TODO`, `IN_PROGRESS` or `FAILED` one blocks completion, and
so does a `BLOCKED` one without the record. A `FAILED` recheck cannot be accepted as a limitation.

## Regression-Test Boundary Rules

Prefer this order:

1. **Unit test** at the causal decision seam: fast, deterministic, isolated, and directly explains
   the defect.
2. **Collaboration or integration test** when the behavior is only observable through multiple
   project components or a collaborator-owned rule.
3. **End-to-end test** when the defect is about process boundaries, protocol integration,
   persistence backends, deployment behavior, or real client interaction.
4. **Manual-only evidence** only when no maintained automatic regression test is practical. Record
   why the code cannot be protected appropriately by a maintained test and what follow-up would make
   it testable.

When writing or changing unit tests, use
[write-unit-test](../write-unit-test/SKILL.md). For regression tests, prove the test
guards the bug by observing it fail against the bug. Use mutate-then-restore when the fix is already
present. Record infeasibility only when no maintained automatic regression test is practical, not as
a substitute for proving an existing test fails against the bug.

## Issue-Spec Requirements for Bugs

Bug specifications must include these sections, even when metadata or labels do not identify the
work as a bug:

- `Bug-Fix Process` — the planned or completed analysis, reproduction, regression-test, fix, and
  recheck steps, linked to this skill.
- `Regression Test Strategy` — the selected maintained test boundary, rationale for that boundary,
  and any infeasibility constraints.

The issue spec must also require issue-local `manual-verification-evidence.md` for the initial
reproduction and final recheck, and its manual scenarios table must have at least one row for each. When one of those
rows is `BLOCKED`, the file records the attempted commands, blocking constraint, and strongest substitute
evidence, and [Accepted Limitations](#accepted-limitations) applies.

### Explain the Bug in Plain Terms

The spec background must explain the bug so a reviewer understands it without reading the code:

- what happens, step by step from the input to the wrong outcome;
- which contract, documentation, or expectation it violates; and
- the impact, including whether anything observable is wrong today.

### Reproduce Before Review

Attempt the reproduction while drafting the spec, before asking the maintainer to review it, and
record it in `manual-verification-evidence.md`. State the outcome as exactly one of:

- **Reproduced**: the wrong outcome itself was observed, in every attempt or in some of them.
- **Trigger only**: the faulty code path was reached, but the wrong outcome was not observed. This
  is not a reproduction. Say what prevented observing the outcome and what would observe it. When no
  seam test observed the outcome either, also record the strongest substitute evidence.
- **Infeasible**: the reproduction could not be run, or it ran in a bounded number of recorded attempts
  and showed neither the wrong outcome nor the faulty path. Record the attempted commands, blocking
  constraint, and strongest substitute evidence.

The outcome decides the status of the row: see [Status of Each Row](#status-of-each-row). When the row is
`BLOCKED`, ask for the acceptance together with the review of the specification.

When the wrong outcome is internal (a published event, cached value, or internal state) and no
public surface (client response, metrics, logs) exposes it, a temporary test that captures the
wrong value at the nearest observation seam counts as a reproduction. Record its code verbatim in
the evidence file, revert it, and plan to turn it into the maintained regression test. It needs no
acceptance. A real-artifact run that only reached the faulty path keeps its own row.

### Plan the Regression Test Explicitly

The implementation plan must contain a regression-test task whose expected output is the recorded
red run before the fix, or, when the fix already exists, the red run of the mutate-then-restore
method in step 4 of the Required Sequence, followed by separate fix and green-plus-recheck tasks.

### Pre-Review Self-Check

Before presenting a bug spec for review, confirm:

- [ ] the background contains the plain-language explanation;
- [ ] the reproduction outcome is classified and recorded in `manual-verification-evidence.md`;
- [ ] the manual scenarios table has at least one row for the reproduction and one for the final recheck, and a
      `BLOCKED` reproduction comes with a request for the maintainer's acceptance;
- [ ] the plan has a regression-test task that is proven red before the fix, or by
      mutate-then-restore when the fix already exists;
- [ ] the acceptance criteria match the planned tests (same cases and inputs);
- [ ] every verification row marked `DONE` describes what was actually run, not an intended
      procedure; and
- [ ] the plan follows the Required Sequence order.

## Worked Example

Use the stale activity-metrics cutoff bug as a review-only worked example:

- Issue: issue #2226
- Evidence: the issue-local evidence artifacts attached to issue #2226.

For a bug whose wrong outcome is internal and invisible to clients, metrics, and logs, see
issue #2345: its evidence separates a trigger-only real-tracker run from a temporary event-bus
test that observed the wrong value.

For a reproduction that was infeasible because it was unsafe, see issue #2853. It was completed before
this skill asked for an acceptance, so its table has no reproduction row and the acceptance is only
implied.

Do not change the implementation scope of these issues when updating this workflow.

## Skill Links

Review this skill when changing:

- `.claude/skills/create-issue/SKILL.md` — bug issue-spec requirements and evidence
  policy.
- `.claude/skills/write-unit-test/SKILL.md` — maintained regression-test design and red
  test evidence.
- `.claude/skills/implement-task/SKILL.md` and `.claude/agents/implementer.md` — bug
  workflow invocation by implementation agents.
- `docs/templates/ISSUE.md` — bug-only issue sections and manual evidence requirements.
- `.claude/skills/review-task/SKILL.md` and `.claude/skills/commit-changes/SKILL.md` — the checks of a
  `BLOCKED` reproduction or recheck.
- `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` — the fields of the acceptance record.
- issue #2226 — worked example reference.
- issues #2853 and #2673 — examples of an infeasible reproduction and of a recorded decision.
- issue #2345 — worked example reference for an internal wrong outcome; re-check the reference
  when its evidence is updated or moved to `docs/issues/closed/`.
