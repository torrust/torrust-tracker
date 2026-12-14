---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/issues/closed/3173-num-want-parity/ISSUE.md
    - docs/pr-reviews/pr-3223-review/PR-REVIEW.md
    - docs/templates/IMPLEMENTATION-RETROSPECTIVE.md
---

# Implementation Retrospective — num_want / numwant parity (#3173)

## Purpose

Record evidence-based process improvements discovered while implementing
[issue #3173](ISSUE.md). This is a blameless review of the implementation approach; it does not
replace the acceptance-criteria verification, which the independent task review records in
`agent-replies/task-reviewer-pr3223-r1.json`.

## Outcome

Pull request 3223 merged the fix: a UDP `num_want` of `0` now means zero peers, like HTTP
`numwant=0`; a UDP `num_want` below `-1` is refused with a BEP 15 error packet; the conversion is
fallible and lives in `udp-core` (`peer_builder::peers_wanted`); and `PeersWanted::from_client_request`
is gone from `tracker-core`. HTTP production code did not change. The tests that prove it sit at every
layer plus one cross-protocol parity test (`tests/num_want_parity.rs`). The independent task review
found acceptance criteria AC1 to AC9 passing.

## What Went Well

1. The spec-first order held: the spec was reviewed and merged before any code, and the five
   decisions (D1 to D5) were settled one at a time with the maintainer, with the alternatives and the
   other implementations' behavior recorded in `evidence/client-and-tracker-behavior.md`.
2. The red tests were written and run before the fix, and the red run was later recaptured from the committed
   red state after the first capture was found to claim more than it held (F3, F10); it is on record in
   `evidence/red-tests-before-the-fix.txt`, and a mutation run puts the old mapping back to show the
   new tests fail for the right reason (`evidence/mutation-run-peers-wanted.txt`).
3. The manual recheck ran the fixed build against a real tracker over both protocols and logged the
   result, which also showed that a real client (aria2) sends `numwant=0` on `stopped`.

## What Changed During Implementation

1. **M3 changed shape.** The scenario asked for a real client on `stopped` over UDP. aria2 has no UDP
   tracker support, so the first attempt over UDP was invalid and the check was rerun over HTTP; no
   UDP-capable real client ran. The maintainer then ruled that M3 mixes a smoke test of the change with
   a survey of what clients send, which are different goals, and that the fix is verified by the
   value-table tests and V2 (`tracker_client` over UDP). M3 was reworded and marked done; the decision is
   in the progress log of the spec.
2. **My own records over-claimed, five times.** Reviewers found capture headers that claimed more than the
   capture held (F3, F10, F12) and statements that were true for one case and written for all (F15, F18). Each
   was fixed, but each cost a review round. A sixth defect was mechanical: a description edit computed its
   offsets before the replacement and cut four characters (F17).
3. **The red-test record and the test plan were incomplete at first.** The conversion table's red run was
   added afterwards as the mutation run (F4).
4. **The review went past the five-round limit.** Six rounds ran; the sixth was started at the
   maintainer's word after the stop.
5. **A process conflict surfaced after the merge.** Recording a review finding that arrived before the merge but was
   not yet processed (the Nit about commit `8dbb326b1`) meets the post-merge rule of `process-pr-review`, which asks
   for the maintainer's approval as a GitHub comment URL, while repository policy 9 makes Git the source of truth
   and GitHub a mirror. The maintainer asked for the rule to be aligned; that change is a separate commit of the
   close-up pull request and is recorded in the progress log.

## Root Cause

1. The "no retrospective needed" rationale was written at 13:20 UTC on 2026-12-11, before the review
   rounds, and was not revisited when the rounds changed the picture. The completion review was
   treated as a step to tick, not as a record to update at the end.
2. A statement written about one case was not swept for the same claim elsewhere in my own records, so
   the same mistake came back in a new place.
3. The prose-first Arrange-Act-Assert comparison that `write-unit-test` asks for was not recorded in
   the spec or the evidence, although the spec asked for it; the tests were written test-first, but the
   comparison itself left no trace.

## Improvements for Future Work

1. State in an evidence header only what the capture holds, and after any fix to a record, search the
   other records for the same sentence before pushing. (Practice; the skills already say "state only
   what ran".)
2. Revisit the completion-review rationale after the last review round, not only before the first push.
3. Record the prose-first AAA comparison in the evidence file of the task when it adds tests, so a
   reviewer can check it.
4. Check a scenario's wording against the environment before the implementation starts: a scenario that
   needs a client or a service nobody has installed should name the substitute in the spec up front, or
   be reworded then, not after the review. The repository already has Docker-based qBittorrent end-to-end
   tests; they run an HTTP and a UDP case, but they do not assert what a `stopped` announce does.
5. Keep one logical change per commit even for review fixes: one review-fix commit carried the
   `numwant` doc row, its test and the V3 wording, under a `fix(...)` subject (the review says the history stays; the finding is recorded in the audit by the close-up).

## Avoiding Overcorrection

No new rule is justified for the retry limit: the five-round stop worked as designed and the maintainer
decided to go on. No real-client UDP test is justified for this change: the tracker does not know which
client sent a packet, and the value tables already cover the whole `i32` range at the unit, service and
parity level. What clients send belongs to the client inventory in the ADR, not to this fix.

## Evidence

- [Issue specification](ISSUE.md) and its [manual verification evidence](manual-verification-evidence.md)
- [Independent task review](agent-replies/task-reviewer-pr3223-r1.json)
- [PR 3223 review audit](../../../pr-reviews/pr-3223-review/PR-REVIEW.md) (findings F1 to F19)
- Pull request 3223: <https://github.com/torrust/torrust-tracker/pull/3223>
