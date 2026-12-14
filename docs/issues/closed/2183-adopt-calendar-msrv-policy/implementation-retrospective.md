---
spec-path: docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md
last-updated-utc: "2026-12-14 09:43"
semantic-links:
  related-artifacts:
    - docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md
---

# Implementation Retrospective — Issue #2183 Calendar-Based MSRV Policy

## Purpose

Record evidence-based process improvements discovered while implementing issue #2183. This is a
blameless review of the implementation approach.

## Outcome

`rust-version` is `1.98`, computed by the rule of ADR `20261211135832`. The `msrv` job in
`testing.yaml` checks the workspace on the floor. The rule, the security exception and the list
of held dependencies are in the `update-dependencies` skill, and both release processes link to
it. The workspace compiles on 1.98 with the unchanged `Cargo.lock`
([manual verification evidence](manual-verification-evidence.md)).

## What Went Well

1. Checking the workspace on the floor toolchain before writing anything else showed early that
   the raise was feasible.
2. Comparing `cargo update --dry-run` before and after the raise gave a concrete answer to "what
   does the floor hold back": `uuid` and `parking_lot`.

## What Changed During Implementation

1. **The raise was not a one-line change.** Clippy reads `rust-version` and only suggests a
   replacement the floor supports. At `1.98` the pedantic lints `duration_suboptimal_units` and
   `map_unwrap_or` fired at 19 sites in 10 source files, so `linter all` failed on the manifest
   edit alone. The fixes went into the commit of the raise, because the new forms
   (`Duration::from_mins`, `Option::map_or_default`) need the new floor. The specification said
   the T2 commit would be "a one-line reviewable diff" and that the issue "changes a manifest
   value, a workflow job, an ADR and prose".
2. **The held list needs an up-to-date lockfile.** The specification names
   `cargo update --dry-run --ignore-rust-version` as the command that lists held dependencies. On
   a lockfile that is behind, it lists every available update. The skill therefore runs it after
   `cargo update`, when the only updates left are the ones the floor (or a `--precise` hold)
   blocks.
3. **Editing a legacy draft forced its frontmatter migration.** T4 changes one cell of the PGO
   draft; the frontmatter check then required the v1 frontmatter for that draft, in the same
   commit.
4. **Evidence text files fail the spell check.** Captured Cargo output holds crate names the
   dictionary does not know. The issue's `evidence/*.txt` path was added to the ignore list in
   `cspell.json`, as seven other issue folders do.

## Root Cause

The plan treated `rust-version` as a value only Cargo reads. It is also an input of Clippy, so
every raise can change which lints fire. Nothing in the earlier floor raises recorded this,
because they were single events with their own evaluation.

## Improvements for Future Work

1. The recomputation step of the `update-dependencies` skill now says that a raise can enable
   lints and that `linter clippy` runs in the commit of the raise. This is done in this issue.
2. A raise happens about every six weeks from now on. If the lint fixes of a raise become large,
   consider a separate commit that prepares the code before the pin moves, where the new forms
   allow it.

## Avoiding Overcorrection

The evidence does not justify pinning Clippy's behaviour with a `clippy.toml` `msrv` value lower
than the manifest's: that would hide the lints the policy is meant to let in. It also does not
justify a script for the recomputation yet; the step is a list and a comparison, done at most
once per maintenance pass.

## Evidence

- [Issue specification](ISSUE.md), tasks T2, T4 and T5, and its progress log.
- [Manual verification evidence](manual-verification-evidence.md).
- Commits `chore: [#2183] raise the MSRV from 1.88 to 1.98`,
  `docs: [#2183] align the MSRV statements with the calendar-based policy` and
  `docs: [#2183] document when and how the MSRV floor is recomputed`.
