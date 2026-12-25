---
name: create-issue
description: Draft an issue spec, get it approved, then create the GitHub issue (task, bug, feature or EPIC). Use when creating an issue, filing a bug or opening an EPIC.
semantic-links:
  skill-links:
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - docs/templates/ISSUE.md
    - docs/templates/EPIC.md
    - docs/templates/IMPLEMENTATION-RETROSPECTIVE.md
    - docs/templates/MANUAL-VERIFICATION-EVIDENCE.md
metadata:
  author: torrust
  version: "1.3"
---

# Creating Issues

## Issue Types

| Type        | Label     | When to Use                                  |
| ----------- | --------- | -------------------------------------------- |
| **Task**    | `task`    | Single implementable unit of work            |
| **Bug**     | `bug`     | Something broken that needs fixing           |
| **Feature** | `feature` | New capability or enhancement                |
| **Epic**    | `epic`    | Major feature area containing multiple tasks |

Bug handling is semantic, not metadata-only. If the requested work describes observed behavior
that is broken, incorrect, stale, misleading, unexpectedly failing, or regressed, treat it as a bug
even when the issue type or GitHub labels say something else. Load
[fix-bug](../fix-bug/SKILL.md) and include the bug-only specification sections it
requires.

## Workflow Overview

The process is **spec-first**: write and review a specification before creating the GitHub issue.

Lifecycle docs:

- Open issue specs: [`docs/issues/open/README.md`](../../../docs/issues/open/README.md)
- Closed issue buffer: [`docs/issues/closed/README.md`](../../../docs/issues/closed/README.md)

1. **Draft a folder-style specification** in `docs/issues/drafts/` using the repository templates
   appropriate to the issue type (`docs/templates/ISSUE.md` for Task/Bug/Feature,
   `docs/templates/EPIC.md` for Epic). Concrete folder-style primary
   specifications use the allowed uppercase filenames `ISSUE.md` or `EPIC.md`.
2. **User reviews** the draft specification
3. **Create GitHub issue**, then decide whether to open a spec-only PR and name the branch to match
4. **Move the spec directory to `docs/issues/open/`** and include the issue number
5. **Pre-commit checks** and commit the spec

For complex or high-impact issues, a **spec-first PR** is recommended:

- Open a branch containing only issue-spec/EPIC documentation changes
- Submit and merge that PR into `develop` first
- Start implementation only after the specification PR has been reviewed and merged
- Link the issue with `Related to #<number>` so the spec-only PR does not close it on merge, and
  scan the PR title, body and commit messages for closing keywords as the `open-pull-request`
  skill's [Issue Linking Rules](../open-pull-request/SKILL.md#issue-linking-rules) require

This improves visibility and allows maintainers/contributors to review scope and acceptance
criteria before code changes begin.

**Never create the GitHub issue before the user reviews and approves the specification.**

## Legacy Issues

An open GitHub issue opened by a maintainer (josecelano, its bot account josecelano-bot, or da2ce7) must have its spec in this repository (maintainer
decision, 2026-12-08). An issue filed before this rule is a **legacy issue**:

- Write its spec by copying the issue body and comments into `docs/issues/open/{number}-{slug}/ISSUE.md` (`EPIC.md` for an EPIC), without
  changing the scope, and say in a visible note that the spec was copied and **not reviewed** against the code. Do not
  review the issue to write the copy. When work on the issue starts, analyse the issue again and compare it with the
  current code first: a spec, however recent, describes something that happened in the past.
- A legacy issue that is already done gets its spec in `docs/issues/closed/` in a spec-only pull request whose body
  says `Closes #{number}`, so merging it closes the issue. Do not ask the maintainer to close it by hand.
- An issue opened by someone who is not a maintainer can stay GitHub-only. When a maintainer decides to work on it, he
  creates the official spec.

## Plan The Work

When you draft the specification, also plan the work it describes:

1. **Classify the issue** as `task`, `bug` or `feature`, and give the reason in one sentence.
2. **Choose the implementation strategy** that fits the risk and the coupling, and say why:
   parallel work streams for independent changes, progressive implementation for high-risk
   changes, a spike first when the requirements are unclear.
3. **Break the work into tasks** that are small, independent and verifiable. A task is about a day
   of focused work or less and has one deliverable. For each task write its intent, its expected
   output, how it is verified and what it depends on. The implementation steps inside a task are
   for whoever implements it.
4. **State the risks and the assumptions** the plan rests on in the `Risks and Trade-offs` section.
5. Follow the [verification types](../../../docs/testing.md#verification-types) when you write the
   verification plan.

Leave no acceptance criterion ambiguous and no task vague: a criterion or a task that cannot be
verified is rewritten before the draft is reviewed. When the person who implements the work asks a
question because the specification is incomplete or does not match the code, answer it and update
the specification before implementation resumes.

## Step-by-Step Process

### Step 1: Draft Issue Specification

Create a specification with a **temporary name** (no subissue number yet). When the proposed
subissue has a known parent EPIC, prefix the draft name with that EPIC's GitHub issue number:

```text
docs/issues/drafts/{epic-issue-number}-{short-description}/ISSUE.md
```

This prefix identifies the known parent EPIC; it is not a placeholder for the future subissue's
own GitHub issue number. Do not infer a parent EPIC from related issues, ADRs, or topic overlap.
If the parent is not explicitly established, use an unnumbered descriptive draft folder:

```bash
mkdir -p docs/issues/drafts/{short-description}
touch docs/issues/drafts/{short-description}/ISSUE.md
```

All new specifications use a folder-style layout. It keeps issue-local artifacts, such as an
immutable source snapshot, evidence, design input, or an implementation retrospective with the
main specification. Place the main specification in uppercase `ISSUE.md`, or `EPIC.md` for an
EPIC; issue-local supporting artifacts use lowercase kebab-case names:

```bash
mkdir -p docs/issues/drafts/{short-description}
touch docs/issues/drafts/{short-description}/ISSUE.md
```

For an EPIC, use:

```bash
mkdir -p docs/issues/drafts/{short-description}
touch docs/issues/drafts/{short-description}/EPIC.md
```

For a known parent EPIC, apply the same prefix to a folder-style draft:

```bash
mkdir -p docs/issues/drafts/{epic-issue-number}-{short-description}
touch docs/issues/drafts/{epic-issue-number}-{short-description}/ISSUE.md
```

Select the template by issue type:

- Task/Bug/Feature: [docs/templates/ISSUE.md](../../../docs/templates/ISSUE.md)
- Epic: [docs/templates/EPIC.md](../../../docs/templates/EPIC.md)

Before presenting the draft for review, initialize these sections so progress can be tracked
explicitly during implementation:

- YAML frontmatter metadata (including `status`, `epic`, `github-issue`, `spec-path`, and `last-updated-utc`)
- `Implementation Plan` (or `Subissues` for epics) with explicit status values
- For Task, Bug, and Feature specifications, `Commit Points` that map each code-, test-,
  configuration-, or documentation-changing implementation task to a small, coherent,
  independently reviewable commit opportunity. EPICs track delivery through `Subissues`; their
  implementation commit points belong in the linked subissue specifications. Record justified
  no-change decisions in task evidence without creating an empty commit.
- `Architectural Decisions`, linking relevant ADRs and listing any ADRs expected from the work
- `Progress Tracking` (`Workflow Checkpoints` and first `Progress Log` entry; an AI agent names
  its model after the agent in each log entry it writes)
- `Acceptance Criteria` and `Acceptance Verification`
- `Implementation Completion Review`, with the conditions for creating an
  issue-local `implementation-retrospective.md` or recording why one is
  unnecessary

Task, Bug, and Feature drafts also keep the template's `Design and Ownership Review`,
`Bug-Fix Process`, and `Regression Test Strategy` sections: fill each one when its concern applies,
or write `Not applicable` as the template instructs.

The draft must also include a verification policy that is explicit and enforceable:

- Automatic checks to run after implementation (`linter all`, relevant tests, pre-push checks when applicable)
- A [manual verification applicability](#manual-verification-applicability) assessment for each
  scope, with scenarios for runtime changes and a separate record for each proposed exclusion
- Toolchain-qualified validation evidence for every recorded command result when a toolchain or runtime can affect behavior; for example, name the `nightly Rust toolchain` for `cargo +nightly fmt --all -- --check`
- When a disposable verification script is proposed, its issue-local path, concrete automatic-test rationale, removal/retention owner, and, for Python, why Rust is unsuitable for that script
- A post-implementation acceptance criteria review step
- An evidence-based implementation completion review that records reusable
  lessons, material design changes, or deviations from the plan. Use
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` when a separate
  retrospective is warranted; otherwise require a concise progress-log entry
  explaining why it is not.

For work involving child processes, asynchronous I/O, network readiness,
resource cleanup, or reusable test fixtures, the draft must additionally define:

- a responsibility and ownership map;
- normal and failure/drop-path resource lifetime invariants;
- absolute deadline coverage for every awaited readiness operation; and
- a design-review checkpoint after the first passing vertical slice.

For testing or coverage-focused issue specs, also require:

- an issue-local, human-readable coverage-evidence document when coverage is measured;
- the exact reproducible coverage command and a statement of what paths and code types it includes;
- separate aggregate/global and unit-only baseline/current tables, plus per-file coverage and
  prioritized uncovered functions, regions, or behavior gaps. Aggregate/global coverage tracks all
  selected test levels; unit-only coverage tracks the primary package-local objective. Do not infer
  sufficient unit coverage from aggregate, integration, example, or end-to-end results. Record
  integration-only results separately when they inform an ownership decision; and
- a policy to retain concise Markdown evidence rather than raw generated JSON, LCOV, or HTML
  artifacts unless the artifact itself has a documented human-review purpose.

For package-testing work, require a feasible focused unit test to be assessed before accepting
higher-level coverage as sufficient. Integration, example, root, or end-to-end coverage may retain
a distinct contract, but must not be used to decline a package-owned unit test that is deterministic
and readable at the unit boundary. A documented no-unit-test decision must state why the behavior
cannot be protected appropriately by a unit test or why the higher-level boundary is demonstrably
clearer and more maintainable.

For bug work, even when the metadata is wrong or missing, the draft must include `Bug-Fix Process`
and `Regression Test Strategy` sections that link to
[fix-bug](../fix-bug/SKILL.md). The verification plan must require issue-local
`manual-verification-evidence.md` for the initial real-artifact reproduction and final like-for-like
recheck. If reproduction is infeasible, the evidence file must record the attempted commands,
blocking constraint, and strongest substitute evidence. Attempt the reproduction while drafting,
before the draft goes to review, and record its classified outcome in that file, as
[Reproduce Before Review](../fix-bug/SKILL.md#reproduce-before-review) requires.

When the plan adds or changes tests, include a progressive test-development loop: use the
`write-unit-test` skill; make the smallest behavior-focused increment; and, after it passes focused
validation, perform and record an explicit design review before maintainer review and commit. The
review must confirm the test exposes the one causal initial-state difference, its fixture owns only
incidental mechanics, and the production Act plus independently specified expected result remain
visible. Make the review enforceable with the mandatory prose-first Arrange-Act-Assert comparison:
write temporary prose for each section, refactor until the code expresses it, remove redundant prose,
and record the result in task evidence or a file-local plan. Complete this review for every
test-producing subtask before starting the next one. Stop for maintainer review after the final
increment before final verification, commit, or pull request. Direct test authors to the test
refactoring-pattern catalog when applicable. Require the test-design review to judge helper
boundaries by meaningful named actions and abstraction-level alignment, not caller count; a
single-use helper is valid when it hides only incidental mechanics. Use the independent Task
Reviewer for the final pre-PR review of the completed issue, not as a mandatory reviewer for every
subtask.

During implementation, create an ADR when an important architectural decision
emerges, even if the issue draft did not anticipate it. Link the ADR from the
issue specification and update the architectural-decisions section. For each
planned ADR, identify its expected root or package-local collection by decision
scope: use `docs/adrs/` for repository-wide, multi-package, and inter-package
decisions, and `packages/<package>/docs/adrs/` only for decisions owned solely
by an extractable package. Do not choose placement only from the implementation
paths expected to change.

Use **placeholders** for the issue number until after creation (for example `github-issue: null`
or `[To be assigned]` in the heading/body content).

Set `epic: {epic-issue-number}` only when the draft is an explicitly established subissue; otherwise
set `epic: null`. An EPIC subissue draft must also identify the parent directly below its title.

After drafting, run linters:

```bash
linter markdown
linter cspell
```

### Step 2: User Reviews the Draft

**STOP HERE** — present the draft to the user. Iterate until approved.

### Step 3: Create the GitHub Issue

After user approval, format the issue body and create the issue.

#### Format Body Text for GitHub

Before calling the GitHub API or CLI, review and reformat the issue body following the
`write-markdown-docs` checklist for GitHub surfaces:

- Write each paragraph as a **single continuous line** — do not hard-wrap at any fixed column width
- Use GitHub Flavored Markdown (GFM) conventions
- Check for accidental `#NUMBER` autolinks (only use `#NUMBER` for intentional issue/PR references in this repository; write a reference into another repository as `owner/repo#NUMBER` or a full URL, because a bare `#NUMBER` links to this repository)

#### Create the Issue

**GitHub CLI:**

```bash
gh issue create \
  --repo torrust/torrust-tracker \
  --title "{title}" \
  --body "{body}" \
  --label "{label}"
```

#### Decide the Spec-Only PR and Name the Branch

Right after the issue is created, and before you move, commit, or push anything, decide with the
maintainer whether to open a spec-only PR first (see Optional Step 6). The answer sets the branch
name:

- Spec-only PR: `{issue-number}-{short-description}-spec`. The base name stays free for the
  implementation branch.
- No spec-only PR: `{issue-number}-{short-description}`.

If you started on a temporary branch (for example, a draft name chosen before the issue number
existed), rename it now to the name chosen above. Set the issue specification frontmatter
`branch:` to the same name; an EPIC specification has no `branch:` field, and the frontmatter
validator rejects one. Renaming a branch after its PR is open does not move the PR on GitHub. You
have to open a new PR and close the old one.

### Step 4: Move the Specification to Open Issues

Move the folder-style specification from `drafts/` to `open/` using its assigned issue number:

```bash
git mv docs/issues/drafts/{short-description} \
  docs/issues/open/{number}-{short-description}
```

For a subissue of a known EPIC, replace the draft's parent-only prefix with both GitHub issue
numbers:

```bash
git mv docs/issues/drafts/{epic-issue-number}-{short-description} \
  docs/issues/open/{number}-{epic-issue-number}-{short-description}
```

For folder-style specifications, the main document is
`docs/issues/open/{number}-{short-description}/ISSUE.md`, or `EPIC.md` for an EPIC. Keep all
issue-local artifacts in the same directory. Update the `spec-path` and all internal artifact
references after the move, and change `status` from `draft` to the value that matches the issue's
real state: `planned`, `in-progress`, `blocked`, or `in-review`. The frontmatter validator rejects
`draft` and `done` in `open/`; the status for each lifecycle folder is in the
[frontmatter migration checklist](../../../contrib/dev-tools/checks/frontmatter-validator/README.md#migrating-a-legacy-spec-to-v1).
Then search the rest of the tree for live references to the former draft path, whether
`docs/issues/drafts/{short-description}` or
`docs/issues/drafts/{epic-issue-number}-{short-description}`, and repair them; retain paths in
immutable historical records only when they accurately describe the path at that time. For
`issue-spec` markers on affected artifacts outside the issue folder, use the stable `issue: #<number>`
marker. Inside the issue folder, keep the `issue-spec` key and update its value to the moved primary
specification, as the issue-spec lifecycle in `docs/skills/semantic-skill-link-convention.md` requires.

Update any issue number placeholders inside the file.

### Step 5: Commit and Push

```bash
linter all    # Must pass

git add docs/issues/
git commit -S -m "docs(issues): add issue specification for #{number}"
git push {your-fork-remote} {branch}
```

### Optional Step 6 (Recommended for Complex Issues): Spec-Only PR

When the issue is complex, cross-cutting, or likely to need scope negotiation, open a PR that
contains only the issue specification changes:

1. Use the `{issue-number}-{short-description}-spec` branch chosen in Step 3 ("Decide the
   Spec-Only PR and Name the Branch"), cut from `develop`. Do not branch again. The base
   `{issue-number}-{short-description}` name stays reserved for the later implementation branch,
   and the issue specification frontmatter `branch:` value is the same `-spec` branch name. An
   EPIC specification has no `branch:` field.
2. Commit only spec changes (`docs/issues/`, and if needed templates/skills)
3. Push branch to your fork remote (for example `josecelano`)
4. Open PR in the **upstream repository** (`torrust/torrust-tracker`) targeting `develop`
5. If using fork-based workflow, set head as `{fork-owner}:{branch}` (for example
   `josecelano:1771-spec-first-pr-workflow-spec`)
6. Do not open the PR in the fork repository unless explicitly requested
7. Merge PR after review
8. Start implementation work in the reserved base branch and open a separate implementation PR

> **Important — keep an unfinished issue open from a spec-only PR.**
> The issue must remain open until the implementation is merged. Link it with `Related to #<number>`
> and write no closing keyword followed by a reference to the issue in the PR title, body or commit
> messages, scanning all three as the `open-pull-request` skill's
> [Issue Linking Rules](../open-pull-request/SKILL.md#issue-linking-rules) describe.
> The exception is the spec-only pull request of a legacy issue that is already done (see "Legacy Issues"):
> its body says `Closes #<number>`, because merging it must close the issue.

Policy notes:

- Never push directly to `develop` or `main`.
- To merge into `develop` or `main`, open a PR in `torrust/torrust-tracker` from a fork branch (`<fork-owner>:<branch>`).
- Remote names are contributor-specific (`josecelano`, `origin`, `torrust`, etc.); use your configured fork remote.

Recommended GitHub CLI command for fork-based PRs:

```bash
gh pr create \
  --repo torrust/torrust-tracker \
  --base develop \
  --head {fork-owner}:{branch} \
  --title "{title}" \
  --body-file {body-file}
```

## Verification Requirements for Issue Specs

When creating or updating issue/epic specs, ensure these requirements are present in the spec
before implementation starts:

1. **Automatic verification**: list required automated checks.
2. **Manual verification**: identify each scope and define human-oriented scenarios with concrete steps
   and expected results for every runtime-observable change, including bug reproduction.
3. **Evidence tracking**: track scenario status and evidence in the spec. Include an applicability
   record for each scope proposed for non-applicability.
4. **Post-implementation AC review**: explicitly require acceptance criteria to be re-reviewed
   against observed behavior before closing the issue.
5. **Implementation completion review**: require an evidence-based review after
   implementation. Create an issue-local retrospective for reusable lessons,
   material design changes, or meaningful deviations from the plan; otherwise
   record why none was needed in the issue progress log.

### Manual Verification Applicability

Assess each distinct scope within each issue or epic subissue. If it changes behavior observable
at runtime, require actual execution against the finished artifact. Record commands or interactions,
output, relevant logs and conclusions in issue-local `manual-verification-evidence.md`. If execution
is impossible, mark the scenario `BLOCKED` until it can run. An infeasible bug reproduction or
recheck still follows the infeasibility rule in [fix-bug](../fix-bug/SKILL.md).

For a scope with no runtime-observable change, the author may propose non-applicability. Record:

- The exact scope and why it changes no runtime-observable behavior.
- Named substitute evidence and references to its results.
- Explicit maintainer approval with an attributable decision reference.
- The independent task reviewer's conclusion on coverage and evidence against the final diff.

Leave future results and decisions pending at drafting time. A proposal stays pending until the
maintainer explicitly approves it. A change label, passing tests, cost or inability to run a
scenario cannot justify non-applicability. A later runtime change invalidates approval for the
affected scope and requires real scenarios.

For mixed work, require both outcomes by scope. Keep the manual verification criterion `TODO`
until every applicable scenario passes with execution evidence and every other scope has a
complete, approved record confirmed by independent review. All other criteria still apply.

A specification created before this section was added keeps its existing manual verification section
and is reviewed against it. The applicability record is required only for specifications created or
re-planned afterwards.

## Naming Convention

Use one of these layouts:

| Layout      | Status                                                                                  | Main specification path                 |
| ----------- | --------------------------------------------------------------------------------------- | --------------------------------------- |
| Folder      | Required for all new specifications                                                     | `{number}-{short-description}/ISSUE.md` |
| Single file | Legacy only; migrate when materially updating it or when adding an issue-local artifact | `{number}-{short-description}.md`       |

### Migrating Legacy Specifications

All legacy single-file issue and EPIC specifications are being migrated in the
planned archive batches tracked by issue #2159. Do not create new single-file
specifications or migrate an actively edited record without coordinating its
move.

1. Move the existing primary document into a folder with its current issue
   prefix and the allowed uppercase primary filename: `ISSUE.md` or `EPIC.md`.
2. Update the moved document's `spec-path`, `semantic-links.related-artifacts`,
   and relative links to issue-local documents.
3. Search for live references to the former path and repair them. Retain paths
   in immutable historical records only when they accurately describe the path
   at that time.
4. Add any new issue-local artifact after the move, then validate Markdown
   links and frontmatter.

For example, migrate an issue specification with:

```bash
mkdir docs/issues/open/42-short-description
git mv docs/issues/open/42-short-description.md \
  docs/issues/open/42-short-description/ISSUE.md
```

Examples:

- `1697-ai-agent-configuration/ISSUE.md`
- `42-add-peer-expiry-grace-period/ISSUE.md`
- `523-internal-linting-tool/ISSUE.md`
- `2022-vendor-and-document-maintainer-merge-workflow/ISSUE.md`
- `1669-overhaul-packages/EPIC.md`
