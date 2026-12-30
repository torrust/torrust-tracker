---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p3
epic: 2003
github-issue: null
spec-path: docs/issues/drafts/2003-check-package-catalog-against-workspace-members/ISSUE.md
branch: "chore/2003-package-catalog-check-spec"
related-pr: 3442
last-updated-utc: "2026-12-30 16:57"
semantic-links:
  skill-links:
    - create-issue
    - create-workspace-package
    - add-workspace-member
    - run-pre-commit-checks
  related-artifacts:
    - .claude/skills/create-workspace-package/references/artifacts-that-name-packages.md
    - .claude/skills/run-pre-commit-checks/SKILL.md
    - .dockerignore
    - .github/workflows/docs-lint.yaml
    - Cargo.toml
    - contrib/dev-tools/git/hooks/pre-commit.sh
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md
    - docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md
    - docs/packages.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Check the Package Catalog Against the Workspace Members

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails. On 2026-12-30 the
maintainer asked for this specification as a draft subissue of #2003, in a working session with an
AI assistant, not in a GitHub comment.

## Goal

The Package Catalog in [`docs/packages.md`](../../../packages.md#package-catalog) and the Cargo
workspace cannot drift apart unnoticed: a deterministic check fails when a workspace member has no
catalog row, or when a row names a crate that is not a member.

## Background

`docs/packages.md` calls its Package Catalog "the canonical list of workspace packages", and
`AGENTS.md` sends readers there for crate names, layers and publish status. The authoritative list
is `cargo metadata --no-deps --format-version 1`. Nothing compares the two. The
`create-workspace-package` skill lists the catalog row as a manual step, so only a reviewer can
notice that it is missing.

### The Catalog Is Complete Today

This is prevention, not a bug fix. Measured on `develop` at `7b94e011a` on 2026-12-30:

- The workspace has 37 members. 36 have exactly one catalog row with their crate name.
- The remaining member, the root crate `torrust-tracker`, has no row: the introduction of the
  catalog names it in a sentence (decision D2).
- No row outside "Extracted Packages" names a crate that is not a member.

| Part of the catalog       | Workspace members | Rows for non-members |
| ------------------------- | ----------------- | -------------------- |
| Main table (`packages/`)  | 24                | 0                    |
| Extracted Packages        | 0                 | 4                    |
| Console tools             | 1                 | 0                    |
| Workspace developer tools | 10                | 0                    |
| Skill-owned tools         | 1                 | 0                    |
| Community contributions   | 0                 | 0 (one `—` row)      |
| No row (the root crate)   | 1                 | not applicable       |

### It Has Drifted Before

The catalog has been wrong in both directions, once for more than four months, and the repairs were
made by hand:

- On 2026-06-01 (`3d4bf1f05`) nine of the packages under `packages/` had no row, `udp-server` and
  `events` among them, and one row named `torrent-repository`, which was no longer a package.
- `packages/e2e-tools` was added on 2026-06-04 (`c47173f53`) without a row. It got one, together
  with `udp-server`, in PR #2589, merged on 2026-10-21.

PR #2704, merged on 2026-11-04, made the catalog canonical and complete. Since then three members
were added (`hung-component-tracker`, `agent-reply-validator` and `source-location-check`), each
with its row. The rule works while people remember it; the EPIC's first design principle, to
maximize determinism, is to stop depending on that.

### Precedent in the Repository

`frontmatter-validator --skill-layout` already does the same comparison for another list: its
`skill-index-mismatch` finding fails when `.claude/skills/README.md` does not list every skill
folder exactly once, or lists a skill that does not exist.

The specification of #3386 raised this check as follow-up F3. On 2026-12-28 the maintainer decided
not to file it then and to offer it to this EPIC as a candidate.

## Scope

### In Scope

- A read-only check that compares the Package Catalog with the workspace members, as D1 to D3
  define.
- The edits that make the catalog readable by the check without exceptions (D2 and D3).
- The check wired into the places D5 selects.
- The documents that describe the manual step or list the checks.

### Out of Scope

- Checking the prose of a row (description, responsibilities) or the group it is listed under:
  both need judgement.
- The other artifacts that name packages, such as `default-members`, `.dockerignore`, `deny.toml`
  and the diagrams.
- Generating the catalog. Its descriptions, responsibilities and groups are not in the manifests.
- Moving the developer tools to their own workspace (the draft
  `2003-separate-ai-harness-cargo-workspace`).

## Decisions for the Maintainer

**Answered.** On 2026-12-30 the maintainer accepted the recommended option (a) of all six
decisions, D1 to D6, in a working session with the AI assistant that wrote this specification, not
in a GitHub comment. The options stay below as the record of what was weighed.

| Decision | Question                                                  | Answer                                                                |
| -------- | --------------------------------------------------------- | --------------------------------------------------------------------- |
| D1       | What is compared?                                         | (a) Both directions, exactly one row per member                       |
| D2       | How is the root crate treated?                            | (a) It gets a row, so the rule has no exception                       |
| D3       | What identifies a crate, and how strict is the format?    | (a) The `Crate Name` column, required in every table of the catalog   |
| D4       | Where does the check live?                                | (a) A new small crate under `contrib/dev-tools/checks/`               |
| D5       | Where does it run?                                        | (a) Pre-commit and the `Docs Lint` workflow                           |
| D6       | May it go ahead of the EPIC's architecture decision?      | (a) Yes, as an approved exception                                     |

### D1: What Is Compared

- **(a) Both directions (recommended).** Every workspace member has exactly one row, and every row
  names a workspace member. "Extracted Packages" is the only table of non-members: a row there
  does not count as a member's row, and it fails if its crate is a member. Both directions have
  been wrong before, and the second one costs nothing more, because both lists are already read.
- **(b) Members only.** Every member has a row; a row for a removed or renamed crate passes. A
  rename then still fails, through the new name, but a removal does not.
- **(c) Both directions, plus the copied details:** the path in the first column, the
  _(unpublished)_ marker against `publish`, and the directory trees at the top of the file. All
  three agree with the workspace today. They are copies too, but each table writes the path from
  a different base directory, and two sections state the marker once for the whole table. The check
  would have to know those conventions, or the tables would have to change. It can be added
  later without changing (a).

### D2: How the Root Crate Is Treated

- **(a) Add a row for `torrust-tracker` (recommended).** A short table of its own before the
  `packages/` table. The rule is then "every member has a row", with no special case in the code or
  in the reader's head.
- **(b) Exempt the root package in the check.** No change to the document. The check must then
  recognize the root package, and the sentence that names it stays unchecked.

### D3: What Identifies a Crate, and How Strict the Format Is

The tables do not share one layout. Five have a `Crate Name` column, in second or third
position; "Community contributions" has a `Crate` column and one placeholder row (`—`). The main
table also has group rows, such as **Servers**, whose crate cell is empty.

- **(a) The `Crate Name` column (recommended).** Cargo does not accept two members with the same
  name, so the name is a sufficient key. The check finds the column by its header, not by its
  position. The format becomes a rule of the catalog:
  - every table between the "Package Catalog" heading and the next heading of the same level has a
    `Crate Name` column;
  - a crate cell holds exactly one name in backticks, or is empty in a group row, whose first
    cell is bold;
  - the empty "Community contributions" table becomes a sentence, which the check ignores.

  Anything else is a finding and never a silent skip: a missing heading, a table without the
  column, or a cell it cannot read. Otherwise a layout change would turn the check off
  unnoticed.
- **(b) The directory path.** It also catches a moved crate, but the first column must first be
  rewritten to full paths in every table, which makes it harder to read.
- **(c) Any mention of the name in the catalog.** No format rule, but a name in a description
  (`udp-core` appears in the `udp-server` row) or in "Extracted Packages" would count as a row.

### D4: Where the Check Lives

- **(a) A new crate, `contrib/dev-tools/checks/package-catalog-check` (recommended).** One
  responsibility and a name that says it, like `shipped-features-check` and
  `source-location-check`. The cost is one more member: a `members` entry, a `.dockerignore`
  line, its own catalog row, and one more crate to move if the harness gets its own workspace.
- **(b) A new mode of `frontmatter-validator`.** It has a similar comparison and is already
  wired into both places. But that tool reads documents from the git index and knows nothing of
  Cargo; it would gain a `cargo metadata` call and a rule unrelated to its name. #3374 chose
  this home for its check because the tool already reads specifications, which does not hold here.
- **(c) A mode of `workspace-coupling`.** It already reads `cargo metadata`, but it is a report
  generator, not a check, and has no place in the hooks or in CI.
- **(d) Wait for the tool the EPIC may choose.** This is D6 (b).

### D5: Where It Runs

- **(a) Pre-commit and `Docs Lint` (recommended).** Pre-commit gives the author the answer before
  the push. The check is cheap: `cargo metadata --no-deps` took about 20 ms on the machine that
  wrote this draft, and the crate is small. `Docs Lint` covers contributors without the hooks. It
  is the right workflow because it runs on every push and pull request, while `testing.yaml` skips a
  change that touches only Markdown, such as one that deletes a row.
- **(b) CI only.** One integration point less; the author learns about it after the push.
- **(c) Pre-commit only.** No CI change, but a commit made without the hooks is not checked.

### D6: Whether the Work May Go Ahead of the EPIC's Architecture Decision

The EPIC keeps new checks out of scope until its design decision is approved. That decision also
settles where each gate runs and how a gate is added, which D4 and D5 answer here for one check.
The exception that the maintainer gave to #3374 covers nothing else.

- **(a) Go ahead as an approved exception (recommended).** The check is small and read-only,
  follows the shape of existing check crates, selects no shared runner or framework, and can be
  moved or absorbed later. The architecture decision has no date. The exception must name its
  three parts: the new crate, the pre-commit step and the CI step.
- **(b) Wait for the architecture decision.** The catalog is complete today and the last three
  additions kept it so, so waiting costs little in the short term. T2 to T5 stay `BLOCKED`.

The case for (a) is weaker than it was for #3374, whose gap repeated on every closed issue. Hence
priority `p3`: approving the exception does not mean scheduling the work now.

## Architectural Decisions

- Related ADRs:
  - [`20260519000000_define_global_cli_output_contract.md`](../../../adrs/20260519000000_define_global_cli_output_contract.md):
    the output and exit codes of the check (`no-stdout-result` class).
  - [`20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`](../../../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md):
    rules are enforced by tracked checks, not by an agent's memory.
- ADRs to create: none known. The exception of D6 is also recorded in the EPIC, under Decisions
  Recorded on This EPIC.

During implementation, stop and create an ADR when a decision affects project architecture or
design patterns, selects an approach among meaningful alternatives, or has consequences future
contributors need to understand.

### Coordination

- **Draft `2003-separate-ai-harness-cargo-workspace`.** When the developer tools leave the tracker
  workspace, `cargo metadata` at the root no longer lists them, and their rows would fail as
  non-members. That issue then decides whether the rows leave the catalog or the check reads both
  workspaces.
- **#3374** adds a step to the same hook and the same workflow. The later one rebases.
- **#1843** ports the hook scripts to Rust and carries the new step over.
- **#3124** plans a new workspace crate. If it lands first, its row is already required by the skill.

## Design and Ownership Review

Mostly not applicable: no asynchronous I/O, network readiness, resource cleanup or reusable
fixture. The one child process is `cargo metadata`, which runs to completion; the check reports its
failure as a `runtime_error`. The comparison is a pure function over the catalog text and the
member names, so its unit tests start no process.

## Bug-Fix Process

Not applicable. The catalog is complete today; this adds a missing guard.

## Regression Test Strategy

Not applicable as a bug. The unit tests of T3 pin the rule in both directions, and one of them has
the shape of the catalog of 2026-06-01: members without a row and a row without a member.

## Implementation Plan

Strategy: progressive, one small task after another, because each step uses the previous one. The
catalog is edited before the check exists, so the check passes from its first run.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                        | Notes / Expected Output |
| --- | ------ | ------------------------------------------- | ----------------------- |
| T1  | TODO   | Fix the rule                                | D1 to D6 are answered and recorded here, and D6 in the EPIC. Still to do: the rule written as a table of cases: member without a row, row without a member, repeated row, member listed only under "Extracted Packages", extracted crate that is a member, group row, unreadable crate cell, table without the column, missing heading, a table inside a code block. The background is measured again on the current `develop`. No code yet. |
| T2  | TODO   | Make the catalog follow the format          | `docs/packages.md`: the row of the root crate (D2), the "Community contributions" sentence (D3), and a short statement of the format next to the tables. Depends on T1. |
| T3  | TODO   | Implement the check with unit tests         | The crate of D4: a library function that compares the catalog text with the member names, and a thin command line that reads `docs/packages.md` and `cargo metadata --no-deps` from the same working tree. Each finding names the crate, the line when there is one, and the fix. Output and exit codes follow the CLI output contract, with a row in the table of its ADR. The crate is added with the `create-workspace-package` skill, its own catalog row included. Uses the `write-unit-test` skill. Depends on T2. |
| T4  | TODO   | Wire the check into the hook and CI         | A step in `contrib/dev-tools/git/hooks/pre-commit.sh` and one in `.github/workflows/docs-lint.yaml` (D5), both with the same command. The step list of the `run-pre-commit-checks` skill updated. Depends on T3. |
| T5  | TODO   | Update the documents that name the step     | `create-workspace-package` (its reference `artifacts-that-name-packages.md`) keeps the manual step and says that the check enforces it. `docs/packages.md` names the check. Depends on T4. |
| T6  | TODO   | Manual verification                         | M1 to M4 executed and recorded in `manual-verification-evidence.md`. Depends on T5. |
| T7  | TODO   | Completion review                           | Result compared with this specification; retrospective or progress-log entry. Depends on T6. |

## Commit Points

| Task | Coherent change set                                    | Commit policy                                        |
| ---- | ------------------------------------------------------ | ---------------------------------------------------- |
| T1   | The case table and the new measurement                 | Commit after focused validation and required review. |
| T2   | The catalog edits                                      | Commit after focused validation and required review. |
| T3   | The crate, its tests and its registration              | Commit after focused validation and required review. |
| T4   | The hook step, the workflow step and the step list     | Commit after focused validation and required review. |
| T5   | The skill and document text                            | Commit after focused validation and required review. |
| T6   | `manual-verification-evidence.md`                      | Commit after the scenarios are executed.             |
| T7   | The completion review                                  | Commit with the last evidence.                       |

For the test-producing work of T3, use the `write-unit-test` skill and complete the explicit
design review after each passing test increment, as the issue template describes. Use a
Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2003-check-package-catalog-against-workspace-members/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records the exception of `create-issue` that applies
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-30 13:51 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Drafted this specification at the maintainer's request of 2026-12-30. The member and catalog counts were measured on `develop` at `7b94e011a` with `cargo metadata --no-deps`. D1 to D6 are open.
- 2026-12-30 13:59 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Opened the draft-spec pull request #3442, where the maintainer reviews this specification and answers D1 to D6.
- 2026-12-30 16:57 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer accepted the recommended option (a) of D1 to D6 on 2026-12-30, in a working session, not in a GitHub comment. Recorded the answers here and the exception of D6 in the EPIC. T1 stays `TODO`: its case table is still to be written. No GitHub issue exists yet and no implementation is scheduled.

## Acceptance Criteria

The criteria follow the accepted answers to D1 to D6. A reviewer ticks a criterion once it is
verified; the author of the work leaves the criteria unticked.

- [ ] AC1: The check fails, and names the crate, when a workspace member has no row or more than one row.
- [ ] AC2: The check fails, and names the crate and its line, when a row outside "Extracted Packages" names a crate that is not a member, or a row inside it names a member.
- [ ] AC3: The check fails when it cannot find or read the catalog: a missing heading, a table without a `Crate Name` column, or an unreadable crate cell.
- [ ] AC4: Every workspace member, the root crate and the new crate included, has a row, and the check passes on the repository.
- [ ] AC5: The same command runs in the pre-commit gate and in `Docs Lint`.
- [ ] AC6: The output follows the `no-stdout-result` class of the CLI output contract.
- [ ] AC7: `docs/packages.md` states the format the check relies on, and `create-workspace-package` and `run-pre-commit-checks` name the check.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

Define verification before implementation starts and execute it before closing the issue.

### Automatic Checks

- `linter all`
- `cargo test -p package-catalog-check`
- The pre-commit and pre-push gates

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

M1 to M3 run in a scratch worktree that is never pushed; the changes are discarded afterwards.

| ID  | Scenario                      | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | ----------------------------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | A new crate without a row     | Add a minimal crate under `packages/` and its `members` entry, stage both, and run `./contrib/dev-tools/git/hooks/pre-commit.sh`. | The step of the check fails and names the crate and the file to edit. | TODO | `manual-verification-evidence.md` section V1 |
| M2  | A removed crate keeps its row | Undo M1. Add a row for a crate that does not exist to the main table and run the command of the check. | It fails and names the crate and the line. | TODO | `manual-verification-evidence.md` section V2 |
| M3  | The layout changes            | Undo M2. Rename one `Crate Name` header, run the command, restore the header and run it again. | The first run fails and names the table; the second passes. | TODO | `manual-verification-evidence.md` section V3 |
| M4  | The CI step runs              | Open the `Docs Lint` run of the implementation pull request and read the log of the new step. | The step ran the same command as the hook and passed. | TODO | `manual-verification-evidence.md` section V4, with the URL of the run |

Record the commands, the output and the toolchain in `manual-verification-evidence.md`, created from
`docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | TODO                   |          |

## Risks and Trade-offs

- **A row that says nothing useful.** The check sees that a row exists, not that its description is
  right. Mitigation: the reviewer still reads the row; the check only removes the need to notice
  its absence.
- **Partly staged changes.** The check reads the working tree, because `cargo metadata` does. A
  commit that leaves the catalog row unstaged passes the hook. Mitigation: `Docs Lint` reads the
  commit.
- **A stricter format for a document people edit by hand.** Mitigation: the format is what the
  tables already have, except for the root crate and the empty table, and each finding says how to
  fix it.
- **One more developer-tool crate before the EPIC decides where they live.** Mitigation: the
  maintainer approved it explicitly in D6, and the crate moves like its siblings.

Assumption: the workspace stays one Cargo workspace until this work is done (see Coordination).

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions,
material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why.
- An independent reviewer that receives this folder-style specification writes its result as a
  JSON reply file in `agent-replies/`, validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #2003 (parent EPIC), #3386 (follow-up F3), #3374 (precedent of D6), #1843, #3124
- Related PRs: #2589 and #2704 (the manual repairs of the catalog)
- Related ADRs: see Architectural Decisions
