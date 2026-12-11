---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/issues/closed/3186-maintain-adrs-by-amending-or-superseding/ISSUE.md
---

# Implementation Retrospective — Issue #3186

## Purpose

Record the evidence-based process improvements found while implementing issue #3186. This is a
blameless review of the implementation approach; it does not replace the verification of the
acceptance criteria, which the task reviewer does.

## Outcome

PR #3228 adds the ADR `20261211161701`, the "Maintaining an ADR" section of the `create-adr` skill,
the README summary, the index row and pointer, and the template placement of `Decision history` and
`Amendments`. `linter markdown` and `linter cspell` pass; M1 and M2 are recorded in
`manual-verification-evidence.md`.

## What Went Well

1. The decisions were settled and written in the spec before implementation, so the ADR followed
   the spec and the review found no disagreement with a decision.
2. Writing the walkthroughs against real ADRs (M1, M2) found where the skill needed wording.

## What Changed During Implementation

1. The spec's table of existing practice, checked on 2026-12-03, no longer matched the tree: two
   ADRs gained an `## Amendments` section before implementation (`20260821172000` on 2026-12-09,
   `20261111170611` on 2026-12-03), and `20260612000000` has its `### Amendment` inside the
   decision. The ADR's account now names them.
2. The banner and the `Status` line both claimed the first line under the title. The ADR, the
   skill, the README and the template now put the banner after the `Status` line.
3. The first M1 walkthrough used a change the ADR and the code do not have, and recorded "met" on it.
   V1 was redone against the text of ADR `20260716000000`.

## Root Cause

1. The practice table was copied into the ADR without a second check against the tree.
2. Two rules that each said "directly under the title" were written in different sections and
   never read together.
3. The walkthrough took its example from the sibling spec's summary instead of from the ADR text.

## Improvements for Future Work

1. When an ADR restates a table from a spec, recheck the table against the tree on the day the ADR
   is written.
2. When a rule fixes a position in a file, list every other rule that fixes a position in the
   same file and order them.
3. A paper walkthrough quotes the text of the artifact it applies the rule to.

## Avoiding Overcorrection

No new check or script is justified: the rule is enforced by review, as decided in the ADR.

## Evidence

- [Spec](ISSUE.md) and [manual verification](manual-verification-evidence.md)
- [Audit of PR 3228](../../../pr-reviews/pr-3228-review/PR-REVIEW.md)
