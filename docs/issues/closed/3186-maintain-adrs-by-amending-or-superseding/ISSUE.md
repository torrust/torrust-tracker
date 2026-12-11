---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3186
spec-path: docs/issues/closed/3186-maintain-adrs-by-amending-or-superseding/ISSUE.md
branch: "3186-maintain-adrs-by-amending-or-superseding"
related-pr: 3228
last-updated-utc: "2026-12-11 19:27"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-adr/SKILL.md
    - docs/adrs/README.md
    - docs/adrs/index.md
    - docs/adrs/20260830124000_place_adrs_by_decision_scope.md
---

<!-- skill-link: create-issue -->

# Issue #3186 - Record how the repository maintains ADRs (amend in place or supersede)

## Goal

Add one root ADR that decides when an ADR is patched in place and when it is superseded, requires a
patch log inside every patched ADR, and makes the `create-adr` skill, `docs/adrs/README.md` and
`docs/adrs/index.md` state the rule.

## Background

The repository has no rule for maintaining an ADR after it is merged. What exists:

- The [`create-adr`](../../../../.claude/skills/create-adr/SKILL.md) skill covers only a
  `- Status: Superseded by` header (and, for a local ADR that became repository-wide, the placement
  rule).
- [`docs/adrs/README.md`](../../../adrs/README.md) covers only a local ADR becoming repository-wide.
- [Place ADRs by Decision Scope](../../../adrs/20260830124000_place_adrs_by_decision_scope.md)
  covers location and the supersession of a local ADR by a root ADR.

Practice exists only as precedent, and it is not uniform (verified in `docs/adrs/` on
`torrust/develop`, 2026-12-03):

| Form                                                   | Examples                                                                                                                                                                                                                                                                               |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Banner blockquote under the title, one per patch       | `20260603000000` (unit tests in the container build, 1 amendment); `20261021190318` (workspace test support, 4 amendments, each "The decision stands"); `20261111170611` (malformed inbound values)                                                                                     |
| Inline dated note in the body                          | `20260822094338` (secrecy, "amendment of 2026-11-24, issue #2999"); `20261005145329` and `20260612000000` (trailing `### Amendment (date)` section); `20261118045443` (errors, "Amended on 2026-11-25 by" a link to a new ADR, so also an example of the third form)                                                                      |
| A new amending ADR plus an "Amended by" banner         | `20260519000000` (global CLI output contract) was amended by `20261106102632` and `20261124120307`; the second ADR lists "Edit the original ADR in place" as rejected because an ADR records a decision at a date                                                                       |
| `- Status:` header for a replaced or partly replaced ADR | `20260902074438` (superseded by `20261021184946`); `20260420200013` and `20261016154414` (partly superseded)                                                                                                                                                                           |

The maintainer's working rule is: patch an ADR in place when the change is minimal, supersede it with
a new ADR when the change is large. A new requirement is that every patch leaves a log of what was
patched. A reader, human or agent, must also never mistake a replaced ADR for a valid one.

## Decisions settled with the maintainer (2026-12-03)

These answers come from the maintainer's own replies while this spec was drafted. The ADR records
them; it does not reopen them.

1. **Patch or supersede.** Patch in place when the core decision still stands and only a clause, a
   fact or a scope detail changes. Write a new ADR when the decision is reversed or replaced, or when
   the change needs its own Alternatives Considered section.
2. **Patch log.** Every in-place patch adds an entry to a `## Amendments` section at the end of the
   patched ADR, just before `## References`, or as the last section when the ADR has no `## References` (9 of the 54 root ADRs, among them `20260716000000`, have none). Each entry has the date (UTC, `YYYY-MM-DD`), the issue or
   PR, what changed, and why. Entries are ordered oldest first. A one-line banner under the title says
   the ADR is amended and links to the section.
3. **Immutable.** The original date, the Alternatives Considered, the Evidence and the core decision
   never change. A clause, a stale fact, a scope detail, links and the tense of statements that
   described a plan may change, and each change is logged.
4. **Superseded ADRs.** An ADR that a new ADR replaces gets a `- Status: Superseded by [link]` line
   directly under its title, before any other text, so no reader takes it for valid. The same applies
   to a partly superseded ADR (`Partly superseded by`, naming the replaced part).
5. **Where the rule appears.** The `create-adr` skill holds the procedure. `docs/adrs/README.md` has a
   short summary that links to the ADR and the skill. `docs/adrs/index.md` adds the new ADR's row and a
   one-line pointer; no row gets a new "amended" marker, because each ADR carries its own. The four rows that
   already say `amended <date>` are left as they are (decision 6); the implementation neither removes nor adds markers.
6. **Existing ADRs.** Left as history. The rule applies from the date the ADR merges. An existing
   ADR gets an `Amendments` section the next time it is patched, and the older notes are collected
   into it then.

### Confirmed and added on 2026-12-11

The maintainer confirmed decisions 7 and 8 as written and asked for decision 9 on 2026-12-11, in chat with the session that owns this spec. His answer is quoted in the [record comment of PR #3222](https://github.com/torrust/torrust-tracker/pull/3222#issuecomment-7622591907).

- **Decision 7, what the log must not contain.** No secret, credential or personal data. Not the full replaced
  text (the git history holds the diff; the entry names the statement and the change in a sentence or
   two). No review discussion. It records the fact and the reason, not the process.
- **Decision 8, the decision still stands.** A patch PR names, in its description, why the
   decision still stands. A reviewer who finds the decision itself changed asks for a new ADR.
- **Decision 9, decision history.** An ADR whose decision was answered several times may have an optional `## Decision history` section, placed immediately before `## Amendments`. It is a table with one row per answer: date, where it was decided, the answer, why it was given and why it replaced the earlier one. Each `Amendments` entry stays short and links to the history. The section is append-only, like the log, and the table is not an amendment of its own: a change to the decision is still logged in `Amendments`. The first use is issue #3175, which copies its decision-history table into the announce `ip` ADR.

## Scope

### In Scope

- A new root ADR, `docs/adrs/<timestamp>_maintain_adrs_by_amending_or_superseding.md`, recording
  decisions 1 to 9 with Alternatives Considered, and registered in `docs/adrs/index.md`.
- A new "Maintaining an ADR" section in the `create-adr` skill: the criterion, the `Amendments` entry
  format with an example, the immutable parts, the `Status` rule, the optional `Decision history` section, and a short checklist for a patch
  PR. The skill's current "ADR Status" section is reconciled with it.
- A short summary in `docs/adrs/README.md` and a pointer in `docs/adrs/index.md`.
- A `docs/templates/ADR.md` check: add the optional `Amendments` section placement and the optional
  `Decision history` placement (immediately before `Amendments`) if the template has a References section.

### Out of Scope

- Retro-fitting a log into the ADRs that were already amended (decision 6).
- New per-row "amended" markers in `docs/adrs/index.md`, and removing the four existing ones (decisions 5 and 6).
- Package-local ADR collections beyond stating that the same rule applies to them.
- A code or CI check that enforces the log. Membership is enforced by review, as for the other ADR
  rules.
- Patching the announce `ip` ADR (`20260716000000`). A sibling spec (PR
  [torrust/torrust-tracker#3142](https://github.com/torrust/torrust-tracker/pull/3142)) will patch it
  and will use the log once this issue is implemented.

## Architectural Decisions

- Related ADRs:
  - `docs/adrs/20260830124000_place_adrs_by_decision_scope.md` (placement; supersession of a local
    ADR by a root ADR)
  - `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md`,
    `docs/adrs/20261118045443_errors_do_not_record_source_locations.md`,
    `docs/adrs/20260519000000_define_global_cli_output_contract.md` (precedent, left as history)
- ADRs to create: "Maintain ADRs by amending in place or superseding" (this issue's deliverable;
  root scope, because it governs every ADR collection).

The ADR is written in the implementation PR, after this spec is merged.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Depends on | Expected output | Verified by |
| --- | ------ | ---- | ---------- | --------------- | ----------- |
| T1  | DONE | Write the ADR and its row in `docs/adrs/index.md` | This spec merged | Root ADR with scope, decisions 1 to 9, Alternatives (always supersede; size limit; banner log; sidecar log; no decision-history section), Consequences. | `linter markdown` and `linter cspell` on the files; every decision of this spec appears in it (AC1 to AC4, AC6, AC7). |
| T2  | DONE | Update the `create-adr` skill | T1 (links to the ADR) | "Maintaining an ADR" section with the criterion, the `Amendments` entry format and an example, the immutable parts, the `Status` rule and the optional `Decision history` section; "ADR Status" reconciled; skill version bumped. | `linter markdown`; the example entry follows the ADR's format (M1); the skill defines the `Decision history` section (AC7). |
| T3  | DONE | Update `docs/adrs/index.md` (the one-line pointer only), `docs/adrs/README.md` and `docs/templates/ADR.md` | T1, T2 | Index pointer; README summary linking the ADR and the skill; template shows where `Amendments` goes (before `## References`, or last when there is none; decision 2) and where the optional `Decision history` goes (decision 9). | `linter markdown`; every added link resolves (AC5, AC7). |
| T4  | DONE | Verify | T1 to T3 | All acceptance criteria checked with evidence. | `linter all`; M1 and M2. |

## Commit Points

| Task | Coherent change set                                          | Commit policy                                        |
| ---- | ------------------------------------------------------------ | ---------------------------------------------------- |
| T1   | The ADR and its index row                                    | Commit after focused validation and required review. |
| T2   | The `create-adr` skill section                               | Commit after focused validation and required review. |
| T3   | Index pointer, README summary and template                   | Commit after focused validation and required review. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/maintain-adrs-by-amending-or-superseding/ISSUE.md` (now `docs/issues/open/3186-maintain-adrs-by-amending-or-superseding/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (PR #3165; this move is a second spec-only PR)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-03 14:15 UTC - Claude Code (Claude Sonnet 5.5) - Spec drafted; decisions 1 to 6 settled with the maintainer in the session; 7 and 8 proposed for review.
- 2026-12-03 14:27 UTC - Claude Code (Claude Sonnet 5.5) - Round 1 (CodeRabbit): index markers, task table and completion review clarified; see the [audit](../../../pr-reviews/pr-3165-review/PR-REVIEW.md).
- 2026-12-03 15:50 UTC - Claude Code (Claude Sonnet 5.5) - Round 2 (da2ce7): four existing index markers, `Amendments` placement without `References`, the ADR's index row back in T1, background statements corrected; see the [audit](../../../pr-reviews/pr-3165-review/PR-REVIEW.md).
- 2026-12-03 16:18 UTC - Claude Code (Claude Sonnet 5.5) - Round 3 (da2ce7, CodeRabbit): T3 now states the `Amendments` placement rule; audit citations use commit subjects; see the [audit](../../../pr-reviews/pr-3165-review/PR-REVIEW.md).
- 2026-12-11 13:11 UTC - Claude Code (Claude Sonnet 5.5) - PR #3165 merged on 2026-12-09; issue #3186 created; the spec moved from `docs/issues/drafts/` to `docs/issues/open/3186-maintain-adrs-by-amending-or-superseding/`; frontmatter, title and checkpoints carry the issue number.
- 2026-12-11 13:14 UTC - Claude Code (Claude Sonnet 5.5) - The maintainer confirmed decisions 7 and 8 as written and asked for decision 9 (optional `Decision history` section, needed by issue #3175); scope, T1, T2, T3 and AC7 updated.
- 2026-12-11 13:51 UTC - Claude Code (Claude Sonnet 5.5) - Review of PR #3222 (da2ce7): T1 and T2 carry decision 9 and AC7, the template scope names the `Decision history` placement, `branch:` is the `-spec` branch of PR #3222, and the maintainer's confirmation cites its record comment; see the [audit](../../../pr-reviews/pr-3222-review/PR-REVIEW.md).
- 2026-12-11 16:21 UTC - Claude Code (Claude Sonnet 5.5) - Implemented T1 to T3 (ADR `20261211161701`, `create-adr` skill 1.1, README, index pointer, template); M1 and M2 recorded in `manual-verification-evidence.md`; `linter all` passes.
- 2026-12-11 17:26 UTC - Claude Code (Claude Sonnet 5.5) - Round 1 (da2ce7, CodeRabbit): the banner goes after the `Status` line, the skill carries the collection of older notes and the start date of the ADR, V1 is redone against the text of ADR `20260716000000`, the acceptance rows return to `TODO` for the task reviewer, the completion review is recorded in `implementation-retrospective.md`; see the [audit](../../../pr-reviews/pr-3228-review/PR-REVIEW.md).
- 2026-12-11 18:09 UTC - Claude Code (Claude Sonnet 5.5) - PR #3228 merged on 2026-12-11 and issue #3186 closed; the spec moved from `docs/issues/open/` to `docs/issues/closed/`. The acceptance verification rows and the two reviewer checkpoints stay open for the task reviewer.
- 2026-12-11 18:38 UTC - Claude Code (Claude Sonnet 5.5) - Re-checked AC1 to AC7 against the merged tree (ADR `20261211161701` Agreements 1 to 7, the "Maintaining an ADR" section of `create-adr`, the README, the index and the template) and ticked the acceptance criteria and the two reviewer checkpoints; `linter all` passed in the pre-commit hook of PR 3228 (head `2b93aa4ff`). This was the implementing agent's check, made after the maintainer asked for it in chat; the records that others can open are the maintainer's [ACK of the merged head of PR 3228](https://github.com/torrust/torrust-tracker/pull/3228#issuecomment-7629640833) and the independent recomputation of AC1 to AC7 by da2ce7 in [review 6305006673 of PR 3243](https://github.com/torrust/torrust-tracker/pull/3243#pullrequestreview-6305006673).
- 2026-12-11 19:27 UTC - Claude Code (Claude Sonnet 5.5) - Review of PR 3243 (da2ce7): the 18:38 entry now cites the records others can open and says who verified, the blank lines between log entries are removed; see the [audit](../../../pr-reviews/pr-3243-review/PR-REVIEW.md).

## Acceptance Criteria

- [x] AC1: The ADR states the patch-or-supersede criterion so that a reviewer can apply it to a change without further judgment about size.
- [x] AC2: The ADR and the `create-adr` skill define the `Amendments` entry (date UTC, issue or PR, what changed, why), its placement (before `## References`, or last when there is none), its order, the banner, and what it must not contain.
- [x] AC3: The ADR and the skill list what is immutable and what may change.
- [x] AC4: A superseded or partly superseded ADR carries a `Status` line with a link directly under its title; the skill says so.
- [x] AC5: `docs/adrs/README.md` summarizes the rule and links to the ADR and the skill; `docs/adrs/index.md` has the ADR row and a pointer.
- [x] AC6: The ADR records that existing ADRs are left as history.
- [x] AC7: The ADR and the `create-adr` skill define the optional `## Decision history` section (position, columns, append-only, link from `Amendments`), and `docs/templates/ADR.md` shows where it goes.
- [x] `linter all` exits with code `0`
- [x] Documentation is updated (this issue is documentation only)

## Verification Plan

### Automatic Checks

- `linter all`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                                                 | Human-oriented command/steps                                                                                                  | Expected Result                                                                   | Status | Evidence                                     |
| --- | ------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Apply the rule to a real minimal patch                                   | Take the announce `ip` ADR patch of the sibling spec (or a past amendment such as the 2026-12-02 one) and write its entry by the skill's instructions | The skill is enough to produce a valid entry and banner without other guidance    | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Apply the rule to a replacement                                          | Walk through a past replacement (`20260902074438` to `20261021184946`) against the criterion and the `Status` rule             | The criterion gives "supersede" and the `Status` line goes directly under the title | DONE   | `manual-verification-evidence.md` section V2 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | ADR Agreement 1 (criterion and PR statement); M2. |
| AC2   | DONE                   | ADR Agreement 2 with example; skill "Logging a patch"; M1. |
| AC3   | DONE                   | ADR Agreement 3; skill "What may change". |
| AC4   | DONE                   | ADR Agreement 4; skill "ADR Status"; M2. |
| AC5   | DONE                   | `docs/adrs/README.md` "Maintaining an ADR"; index row and pointer. |
| AC6   | DONE                   | ADR Agreement 7. |
| AC7   | DONE                   | ADR Agreement 5; skill "Optional decision history"; `docs/templates/ADR.md`. |

## Risks and Trade-offs

- **"Decision stands" is a judgment call.** The criterion is testable only as far as reviewers
  agree on what the core decision is. Mitigation: decision 8 makes the patch PR state why it stands,
  and a disagreement is settled by the maintainer.
- **Two ways to change an ADR add process.** The cost is one section per patch. The alternative
  (no log) loses the history that the maintainer now requires.
- **Old and new forms coexist** until each old ADR is next patched (decision 6). Mitigation: the
  ADR names the old forms as accepted history.

## Implementation Completion Review

- Retrospective: [implementation-retrospective.md](implementation-retrospective.md)
- After implementation, compare the result with this specification and record the outcome of that
  review in the progress log with evidence (the checks that ran and their results).
- Create an issue-local `implementation-retrospective.md` (from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`) when the review finds an invalidated assumption, a
  material design change (for example a decision of this spec that changed), or a reusable lesson.
- When none applies, add a progress-log entry that says why the work had no material discovery.

## References

- Related issues: #3186
- Related PRs: [torrust/torrust-tracker#3142](https://github.com/torrust/torrust-tracker/pull/3142) (sibling spec that will patch an ADR in place)
- Related ADRs: `docs/adrs/20260830124000_place_adrs_by_decision_scope.md`
