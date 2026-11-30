---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/templates/IMPLEMENTATION-RETROSPECTIVE.md
    - docs/issues/open/2902-1347-add-tests-tracker-core/ISSUE.md
    - docs/issues/open/2902-1347-add-tests-tracker-core/lessons.md
    - docs/issues/closed/1349-1347-add-tests-http-core/implementation-retrospective.md
---

# Implementation Retrospective — Issue #2902 Add Tests to the Tracker Core Package

## Purpose

Record evidence-based process improvements discovered while implementing #2902. This is a blameless review of the
implementation approach; it does not replace the acceptance verification in [ISSUE.md](ISSUE.md).

## Outcome

All 62 source files of `packages/tracker-core/src/` were processed through the per-file workflow in seven pull
requests (the specification and the inventory, a plan backfill, and five test slices). Unit-only lines went from 79.32% to
88.87%, regions from 78.62% to 88.16% and functions from 71.98% to 84.22%; unit tests from 157 to 387 (the totals
include the new test modules). The aggregate went from 81.15% to 88.87% of the lines ([coverage-evidence.md](coverage-evidence.md)).
Most of the lines still uncovered are the MySQL and PostgreSQL stores, which only the container suites run. A bounded
cargo-mutants run of the keys, whitelist, torrents and handlers gave 92 caught, 2 missed and 34 unviable mutants out of 128
([mutation-evidence.md](mutation-evidence.md)). The manual run of M1-M3 against a built tracker passed
([manual-verification-evidence.md](manual-verification-evidence.md)). Production code changed in S2 only (the shared extraction of the key row parsing and some corrected
comments, finding F2) and through two bugs the slices found, each fixed by its own issue and session (#3051, #3052); a
third finding (#3055) came from the fix of the first.

## What Went Well

1. **The mutation sweep before the plan found the real gaps.** The ledger decided from line coverage; the sweeps found
   what coverage could not: a return value no test read (row 38), five public methods nobody called (row 40), a scrape
   that could reveal a rejected torrent's swarm (row 43), and seven wiring mutants in the container (row 44). Two of those
   rows were "no change" in the ledger and a third was "delegation".
2. **Bugs went first, each in its own session.** The mutation checks found a panic on an overflowing key duration and a
   race of concurrent whitelist adds. Both were reproduced, handed off with a spec PR before any fix, and fixed in
   their own pull requests, while this issue added no test that pinned the buggy behavior.
3. **One decision per question, with a preview.** Every plan and every completed file was approved before its
   commit, so no slice had a rework of the tests after the review of its pull request except the documentation of S4.
4. **Hand-made named mutants with a revert check.** Every plan lists its mutants and the result, and the file is
   compared with its copy after each run.

## What Changed During Implementation

- **`develop` moved under three slices.** #3042 (secrets redaction) changed the key length rule, the key errors and the
  key display while S4 was in review; the tests had to be adapted in a separate commit and the first re-measurement was
  questioned by the review (every cell equal to the base plus the earlier deltas). The fixes of #3051 and #3052 landed
  while S5 was in progress and the rebase was clean, because the fix sessions adapted the S4 tests themselves.
- **The review loop found process gaps in the records, not in the tests.** The review of the S4 pull request made 10
  findings in two rounds; none was a defect of a test. They concerned figures that were not independent
  measurements, records that still described the pre-rebase tests, slice rows that still read `IN_PROGRESS`, the missing
  `lessons.md`, and an audit record that was created after the first replies.
- **A bounded tool run found a weak test the hand-made sweep missed.** The test of the peerless count expected exactly 1,
  so a method returning 1 passed; one more test was added in the last increment.
- **Coverage tooling cannot see some tests.** The `rstest` tables of the scrape handler and of the S4 in-memory
  whitelist add no measured line; the mutation results are their only evidence.

## What To Change Next Time

1. **Make the mutation sweep part of deciding "no change"**, in the guidance of the plans: run named mutants of every
   public function of a file before the ledger row is closed as no change, whatever its line coverage.
2. **Keep the measurement script in a git-ignored `.py` file under `.tmp/`**, with the base made by reverting the slice's
   diff, so a cleanup of the session scratch folder cannot lose it (shell scripts under `.tmp/` are linted).
3. **Create the audit record from the template before the first reply to a review**, as `process-pr-review` says.
4. **Mutate to two values**: when a test asserts a constant result, run the mutant that returns the constant too.

## Process Improvement Candidates

None is promoted by this issue; they are candidates for a small follow-up of the skills:

- a line in `test-refactor-plans/README.md` guidance (candidate 1 above);
- a check in the plan template that every "no change" row names the mutants that were run.

## Pull Requests

| Slice | PR | Added | Commits | Review submissions | Open to merge |
| --- | --- | ---: | ---: | ---: | --- |
| S0 specification | #2903 | +1,093 | 22 | 29 | 5.1 h |
| S1 statistics | #2988 | +2,068 | 40 | 19 | 24.3 h |
| S2 SQLite | #3009 | +2,559 | 49 | 30 | 18.4 h |
| S1 plan backfill | #3022 | +112 | 4 | 3 | 1.8 h |
| S3 server drivers | #3036 | +257 | 4 | 1 | 18.0 h |
| S4 authentication, whitelist | #3056 | +1,814 | 16 | 16 | 3.4 h |
| S5 torrents, handlers, container | #3098 | pending | pending | pending | pending |

(Commits are the number of commits of the pull request; the review submissions include the bot's own reply
submissions. Figures read from GitHub on 2026-11-30.)
