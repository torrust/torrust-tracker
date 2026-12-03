---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md
    - docs/pr-reviews/pr-3130-review/PR-REVIEW.md
---

# Implementation Retrospective — Text-only Friction Register Rows

## Purpose

Record reusable lessons from the implementation of issue 3073. This record does not verify its
acceptance criteria; manual link verification and reviewer assessment remain open.

## Outcome

The implementation branch applies the planned register-row changes and carries issue-local
verification evidence. Its review audit records thirteen inline findings. Published node checks
and audit validation passed at the recorded tips; navigation to comments in the audit's links
remains unverified.

## What Went Well

1. The row bases made individual prose changes traceable to their deciding passages.
2. The audit kept the source comments, replies and open follow-ups distinct from accepted fixes.

## What Changed During Implementation

The frontmatter validator's current ownership rule treats only Agent Skills as externally governed.
The convention and issue row had still named agent profiles, so both were narrowed after comparing
them with the current code. Review also exposed a missing audit source form for pull-request
conversation comments; the current validator rejects those source URLs. The comment is recorded in
the audit's Processing Log, and [issue #3157](https://github.com/torrust/torrust-tracker/issues/3157)
proposes the template and validator change.
The browser opened the audit page and found its comment targets after loading hidden conversation
entries, but did not click the rendered links from the audit page.

## Root Cause

The row's original frontmatter basis described an earlier document-ownership rule. The later
ownership change had not been reflected in the convention. The audit template and validator were
designed around submitted reviews and inline threads, leaving conversation comments without a
valid Findings-row source. A target element existing in a rendered page did not establish that
the rendered source link had been followed.

## Improvements for Future Work

1. Keep `docs/skills/semantic-skill-link-convention.md` aligned with the ownership function in
   `contrib/dev-tools/checks/frontmatter-validator/src/repository.rs`; the
   `contrib/dev-tools/checks/frontmatter-validator/README.md` and
   `.claude/skills/write-markdown-docs/SKILL.md` should link to that convention when describing
   placement. Recheck accepted wording against current code when upstream changes its owner.
2. Extend the conversation-comment source contract in `.claude/skills/process-pr-review/SKILL.md`,
   `docs/templates/PR-REVIEW-TEMPLATE.md` and its validator together. Issue #3157 describes the
   change; the current audit records this comment in its Processing Log.

## Avoiding Overcorrection

The ownership correction changes only the Agent Skill sentence. The audit source form needs a
validated change in its owning documents and code; a template-only sentinel would leave records
that fail validation. The browser observation does not justify treating every comment permalink as
either broken or verified before its rendered source link is followed.

## Evidence

- `docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md`
- `docs/issues/open/3073-2003-close-text-only-friction-register-rows/manual-verification-evidence.md`
- `docs/pr-reviews/pr-3130-review/PR-REVIEW.md`
- `contrib/dev-tools/checks/frontmatter-validator/src/repository.rs`
