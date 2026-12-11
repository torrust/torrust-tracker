---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - docs/adrs/README.md
    - docs/adrs/index.md
    - docs/templates/ADR.md
    - docs/adrs/20260830124000_place_adrs_by_decision_scope.md
    - "issue #3186"
---

<!-- skill-link: create-adr -->

# Maintain ADRs by Amending in Place or Superseding

## Scope

Repository-level. It governs every ADR collection: the root collection in `docs/adrs/` and the
package-local collections in `packages/<package>/docs/adrs/`. The same rule applies to both.

## Description

The repository had no rule for maintaining an ADR after it merged. The `create-adr` skill covered
only the `- Status: Superseded by` header, and
[Place ADRs by Decision Scope](20260830124000_place_adrs_by_decision_scope.md) covered only
location. Practice was not uniform:

- banner quotes under the title (`20260603000000`, `20261021190318`, `20261111170611`);
- one banner that links an `## Amendments` section placed before `## References`, the form this ADR
  adopts (`20260821172000`, since 2026-12-09; `20261111170611`, which keeps its older banners and
  has such a section since 2026-12-03);
- inline dated notes, a trailing `### Amendment` section and an `### Amendment` subsection inside
  the decision (`20260822094338`, `20261005145329`, `20260612000000`, `20261118045443`);
- a new amending ADR plus an "Amended by" banner (`20260519000000`, amended by `20261106102632`
  and `20261124120307`);
- `- Status:` headers for replaced or partly replaced ADRs (`20260902074438`, `20260420200013`,
  `20261016154414`).

Without a rule, a reader could not tell what changed in an ADR after it merged, when a change
needed a new ADR, or whether a replaced ADR was still valid. An agent that reads a replaced ADR
without noticing the replacement acts on a decision the repository no longer holds.

## Agreement

### 1. Patch in place or supersede

Patch an ADR in place when the core decision still stands and only a clause, a fact or a scope
detail changes. Write a new ADR when the decision is reversed or replaced, or when the change
needs its own Alternatives Considered section.

A patch PR states in its description why the decision still stands. A reviewer who finds that the
decision itself changed asks for a new ADR.

### 2. The patch log

Every in-place patch adds an entry to a `## Amendments` section.

- **Placement:** at the end of the ADR, immediately before `## References`; as the last section
  when the ADR has no `## References`.
- **Entry:** the date (UTC, `YYYY-MM-DD`), the issue or PR, what changed, and why.
- **Order:** oldest first; an entry is never rewritten or removed.
- **Banner:** a one-line banner under the title says the ADR is amended and links to the section.
  When the ADR also has a `Status` line (decision 4), the `Status` line comes first and the banner
  follows it.
- **Content:** no secret, credential or personal data; not the full replaced text (the git history
  holds the diff, and the entry names the statement and the change in a sentence or two); no
  review discussion. It records the fact and the reason, not the process.

Example:

```markdown
> Amended: see [Amendments](#amendments).

## Amendments

- 2026-12-11, [issue #0000](https://github.com/torrust/torrust-tracker/issues/0000): the
  Agreement no longer names the removed `foo` option. The option was deleted in the same issue;
  the decision to validate input at the boundary is unchanged.
```

### 3. What is immutable

The original date, the Alternatives Considered, the Evidence and the core decision never change.
A clause, a stale fact, a scope detail, a link and the tense of a statement that described a plan
may change, and each change is logged.

### 4. Superseded ADRs

An ADR that a new ADR replaces gets a `- Status: Superseded by [link]` line directly under its
title, before any other text (an amendment banner, if any, follows it), so no reader takes it for
valid. A partly replaced ADR gets `- Status: Partly superseded by [link]` and names the replaced
part; it still stands in part, so it can be amended.

### 5. Optional decision history

An ADR whose decision was answered several times may have an optional `## Decision history`
section, immediately before `## Amendments`. It is an append-only table with one row per answer:
date, where it was decided, the answer, why it was given and why it replaced the earlier one. Each
`Amendments` entry stays short and links to the history. The table is not an amendment: a change
to the decision is still logged in `Amendments`.

### 6. Where the rule is stated

The `create-adr` skill holds the procedure. [`docs/adrs/README.md`](README.md) summarizes it and
links here and to the skill. [`docs/adrs/index.md`](index.md) lists this ADR and points to it; no
index row gets an "amended" marker, because each ADR carries its own banner.

### 7. Existing ADRs

Existing ADRs are left as history. The rule applies from the date this ADR merges. An existing ADR
gets an `Amendments` section the next time it is patched, and its older notes are collected into
it then. The four index rows that already say `amended <date>` stay as they are.

## Alternatives Considered

- **Always supersede.** Every change becomes a new ADR. Rejected: a one-clause fix would need a
  full ADR with its own alternatives, and readers would have to follow a chain to learn the
  current text of one decision.
- **A size limit ("minimal" versus "large").** Rejected: size is a judgment call. The criterion is
  whether the decision still stands.
- **A banner per patch, as `20261021190318` does.** Rejected: banners pile up above the title and
  push the content down. One banner links to one section.
- **A sidecar log file next to each ADR.** Rejected: the log would be separated from the text it
  describes and easy to miss.
- **No decision-history section.** Rejected: an ADR answered several times would repeat the full
  history in every `Amendments` entry or lose it. The optional table keeps entries short.

## Consequences

- Positive: a reader sees what changed and when; a replaced ADR is visible at the top of its file;
  reviewers have a criterion to apply.
- Negative: one section per patch, and a judgment call about whether the decision still stands,
  settled by the maintainer when reviewers disagree.
- Old and new forms coexist until each old ADR is next patched.
- The rule is enforced by review, as the other ADR rules are; no code or CI check enforces it.

## Date

2026-12-11

## References

- [Issue #3186](https://github.com/torrust/torrust-tracker/issues/3186)
