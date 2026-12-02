---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/templates/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
---

# Implementation Retrospective — Daemon JSON logs on stderr (#2766)

## Purpose

Record the evidence-based lessons of implementing #2766. This is a blameless review of the
approach; it does not replace the acceptance-criteria verification.

## Outcome

Four pull requests delivered the behavior: the spec (3081), the flat `FlatJson` record and the
readers of the end-to-end suite (3083, 3103), the standalone `startup_failure`, `usage_error`,
`help` and `panic` records with the exit codes 0, 1 and 2 (3114), and the documentation with the
manual verification (3127). The tracker writes its logs as JSON on stderr and nothing on stdout.
Two scenarios did not close: M3 (the container) is `FAILED` and M5 (a panic through the shipped
binary) is `BLOCKED`, so AC8 has only partial evidence. See `manual-verification-evidence.md`.

## What Went Well

1. Splitting the work into a spec PR and implementation PRs let each review stay on one concern.
2. Changing the readers (`logs_parser.rs`, `Docker::logs`) in the same PR as the output kept the
   e2e suite consistent at every merge.
3. Running the real binary for each scenario found problems that the unit tests did not (below).

## What Changed During Implementation

1. **The container entry script writes a shell trace (`set -x`) on stderr** before the tracker
   starts: 66 non-JSON lines in the M3 run. The spec assumed that every stderr line is JSON. Filed
   as #3125; `docs/logging.md` tells readers to use `jq -cR 'fromjson?'` meanwhile.
2. **No shipped binary can panic on demand**, so M5 could only be run with a disposable example
   program. AC8 stays partially proven (the hook, plus the unit tests of `exit_code_after`).
3. **The "before" baseline of the 4.0.0 notes was wrong twice.** The 3.0.0 release panicked on a
   configuration error (exit 101) and parsed no arguments; the development line before 4.0.0 exited
   1 and printed plain text. Reviewers caught both versions of the statement.
4. **Review of PR 3127 took 27 findings**, most of them about the audit record itself (reply URLs,
   a commit id cited by branch, check commands that matched their own text), not about the product.
5. A late fix made the app run in its own task so that a `JoinError` maps to exit 1 (PR 3114).

## Root Cause

1. The spec described the stream from the tracker's code and did not list the other writers of
   stderr (the container entry script, `cargo run`).
2. The manual scenarios were planned without checking that each one has a trigger in a shipped
   binary (M5).
3. The documentation claims about older releases were written from memory of the development line,
   not checked against the released tag.

## Improvements for Future Work

1. When a spec promises a property of a whole stream, its plan lists every writer of that stream,
   including wrappers and entry scripts.
2. A manual scenario names its trigger; when none ships, the spec says so up front and chooses a
   disposable program or drops the scenario.
3. A statement about an older release is checked against that release tag before it goes into the
   documentation.
4. A verification command written into an audit row must not match its own text: anchor it.

## Avoiding Overcorrection

No new rule is needed for the number of review rounds: the findings were small and each was
resolved. A panic trigger in the shipped binary is not justified only to run M5.

## Evidence

- `docs/issues/closed/2766-2758-daemon-json-logging/ISSUE.md`, `decisions.md` and
  `manual-verification-evidence.md` (V3, V5)
- Pull requests torrust/torrust-tracker#3081, #3083, #3103, #3114 and #3127
- Follow-up issues #3122, #3124 and #3125
- `docs/pr-reviews/pr-3114-review/PR-REVIEW.md` and `docs/pr-reviews/pr-3127-review/PR-REVIEW.md`
