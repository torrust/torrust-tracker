---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: null
github-issue: 2941
spec-path: docs/issues/open/2941-remove-uncommon-codepoints-allow-udp-protocol/ISSUE.md
branch: "2941-remove-uncommon-codepoints-allow-udp-protocol"
related-pr: null
last-updated-utc: "2026-12-22 18:52"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #2941 - Remove the uncommon_codepoints allow in udp-protocol once zerocopy is fixed

> **Copied, not reviewed.** This spec was copied from GitHub issue #2941 (body; the issue has no comments) when the
> repository record was created (EPIC #3194, batch 2, sub-issue #3333). It was **not reviewed against the code** and its
> scope was not changed. The issue was open on GitHub when it was copied (author josecelano-bot). Maintainer decision (2026-12-22): this issue is included in batch 2 and its spec is only a copy of the issue body; the sentence of the body that says the specification is written with the implementation pull request predates this spec.
> Source: <https://github.com/torrust/torrust-tracker/issues/2941>.

## Issue Body

## Goal

Remove the crate-level `#![allow(uncommon_codepoints)]` from `packages/udp-protocol/src/lib.rs` once `zerocopy` no longer generates identifiers that nightly Rust flags.

## Background

Issue #2931 (fixed by #2932) made `torrust-tracker-udp-protocol` build again on nightly Rust. `zerocopy-derive` generates identifiers with a `ẕ` prefix, and since rustc 1.102.0-nightly (59cbdee2e 2026-11-17, rust-lang/rust#165289, Unicode 18) the `uncommon_codepoints` lint flags them, which the repository's `-D warnings` turns into errors. The fix is a crate-level allow, because rustc only honours this lint's level at crate level (rust-lang/rust#86824). The comment above the allow says to remove it when zerocopy stops generating non-ASCII identifiers.

The upstream report is https://github.com/google/zerocopy/issues/3929 (open at the time of writing, no fix yet). This issue tracks the removal of our workaround, so the allow does not stay in the crate after the cause is gone.

## What to do when upstream is fixed

1. Wait for a `zerocopy` release that fixes the upstream issue, and bump `zerocopy` (and `zerocopy-derive`) in the workspace.
2. Remove the `#![allow(uncommon_codepoints)]` block and its comment from `packages/udp-protocol/src/lib.rs`.
3. Verify with `cargo +nightly check --workspace --all-targets` on a nightly that includes rust-lang/rust#165289, and on stable and the MSRV.

## Acceptance criteria

- [ ] A `zerocopy` release that does not trigger `uncommon_codepoints` on nightly is in `Cargo.lock`.
- [ ] The allow and its comment are gone from `packages/udp-protocol/src/lib.rs`.
- [ ] The nightly, stable and MSRV builds pass without the allow.

## Notes

- Do not remove the allow before the upstream fix is released: the nightly jobs would fail again.
- The specification for this issue is written with the implementation pull request, as for #2931.
