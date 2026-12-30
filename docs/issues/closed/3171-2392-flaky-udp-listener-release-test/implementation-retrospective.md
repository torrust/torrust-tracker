---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/issues/closed/3171-2392-flaky-udp-listener-release-test/ISSUE.md
    - docs/issues/closed/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md
    - docs/pr-reviews/pr-3289-review/PR-REVIEW.md
    - .claude/skills/implement-task/SKILL.md
---

# Implementation Retrospective - Issue #3171

## Purpose

Record what the work on the flaky UDP listener release test taught about the process. It was
written after the merge, because the independent review found that one was required.

## Outcome

An abandoned startup reports how each started component stopped, and three tests assert those
outcomes instead of binding the released port again. The evidence is V3 to V5 of
`manual-verification-evidence.md`.

## What Went Well

1. Naming the likely holder of the socket (T1) before choosing a fix avoided a change of the release
   ordering that the evidence did not support.
2. The specification was amended, with the maintainer's decision, before the code changed.

## What Changed During Implementation

The plan expected a production defect: a red regression test and a fix of the release ordering. T1
found no evidence of one, and a likely cause outside the application: a child process started by a
concurrent test. The Amendment of 2026-12-14 replaced the plan.

## Root Cause

- **The test asked the wrong source.** A port that can be bound again was a stand-in for "the
  component was stopped and joined". The operating system cannot answer that reliably while other
  tests of the same process start child processes.
- **Claims ran ahead of the evidence.** Four review rounds of PR 3289 corrected sentences that
  presented the likely holder as an observed one.
- **The author closed the review step.** The implementing session ticked its own acceptance
  criteria at close-out and started no reviewer.

## Improvements for Future Work

1. Assert the outcome a component reports, not a side effect in the operating system that other
   tests can disturb. Phase 4 of EPIC #2392 already plans to document this for contributors.
2. Proposed, not applied here: `implement-task` says who ticks the criteria, but not that a session
   that implements without the orchestrator starts the task reviewer itself, before the pull request.
3. Keep the raw output and the hash of the binary of a repeated-run check; V3 has only a summary.

## Avoiding Overcorrection

One flaky test does not justify serializing the suite or forbidding tests that bind a released
address; a wait under a deadline tolerates the delay.

## Evidence

- `ISSUE.md`, the Amendment of 2026-12-14 and the progress log
- `agent-replies/task-reviewer-pr3289-r1.json`
- `docs/pr-reviews/pr-3289-review/PR-REVIEW.md`, F3, F4 and F7 to F9
