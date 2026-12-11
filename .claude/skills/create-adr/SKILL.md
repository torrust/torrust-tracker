---
name: create-adr
description: "Create, amend or supersede an Architectural Decision Record: its place, name, index entry, patch log and status. Use when recording, changing or replacing an architectural or design decision."
metadata:
  author: torrust
  version: "1.1"
  semantic-links:
    related-artifacts:
      - docs/templates/ADR.md
---

# Creating Architectural Decision Records

## Quick Reference

```bash
# 1. Generate the filename prefix
date -u +"%Y%m%d%H%M%S"
# e.g. 20241115093012

# 2. Choose the ADR collection by decision scope
# Repository-wide, multi-package, and inter-package: docs/adrs/
# Package-owned and extractable: packages/<package>/docs/adrs/

# 3. Create the ADR file
# Format: YYYYMMDDHHMMSS_snake_case_title.md
# Root ADR:
touch docs/adrs/20241115093012_your_decision_title.md
# Package-local ADR:
touch packages/<package>/docs/adrs/20241115093012_your_decision_title.md

# 4. Update the owning collection's index
# Add a root ADR to docs/adrs/index.md; add a local ADR only to its local index

# 5. Validate and commit
linter markdown
linter cspell
git commit -S -m "docs(adrs): add ADR for {short description}"
```

## When to Create an ADR

Create an ADR when making a decision that:

- Affects the project's architecture or design patterns
- Chooses one approach over alternatives that were considered
- Has consequences worth documenting for future contributors
- Answers "why was this done this way?"

Do **not** create an ADR for trivial implementation choices or style preferences covered by linting.

## File Naming Convention

**Format**: `YYYYMMDDHHMMSS_snake_case_title.md`

Generate the timestamp prefix:

```bash
date -u +"%Y%m%d%H%M%S"
```

**Examples**:

- `20240227164834_use_plural_for_modules_containing_collections.md`
- `20241115093012_adopt_axum_for_http_server.md`

## ADR Placement

Choose the collection according to the scope of the decision, not the paths changed by the
implementation:

| Decision scope                                            | Location                        |
| --------------------------------------------------------- | ------------------------------- |
| Repository-wide, multi-package, or inter-package contract | `docs/adrs/`                    |
| Solely owned by an extractable package                    | `packages/<package>/docs/adrs/` |

Shared configuration, protocol behavior, dependency policy, workspace conventions, and other
cross-package contracts require a root ADR even if one package contains all immediate code changes.

Every package-local collection needs a `README.md` and an `index.md`. Register an ADR only in the
index for its owning collection; root indexes do not duplicate local entries. When a package-local
decision becomes repository-wide, create a root ADR that links to and supersedes the local ADR,
then retain the local ADR and its local index entry as historical context.

The tracker-client CLI I/O ADR and the later root global CLI output ADR demonstrate this
local-placement and root-supersession pattern.

## ADR Structure

There is no rigid template — derive structure from context. Use
[docs/templates/ADR.md](../../../docs/templates/ADR.md) as a starting point.

Optional sections to add when relevant:

- **Alternatives Considered**: other options explored and why they were rejected
- **Consequences**: positive and negative effects of the decision

### ADR Status

Do **not** add a `- Status:` header by default. An ADR merged into `develop` or `main` is
implicitly accepted — the PR review process is the acceptance gate.

Only add a `- Status:` header for special states, placed directly under the title, before any other
text (an amendment banner, if any, follows it), so no reader takes a replaced ADR for valid:

- `- Status: Superseded by [ADR link]` — this decision has been replaced by a newer ADR. This is
  the terminal state.
- `- Status: Partly superseded by [ADR link]` — name the replaced part. The ADR still stands in
  part, so it is not terminal and can still be amended.
- Additional states (e.g. `Deprecated`) may be introduced as needed.

An amended ADR carries a banner and an `Amendments` section instead (see
[Maintaining an ADR](#maintaining-an-adr)).

## Step-by-Step Process

### Step 1: Generate Filename

```bash
PREFIX=$(date -u +"%Y%m%d%H%M%S")
TITLE="your_decision_title"   # snake_case
echo "docs/adrs/${PREFIX}_${TITLE}.md"  # Or packages/<package>/docs/adrs/ for a local decision.
```

### Step 2: Write the ADR

- **Scope**: State whether the decision is root or package-local and why
- **Description**: Explain the problem thoroughly — enough context for future contributors
- **Agreement**: State clearly what was decided and why
- **Date**: Today's date (`date -u +"%Y-%m-%d"`)
- **References**: Issues, PRs, external docs

### Step 3: Update the Index

Add a row to the selected collection's `index.md` table:

```markdown
| [YYYYMMDDHHMMSS](YYYYMMDDHHMMSS_your_title.md) | YYYY-MM-DD | Short Title | One-sentence description. |
```

- The first column links to the ADR file using the timestamp as display text.
- The short description should allow a reader to understand the decision without opening the file.

### Step 3.5: Cross-link ADR and Affected Code

When an ADR affects a specific area of code, keep discovery bidirectional:

- Add a short "Affected Code" section in the ADR with links to key files
  (module entry points, traits, setup/wiring files).
- Add concise module-level doc comments in those code files pointing back to
  the ADR.

This keeps rationale discoverable whether a contributor starts from docs or
from code.

### Step 4: Validate and Commit

```bash
linter markdown
linter cspell
linter all   # full check

git add docs/adrs/  # Include a package-local ADR path instead when applicable.
git commit -S -m "docs(adrs): add ADR for {short description}"
git push {your-fork-remote} {branch}
```

If code comments were added to establish ADR links, include those files in the
same commit when practical.

## Maintaining an ADR

The rule is recorded in
[Maintain ADRs by Amending in Place or Superseding](../../../docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md).
It applies to root and package-local collections from the date that ADR merges. Existing ADRs are
left as history: each gets an `Amendments` section the next time it is patched.

### Patch or supersede

- **Patch in place** when the core decision still stands and only a clause, a fact or a scope
  detail changes. The patch PR states in its description why the decision still stands.
- **Write a new ADR** when the decision is reversed or replaced, or when the change needs its own
  Alternatives Considered section. Add the `Status` line to the old ADR (see
  [ADR Status](#adr-status)) and register the new one in the index.

### Logging a patch

1. Add a one-line banner under the title: `> Amended: see [Amendments](#amendments).` When the ADR
   has a `Status` line, the banner goes after it.
2. Add an entry to `## Amendments`, oldest first, immediately before `## References`, or as the last
   section when the ADR has no `## References`. Create the section on the first patch, and in an
   ADR that already has older amendment notes in another form (banners, inline notes, an
   `### Amendment` section), collect them into it with their original dates, oldest first. Never
   rewrite or remove an entry once it is logged.
3. Each entry has the UTC date (`YYYY-MM-DD`), the issue or PR, what changed, and why. Name the
   statement and the change in a sentence or two. Do not include a secret, credential or personal
   data, the full replaced text (git holds the diff) or review discussion.

```markdown
## Amendments

- 2026-12-11, [issue #0000](https://github.com/torrust/torrust-tracker/issues/0000): the
  Agreement no longer names the removed `foo` option. The option was deleted in the same issue;
  the decision to validate input at the boundary is unchanged.
```

### What may change

The original date, the Alternatives Considered, the Evidence and the core decision never change.
A clause, a stale fact, a scope detail, a link and the tense of a statement that described a plan
may change, and each change is logged.

### Optional decision history

An ADR whose decision was answered several times may have a `## Decision history` section,
immediately before `## Amendments`. It is an append-only table, one row per answer, with the
columns date, where it was decided, the answer, why it was given and why it replaced the earlier
one. Keep each `Amendments` entry short and link it to the table. A change to the decision is
still logged in `Amendments`.

### Patch PR checklist

- [ ] The description says why the decision still stands.
- [ ] The banner and the `Amendments` entry are present and follow the format above.
- [ ] Only mutable parts changed.
- [ ] `linter markdown` and `linter cspell` pass.

## Drafting an ADR Before the Design Is Validated

When an ADR records a design that implementation may still change, draft it inside the folder of
the issue or EPIC that owns the design instead of merging it in `docs/adrs/` early. This was used
for the shutdown-order ADR of sub-EPIC #2410 and needs the maintainer's agreement for each use.

1. Write the draft as `adr-draft.md` next to the spec, with the usual ADR structure and a note at
   the top that it is a draft and where it will move.
2. Update the draft in the same change as every agreed design change, so it always describes the
   agreed design. Do not merge a superseding ADR and then supersede it again.
3. In the last pull request that changes the design, move it with `git mv` into the right ADR
   collection under a filename generated at that moment (see
   [Step 1](#step-1-generate-filename)); remove the draft note and fix the relative links; rewrite
   statements about the code before the decision in the past tense; add `- Status: Superseded by`
   to every ADR it replaces; and register it in the collection's `index.md`. Do this in its own
   commit.
4. Bare mentions of `adr-draft.md` in closed specs and earlier record entries are history; do not
   rewrite them. Update links, and live references in open documents.

## Example ADR

For a real example, see
[20240227164834_use_plural_for_modules_containing_collections.md](../../../docs/adrs/20240227164834_use_plural_for_modules_containing_collections.md).
