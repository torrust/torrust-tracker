---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/issues/closed/3163-scrape-info-hash-cap-policy/ISSUE.md
    - docs/pr-reviews/pr-3230-review/PR-REVIEW.md
    - docs/pr-reviews/pr-3264-review/PR-REVIEW.md
    - docs/templates/IMPLEMENTATION-RETROSPECTIVE.md
---

# Implementation Retrospective — scrape above the info-hash cap (#3163)

## Purpose

Record evidence-based process improvements discovered while implementing
[issue #3163](ISSUE.md). This is a blameless review of the implementation approach; it does not
replace the acceptance-criteria verification. No independent task review (`review-task`) ran on this
work, so the acceptance criteria in the spec stay unticked for the reviewer.

## Outcome

The tracker keeps serving the first info hashes of a scrape up to the limit on both protocols. The
100 of HTTP is registered as a policy limit and the 1496 bytes of a UDP datagram (74 info hashes) as
a transport limit, in a new "Register of policy limits" in the tolerance ADR. On HTTP the parser
reports the truncation (`Scrape { info_hashes, truncated }`) and the existing event carries it
(`Event::TcpScrape { connection, truncated }`). The response did not change, and the UDP path did
not change. Pull request 3230 merged tasks T1 and T3 to T6. The counter (T7) and manual scenario M3
were deferred by the maintainer on 2026-12-14, and pull request 3264 recorded that and closed the
issue.

## What Went Well

1. The spec-first order held. The six open questions were answered by the maintainer one at a time
   before any code, and the event contract (T3) was agreed before T4. The one design change, a field
   on `TcpScrape` and not a new event, cost no rework because it came before the code.
2. The client evidence (T1) was gathered before the implementation and reviewed by the maintainer. It
   showed that no client checked sends more than 74 info hashes, which later made the decision to
   defer the counter an easy one.
3. The event was kept apart from the counter. So the counter could be deferred without touching the
   merged code, and the `truncated` field is there if a later issue needs it.

## What Changed During Implementation

1. **The counter was planned, blocked, and then not built.** The decision of 2026-12-09 was "keep,
   with counter". T7 waited on Open Question 10 of the rejection-counter draft spec. When T1 to T6
   were merged, the maintainer asked whether the counter helps an operator tune the tracker. It does
   not: the limit is a constant, not a setting. He deferred T7 and M3. Before he asked, the
   implementing agent had told him the counter would help operators tune the limit, which was wrong.
2. **Three statements were broader than the evidence.** "Both protocols answer alike up to 74
   hashes" was not true for a counter above 2147483647, which UDP clamps (finding F16 of pull request
   3230). "No log records the truncation" was not true: the debug line of `ScrapeService::send_event`
   prints the event (finding F1 of pull request 3264). The counter was first worded as "not exposed"
   when it was not implemented (round 1 of pull request 3230). Each was fixed in its review round.
3. **Pull request 3230 was rebased six times, and pull request 3264 once.** Sibling issues of #2842
   (#3169, #3173, #3175, #3187, #3234) were merged in the same days and each appended an entry to the
   `## Amendments` section and a row to the inventory of the tolerance ADR. Every rebase was
   mechanical, but each made the maintainer's `ACK` stale.
4. **One push was reported before it was read.** After the third rebase the agent told the maintainer
   the push was on its way; the push had stopped because the bot's SSH key was not loaded.
5. **The description of the GitHub issue went stale.** It still listed the three options and the old
   acceptance criteria after the spec had moved on. The "Linked Issues check" of CodeRabbit compared
   pull request 3264 with that text (finding F3 of pull request 3264). The description was updated on
   2026-12-14 with the maintainer's approval.

## Root Cause

1. The first decision asked whether to count truncated scrapes and never asked what an operator
   could do with the number. The spec template does not ask, for a planned metric, who reads it and
   what they can change as a result. A task that depended on an open question of another draft spec
   was accepted into the plan as "blocked" and nobody asked whether to drop it instead.
2. Sentences with "no", "none" or "alike" were written from the design in the author's head and not
   checked against the code for a counterexample (a log call, a clamp).
3. Several issues amended the same two places of one ADR at the same time. This is a property of
   the #2842 follow-ups, one per row of one inventory, and not a defect of any one of them.
4. The GitHub description copied content from the spec (options, acceptance criteria) and nothing
   updates the copy when the spec changes.

## Improvements for Future Work

1. When a spec plans a metric, state in the spec who reads it and which setting or action it informs.
   If the answer is "nothing an operator can change", do not plan the metric: record the fact on the
   event and stop there.
2. When a task depends on an open question of another spec, ask the maintainer at planning time
   whether to wait, move the task, or drop it. Do not carry it as "blocked" to the end of the issue.
3. Before writing that nothing logs, counts or differs, search the code path for the counterexample
   and name the search in the commit or the evidence.
4. Keep the GitHub description of an issue to the goal and a link to the spec. Do not copy options or
   acceptance criteria into it; if they are copied, update the description in the same work that
   changes the spec.
5. Report a push only after `git ls-remote` shows the new head.

## Avoiding Overcorrection

- The repeated rebases do not justify a rule that orders the sibling pull requests or a lock on the
  ADR. The conflicts were append-only entries, each resolved in minutes.
- The deferred counter does not mean that planned metrics are wrong in general. The event field was
  cheap and is the part that would be hard to add later.
- Three over-broad sentences do not justify a new review step. The search in improvement 3 is
  enough.

## Evidence

- [Issue specification](ISSUE.md): "Maintainer decisions (2026-12-09)", "T3 agreement (2026-12-11)",
  "Decision of 2026-12-14: no counter for now", and the progress log.
- [Client evidence](client-evidence.md) and [manual verification evidence](manual-verification-evidence.md).
- Review audit records: `docs/pr-reviews/pr-3230-review/PR-REVIEW.md` (findings F1 to F17 and the
  rebase entries of its Processing Log) and `docs/pr-reviews/pr-3264-review/PR-REVIEW.md` (findings
  F1 to F3).
- Pull requests 3143, 3164, 3191, 3230 and 3264.
