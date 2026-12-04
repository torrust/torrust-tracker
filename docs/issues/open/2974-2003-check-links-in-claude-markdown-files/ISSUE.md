---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 2974
spec-path: docs/issues/open/2974-2003-check-links-in-claude-markdown-files/ISSUE.md
branch: "2974-check-links-in-claude-markdown-files"
related-pr: null
last-updated-utc: "2026-12-03 15:46"
semantic-links:
  skill-links:
    - create-issue
    - run-linters
    - install-linter
    - implement-workflow
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/run-linters/SKILL.md
    - .claude/skills/install-linter/SKILL.md
    - .claude/skills/implement-workflow/SKILL.md
    - lychee.toml
    - .github/lychee-online.toml
    - .github/workflows/docs-lint.yaml
    - .github/workflows/external-link-check.yaml
    - .github/skills/README.md
    - docs/testing.md
    - docs/issues/closed/2866-2003-move-skills-to-claude-skills/ISSUE.md
    - "issue #2003"
    - "issue #2866"
---

<!-- skill-link: create-issue -->

# Issue #2974 - Check links in `.claude/**/*.md` (the agent skills) with lychee

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Check the links in the Markdown files under `.claude/` (the agent skills and the agent files)
with the same link checker as the rest of the Markdown files, locally and in CI.

## Background

Classification: `task`. It closes a gap in the coverage of a check. No link is known to be broken
today.

Issue #2866 moved the agent skills from `.github/skills/` to `.claude/skills/`. The #2866 session said
in its final report (2026-11-17) that `lychee`, as `linter all` runs it, does not check
`.claude/**/*.md`. The GitHub issue recorded that claim as not verified.

### The gap is confirmed

It was confirmed read-only for this specification, on `develop` at `939c3dd79`, with
`linter 0.2.0` (torrust-linting) and `lychee 0.24.2`. No file was changed.

1. The source of torrust-linting `v0.2.0`, `src/linters/lychee.rs`, runs:

   ```text
   lychee --offline --no-progress --exclude-path '(^|/)target/' --exclude-path '(^|/)\.terraform/' '**/*.md'
   ```

   and adds the argument `.github/**/*.md` when the folder `.github` exists. It has no argument
   for `.claude` and no option to add one. `linter lychee --help` shows no option at all.
2. The same command with `--dump-inputs` added prints the files `lychee` would check. It printed
   944 files: 56 under `.github/` and none under `.claude/`. So the pattern `**/*.md` does not
   enter hidden folders, and `.github` is covered only because the linter names it.
3. `git ls-files` shows 64 tracked Markdown files under `.claude/` (58 under `.claude/skills/`, 6
   under `.claude/agents/`). None of them is checked.

Before the move, the skills were under `.github/skills/` and were covered by the `.github`
argument. After the move, that argument covers only the 53 redirect stubs that
`.github/skills/` still holds, the stub index and two files under `.github/workflows/`. So the
move silently removed the skills from the check.

What was not done: a broken link was not added to a skill to watch `linter lychee` pass. That
like-for-like proof is scenario M1 of this specification.

### The same gap in the online link check

`.github/workflows/external-link-check.yaml` (weekly, advisory) passes its own file list to
`lychee`: `README.md SECURITY.md 'docs/**/*.md' '**/AGENTS.md' 'packages/*/README.md'
'console/**/*.md' 'contrib/**/*.md' 'share/**/*.md' '.github/**/*.md'`. It has no `.claude`
pattern. The same command with `--dump-inputs` printed no file under `.claude/`. Its
configuration `.github/lychee-online.toml` still excludes two URLs with the comment
"(write-unit-test skill)", so the skills were meant to be in that check.

### The state of the links today

`lychee --offline --no-progress '.claude/**/*.md'`, run from the repository root so that
`lychee.toml` applies, reported 251 links, 229 OK, 22 excluded and 0 errors. So no local link
under `.claude/` is broken on `develop` at `939c3dd79`. The work is about the missing guard, not
about known broken links. The external URLs in those files were not checked (the run was offline).

### Where a fix can live

Two places can close the local gap. Both were looked at; the choice is decision D1.

- **This repository's `lychee.toml`.** A copy of `lychee.toml` with the line `hidden = true`
  added was tried from the scratch folder, with the linter's exact arguments. `lychee` then
  listed 1015 files: the 944 from before, the 64 under `.claude/`, and 7 under `.tmp/`. The link
  check of those 1015 files reported 0 errors. This shows two things. The setting closes the gap
  without a change in the linter. It also makes `lychee` enter other hidden folders that are not
  tracked: `.tmp/` (git-ignored) was entered, and `.claude/worktrees/` (ignored only through a
  local exclude file in the maintainer's checkouts) would be entered too. Both need an
  `exclude_path` entry. This trial ran `lychee` directly; the `linter` binary was not run with
  the changed configuration, because that needs an edit of the tracked `lychee.toml`.
- **The linter (torrust/torrust-linting).** It could name `.claude/**/*.md` as it names
  `.github/**/*.md`, or take the extra folders from configuration. This needs an issue and a
  change there, a release, and a version bump here in the seven places that pin
  `torrust-linting@0.2.0`: `.github/workflows/testing.yaml`, `.github/workflows/docs-lint.yaml`,
  `.github/workflows/copilot-setup-steps.yml`, the skills `setup-dev-environment` and
  `install-linter`, `.claude/skills/run-linters/references/linters.md` and
  `contrib/dev-tools/workflow-benchmarks/run-testing-baseline.sh`. The search that finds them is
  `git grep -n 'torrust-linting@' -- . ':!docs/issues' ':!docs/pr-reviews'`. No open
  issue in torrust/torrust-linting covers this (checked on 2026-12-03; its two open issues are
  about `shellcheck` exclusions and `clippy` flags).

## Scope

### In Scope

- Show the gap like-for-like once (scenario M1), so the fix has a before state.
- Make `linter lychee` check every tracked Markdown file under `.claude/`, in the place decision
  D1 selects.
- Make the online link check cover the same files (decision D2).
- Fix any broken link the widened checks find.
- Say in the `run-linters` skill which hidden folders the link check covers and why.

### Out of Scope

- Whether the other linters (`markdownlint`, `cspell`) cover `.claude/`. It was not checked for
  this specification. If the implementer finds a gap there, it is reported as its own finding.
- Removing the redirect stubs under `.github/skills/`.
- Changing the offline policy of `lychee.toml` or the exclusion of `docs/issues/closed/`.
- Making the online link check a merge requirement.

## Architectural Decisions

- Related ADRs: none known.
- ADRs to create: `None known`.

### Open Decisions

The maintainer has not decided these. Each has a recommendation.

**D1. Where the local check is fixed.**

| Option                                                                                           | Pros                                                                                                                             | Cons                                                                                                                                                                                         |
| ------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A. `hidden = true` in `lychee.toml`, with `exclude_path` entries for hidden folders not to check | One file in this repository. No release to wait for. Tried with `lychee` directly (see Background). Covers a future hidden folder too. | `lychee` enters every hidden folder, tracked or not, so each one that must not be checked needs an exclusion (`.tmp/`, `.claude/worktrees/`, others found in task T2). A new one can fail the check on one machine only. |
| B. Change torrust-linting to pass `.claude/**/*.md`, as it does for `.github`                    | The file list stays explicit. Other repositories that use the linter get it too.                                                 | An issue, a change and a release in another repository, then a version bump here in seven places. A second hard-coded folder name in the linter.                                              |
| C. A now, and an issue in torrust-linting so that the folders become configurable there          | The gap closes at once, and the durable design is tracked.                                                                       | Two steps. The repository setting may stay after the linter changes.                                                                                                                         |

Recommendation: C. The repository setting was shown to work and closes the gap at once. The
linter's hard-coded `.github` argument is the cause, so the linter should also be fixed, but
this repository does not have to wait for it.

**D2. The online link check.**

- Option A: add `'.claude/**/*.md'` to the file list of `.github/workflows/external-link-check.yaml`
  in this issue.
- Option B: a separate issue.
- Recommendation: A. It is one argument, it has the same cause, and the configuration already
  carries exclusions written for a skill. New failures on external URLs are possible; the
  workflow is advisory, and `docs/testing.md` says how to handle them.

## Design and Ownership Review

Not applicable. The work changes configuration and one workflow argument. It adds no child
process, asynchronous I/O, network readiness or test fixture.

## Bug-Fix Process

Not applicable: this is not a defect in code. It is missing coverage of a check. The work still
records a before state (M1) and an after state (M2), in the spirit of
`.claude/skills/fix-bug/SKILL.md`.

## Regression Test Strategy

Not applicable. The guard against a return of the gap is the check itself: after the change, a
broken link under `.claude/` fails `linter lychee`, which runs in the pre-commit hook and in
`.github/workflows/docs-lint.yaml`. Scenario M2 shows it once.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Strategy: one small work stream. The change is low risk and the tasks follow each other.

| ID  | Status | Task                                                         | Notes / Expected Output                                                                                                                                                                                      |
| --- | ------ | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T1  | TODO   | Decide D1 and D2 with the maintainer                         | The two decisions are recorded in this specification.                                                                                                                                                        |
| T2  | TODO   | Show the gap like-for-like and list the hidden folders       | M1 is recorded: a broken link in a skill, on a throwaway branch, passes `linter lychee`. The evidence also lists every hidden folder with Markdown files in a checkout, tracked or not, as input for T3.     |
| T3  | TODO   | Compare the designs of the fix                               | With option A or C of D1: the list of `exclude_path` entries, with the reason for each, compared with the file list before. With option B: the proposed change in torrust-linting. Recorded in the evidence. |
| T4  | TODO   | Apply the local fix                                          | `linter lychee` lists every tracked Markdown file under `.claude/` (checked with `--dump-inputs`) and no untracked hidden folder. `linter all` exits `0`.                                                    |
| T5  | TODO   | File the torrust-linting issue (only with option B or C)     | The issue exists in torrust/torrust-linting and is linked here. With option B this task also covers the release and the version bump in every place that pins the version (seven today; see Background for the search).                                |
| T6  | TODO   | Widen the online link check (only with option A of D2)       | The workflow's file list has `'.claude/**/*.md'`. A manual run of the workflow is recorded, and any failing external URL is fixed or excluded with a documented reason.                                      |
| T7  | TODO   | Fix the broken links the widened checks find                 | None is expected for local links (0 errors today). Each fixed link is listed in the evidence.                                                                                                                |
| T8  | TODO   | Update the `run-linters` skill                               | The skill says that the link check covers `.claude/` and `.github/`, and how. `lychee.toml` comments explain each new entry.                                                                                 |
| T9  | TODO   | Manual verification M2 and M3 and final checks               | Evidence recorded. Acceptance criteria reviewed.                                                                                                                                                             |

## Commit Points

| Task   | Coherent change set                                   | Commit policy                                        |
| ------ | ----------------------------------------------------- | ---------------------------------------------------- |
| T1     | The decisions in this spec                            | Commit after the maintainer's answer.                |
| T2, T3 | The before evidence and the design comparison         | Commit after focused validation.                     |
| T4     | The local fix (`lychee.toml`, or the version bump)    | Commit after focused validation and required review. |
| T6     | The workflow file list                                | Commit after focused validation and required review. |
| T7     | The fixed links, if any                               | Commit after focused validation.                     |
| T8     | The skill wording                                     | Commit after focused validation.                     |
| T9     | The after evidence                                    | Commit after focused validation.                     |

The broken link of M1 and M2 is never committed to the implementation branch. T5 changes no file
here with option C, except the link to the new issue in this specification. Every commit uses a
Conventional Commit message with the narrow scope and is signed with GPG.

## Progress Tracking

### Workflow Checkpoints

- [ ] Folder-style spec drafted in `docs/issues/drafts/{short-description}/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-03 13:31 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.

## Acceptance Criteria

- [ ] AC1: The evidence shows that, before the change, a broken relative link in a file under
      `.claude/skills/` passes `linter lychee`.
- [ ] AC2: After the change, the same broken link makes `linter lychee` fail and the message
      names the file.
- [ ] AC3: After the change, the files `linter lychee` checks include every tracked Markdown
      file under `.claude/` and no file of an untracked hidden folder (`.tmp/`,
      `.claude/worktrees/`). The evidence shows the list.
- [ ] AC4: The files that were checked before the change are still checked.
- [ ] AC5: The file list of `.github/workflows/external-link-check.yaml` covers `.claude/`, and
      one run of the workflow after the change is recorded (decision D2, option A).
- [ ] AC6: The `run-linters` skill says which hidden folders the link check covers.
- [ ] AC7: With option B or C of D1, the issue in torrust/torrust-linting is linked from this
      specification.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

Define verification before implementation starts and execute it before closing the issue.

### Automatic Checks

- `linter all`
- `linter lychee`
- The pre-commit hook: `./contrib/dev-tools/git/hooks/pre-commit.sh`
- The `docs-lint` workflow on the pull request

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                            | Human-oriented command/steps                                                                                                                                                                                   | Expected Result                                                                                           | Status | Evidence                                     |
| --- | ----------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The gap, before the change          | On a throwaway branch cut from `develop`, add a relative link to a file that does not exist to `.claude/skills/run-linters/SKILL.md`. Run `linter lychee; echo "exit=$?"`. Discard the edit.                       | `exit=0`: the broken link is not reported.                                                                | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The guard, after the change         | On the implementation branch, make the same edit without committing it. Run `linter lychee; echo "exit=$?"`. Discard the edit and run it again.                                                                | A non-zero exit and a message that names the skill file and the link; then `exit=0` without the edit.     | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | The file list, before and after     | On the implementation branch, in one checkout and on one tree, run the linter's `lychee` command with `--dump-inputs` twice: once with the configuration and arguments from before the change, once with those after it. Compare the two sorted lists with `diff`. | The only new files are the tracked Markdown files under `.claude/`. No file disappears.                   | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | The online check                    | Start the "External Link Check" workflow by hand on the fork branch, or run its `lychee` command locally with `.github/lychee-online.toml`. Read the report.                                                   | The report covers files under `.claude/`. Each failing URL is fixed or has a documented exclusion.        | TODO   | `manual-verification-evidence.md` section V4 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Every recorded result names the `linter` version and the `lychee` version, because the file
  list depends on both.
- M3 must run in a checkout that has a `.tmp/` folder with Markdown files, and, where possible,
  a `.claude/worktrees/` folder, so that the exclusions are really exercised.
- M3 compares two configurations on the same tree, not two branches. The implementation branch
  adds Markdown files outside `.claude/` (for example `manual-verification-evidence.md` from T2),
  and a comparison with `develop` would count them as new files. For the "before" run, take the
  old `lychee.toml` from the commit on which the implementation branch is based, not from the
  `develop` branch name: `develop` moves during the implementation, and its `lychee.toml` may
  change. Find that commit with `git merge-base develop HEAD`, record its hash in the evidence,
  and put the file into a scratch file with `git show <base commit hash>:lychee.toml`. Pass the
  scratch file with `--config`. With option B of D1, use the argument list of the old linter
  version.
- Create `manual-verification-evidence.md` from
  `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios.
- If a scenario fails, record the failure and the diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned. The scenarios are single commands.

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

- With `hidden = true`, `lychee` enters hidden folders that git does not track. A folder that
  exists only on one machine can then fail the check there and pass in CI. Each known one gets an
  exclusion, and the `run-linters` skill says what to do when a new one appears.
- In a checkout with many worktrees under `.claude/worktrees/`, a missing exclusion would make
  the check read every worktree's Markdown files.
- The trial for option A ran `lychee` directly, not through `linter`. Task T4 confirms it through
  the linter.
- The online check may report external URLs in the skills that fail for automated clients. Each
  needs a fix or a narrow exclusion in `.github/lychee-online.toml`.
- Assumption: `lychee 0.24.2` is the version in use. The pattern behaviour for hidden folders can
  differ between versions, and the linter installs `lychee` without pinning a version when it is
  missing. The evidence records the version.
- The counts in Background (944, 64, 56, 251) are from one checkout at `939c3dd79`. They change
  with every added file and are not acceptance values.

## Implementation Completion Review

After implementation, compare the result with this specification. Record
invalidated assumptions, material design changes, unexpected validation
findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from the repository
  template at `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue
  specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining
  why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it
  writes its result as a JSON reply file in the `agent-replies/` folder of the
  specification, named `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #2003 (parent EPIC), #2866 (moved the skills to `.claude/skills/`), #2150 (added
  the local link check)
- Linter: [torrust/torrust-linting](https://github.com/torrust/torrust-linting), `v0.2.0`,
  `src/linters/lychee.rs`
- Related ADRs: none
