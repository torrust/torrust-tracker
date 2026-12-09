---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 2979
spec-path: docs/issues/open/2979-2003-free-build-and-worktree-resources-when-their-use-ends/ISSUE.md
branch: "2979-free-build-and-worktree-resources-when-their-use-ends"
related-pr: null
last-updated-utc: "2026-12-03 14:45"
semantic-links:
  skill-links:
    - create-issue
    - create-feature-branch
    - cleanup-completed-issues
    - push-changes
    - run-pre-commit-checks
    - run-pre-push-checks
    - update-dependencies
    - update-github-workflow-actions
  related-artifacts:
    - AGENTS.md
    - docs/git-hooks.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-feature-branch/SKILL.md
    - .claude/skills/cleanup-completed-issues/SKILL.md
    - .claude/skills/push-changes/SKILL.md
    - .claude/skills/run-pre-commit-checks/SKILL.md
    - .claude/skills/run-pre-push-checks/SKILL.md
    - .claude/skills/update-dependencies/SKILL.md
    - .claude/skills/update-github-workflow-actions/SKILL.md
    - docs/research/20261202-agent-bash-command-usage/README.md
    - "issue #2003"
---

<!-- skill-link: create-issue -->

# Issue #2979 - Free build and worktree resources at the step that ends their use

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Make contributors and AI agents free build and worktree resources at the workflow step that ends
their use, instead of "periodically". A finished branch must not leave a `target/` directory or an
unused worktree on disk.

## Background

### What the maintainer reported

The maintainer reported, through the EPIC #2003 coordinator session, that on 2026-11-10 about
555 GB of old `target/` directories, each in the worktree of a finished agent session, filled his
disk. The figure and the date are recorded here as reported. They were not measured for this specification, and no
record of the incident exists in the repository.

### What the repository says today

Checked on `develop` at `939c3dd79`. The search covered `.claude/skills/`, `.claude/agents/`,
`AGENTS.md` and `docs/git-hooks.md`, case-insensitive.

- `cargo clean`: no match.
- `git worktree`: no match. The word "worktree" appears once, in
  `.claude/skills/open-pull-request/SKILL.md:101`, where it means the working tree that a check
  covers. It is not about `git worktree`.
- "periodically", about cleaning: four lines in three skills. All four are about log and output
  files in `.tmp/`, not about `target/` or a worktree:
  - `.claude/skills/push-changes/SKILL.md:192`: "clean stale `pre-push-*.log` files periodically."
  - `.claude/skills/run-pre-push-checks/SKILL.md:55`: "Clean stale files periodically."
  - `.claude/skills/run-pre-push-checks/SKILL.md:136`: "clean stale `pre-push-*.log` files
    periodically."
  - `.claude/skills/run-pre-commit-checks/SKILL.md:154`: "clean stale `pre-commit-*.log` files
    periodically."
- `.claude/skills/cleanup-completed-issues/SKILL.md` uses "periodically" at lines 34, 36 and 302.
  Those lines are about archiving closed issue specs and are not part of this issue.
- `AGENTS.md` mentions `target/` only in Essential Rule 3 (line 137, never commit it) and `.tmp/`
  at lines 24, 53 and 54. It has no rule about freeing resources.
- `docs/git-hooks.md` (44 lines) covers only SSH idle timeouts during pushes. It does not mention
  `target/`, stale builds or copied checkouts.
- The only step that runs after a merge is in `.claude/skills/create-feature-branch/SKILL.md`
  lines 140 to 146 ("Cleanup After Merge"). It checks out `develop`, pulls, and deletes the local
  branch. It does not free build output and does not mention any worktree.
- `.claude/skills/update-dependencies/SKILL.md` and
  `.claude/skills/update-github-workflow-actions/SKILL.md` create a timestamped branch
  (`UPDATE_BRANCH`). Neither has a step that deletes it after the merge.
- Outside the searched set, `docs/benchmarking.md:84` uses `git worktree add --detach` for a
  benchmark baseline. It is a reference for wording only.

So the main finding of the GitHub issue still holds: no workflow step frees build output or removes
a worktree. One detail of the GitHub issue needs a correction: the four "periodically" lines do
not talk about `target/`. They cover small log files. Replacing them is a consistency fix; it does
not solve the disk problem by itself.

### A related failure that is not yet verified

The GitHub issue says that a copied or renamed checkout with a stale `target/` kept a stale
`CARGO_BIN_EXE_*` path, and that the merge script's pre-push check failed because of it, as a
follow-up of #2714. No record of this failure was found in the repository: the spec of #2714
(`docs/issues/closed/2714-2003-wait-for-pr-review-head-race-between-requests/ISSUE.md`) does not
mention it, and no document describes a stale `CARGO_BIN_EXE_*` path after a copy or a rename.
Task T1 confirms it before anything is written about it.

### Cross-reference

The research document `docs/research/20261202-agent-bash-command-usage/README.md` lists this
issue in its section 6 ("Cross-References", line 199) as a pointer. It reports no measurement
about `cargo clean`, `target/` size or any worktree.

## Scope

### In Scope

The five items below are proposals. The open decisions D1 to D7 settle them before any file
changes.

1. A principle: free a resource at the phase that ends its use. D1 decides whether it is in
   `AGENTS.md` or only in the skill that owns the step.
2. A close-out step that frees build output, and removes a worktree only when the safety
   conditions in the acceptance criteria hold. Otherwise it cleans only `target/`, and not while
   another process uses the worktree (AC3).
3. Replace the four "periodically" lines with a real step or a link to it, unless D4 selects
   Option C.
4. Optional: delete the temporary update branch in the two updater skills after the merge.
5. A note in `docs/git-hooks.md` on copied or renamed checkouts with a stale `target/`, only if
   T1 confirms the failure.

### Out of Scope

- A cleanup command that the maintainer runs himself across all his checkouts. That stays in his
  own tooling, outside this repository.
- Cleaning the self-hosted CI runner. `contrib/dev-tools/self-hosted-runner/docker-ci-prune.sh`
  and `docs/self-hosted-runner.md` own that.
- Changing where Cargo writes build output (a shared `CARGO_TARGET_DIR`, `build-dir`). It could
  reduce the problem, but it is a different change with its own risks.
- A worktree that an agent application creates and removes by itself. The step may mention it,
  but it does not manage it.

## Open Decisions

No decision below is made. Each has a recommendation from the author of this specification.

### D1: Where the principle lives

- Option A: one short rule in `AGENTS.md` (for example a new Essential Rule), with a link to the
  step that implements it.
- Option B: only in the skill that owns the close-out step; nothing in `AGENTS.md`.

Recommendation: Option A, in one or two lines. `AGENTS.md` is loaded in every session, so the rule
is seen even when no skill is active. The procedure itself stays in one skill.

### D2: Which document owns the close-out step

The GitHub issue names `create-feature-branch` and "the issue close-out description". No document
with that name exists on the current tree: the terms "close-out" and "close out" do not appear in
`.claude/skills/` or `docs/agents/`. The candidates are:

- Option A: `create-feature-branch`, section "Cleanup After Merge". It already owns the end of a
  branch's life.
- Option B: `cleanup-completed-issues`. It runs after the pull request is merged and the issue is
  closed.
- Option C: a new skill for freeing resources, linked from both.

Recommendation: Option A as the single owner, with a one-line link from
`cleanup-completed-issues` and from the pull-request loop (`wait-for-pr-review`, the step after
the pull request is merged or closed). A new skill is not needed for a short procedure.

### D3: What the step does to `target/`

- Option A: always run `cargo clean` in the checkout whose branch ended.
- Option B: run `cargo clean` only in a worktree or an extra checkout. In a checkout that the
  contributor keeps using for the next branch, keep `target/`, because the next build reuses it.

Recommendation: Option B. The reported problem is build output in checkouts that nobody uses
again. Cleaning the main checkout after every branch costs a full rebuild each time.

### D4: The four "periodically" lines

- Option A: replace each line with a link to the close-out step, and make that step delete the
  hook logs in `.tmp/`.
- Option B: replace each line with its own concrete step (for example, delete the logs of a
  successful run at once).
- Option C: leave them. They are about small files.

Recommendation: Option A. One place says when cleaning happens. Note that `.tmp/` can hold
evidence that is not yet copied into a specification; the step must say to copy it first.

### D5: Deleting the temporary branch in the two updater skills

- Option A: add a step after the merge that deletes the local `UPDATE_BRANCH` and the branch on
  the fork.
- Option B: leave the updater skills unchanged.

Recommendation: Option A if D2 chooses a single owner: the updater skills then link to it and do
not repeat the commands.

### D6: The note in `docs/git-hooks.md`

- Option A: add the note when T1 reproduces the failure.
- Option B: drop the item when T1 cannot reproduce it, and record that in the progress log.

Recommendation: decide by the result of T1. Do not document a failure that nobody can reproduce.

### D7: How "no process uses it" is checked

The condition needs one concrete, documented command. Candidates are a process search by path
(`pgrep -af <worktree path>`) and an open-file search (`lsof +D <worktree path>`, which can be
slow on a large tree). Neither was tested for this specification.

Recommendation: pick the command in T3 after trying both on a real worktree, and write down what
it does not detect.

## Architectural Decisions

- Related ADRs: none known.
- ADRs to create: none known. The change is a workflow rule and a procedure in a skill.

## Design and Ownership Review

No code is planned. The resource-cleanup concern applies to the procedure:

- The step removes a worktree only when all three safety conditions hold (AC2). When one fails, or
  cannot be checked, the step keeps the worktree. It then frees the build output only when no
  other process uses the worktree (AC3). A build that still runs must not lose its `target/`.
- The step never uses `git worktree remove --force` and never deletes a worktree directory with
  `rm`.
- An agent whose working directory is the worktree is itself a process that uses it. The step
  must say what that agent does (clean `target/` when no build of its own still runs and no other
  process uses the worktree, and report that the worktree remains).

## Bug-Fix Process

Not applicable. This is a workflow and documentation change. If T1 shows that the stale
`CARGO_BIN_EXE_*` failure is a defect in a script of this repository, that defect gets its own
issue.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Strategy: progressive. T1 and T2 are read-only and settle the open points. The edits follow, one
document owner at a time, so that each commit is small.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                                | Notes / Expected Output                                                                                                                                                                                                                              |
| --- | ------ | --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Confirm the stale `CARGO_BIN_EXE_*` failure          | Ask the maintainer for the original error, or reproduce it: build, copy or rename the checkout, run the pre-push check. Output: the commands and the result in `manual-verification-evidence.md`, and D6 settled.                                    |
| T2  | TODO   | Review the decisions with the maintainer             | D1 to D5 and D7 are answered and recorded in this specification. The Background searches are run again on the current `develop` and the line numbers updated.                                                                                        |
| T3  | TODO   | Write the close-out step in the owner chosen in D2   | The step lists the commands in order: check the three safety conditions, remove the worktree or clean `target/`, delete the branch. Each condition has one concrete command (D7). Depends on T2.                                                      |
| T4  | TODO   | Review the step on a real worktree                   | Design review: run the T3 step by hand on a scratch worktree for the pass case and for each failing condition (M1 to M4). Output: evidence, and the step corrected where it was unclear. Depends on T3.                                               |
| T5  | TODO   | Add the principle to `AGENTS.md`                     | Only if D1 chooses Option A: the rule from D1, with a link to the T3 step. No procedure text in `AGENTS.md`. With Option B the task is dropped, and the owner skill of T3 states the principle. Depends on T3.                                        |
| T6  | TODO   | Apply D4 to the four "periodically" lines            | The lines in `push-changes`, `run-pre-push-checks` (two) and `run-pre-commit-checks` follow D4. With Option A or B, a search for "periodically" in these three skills returns nothing. With Option C the four lines stay, no skill file changes, and the choice is recorded here. Depends on T3. |
| T7  | TODO   | Update the two updater skills                        | Only if D5 chooses Option A: `update-dependencies` and `update-github-workflow-actions` link to the step for the temporary branch. Depends on T3.                                                                                                     |
| T8  | TODO   | Add the note to `docs/git-hooks.md`                  | Only if T1 reproduced the failure: the symptom, the cause and the fix (`cargo clean` in the copied checkout). Depends on T1.                                                                                                                          |
| T9  | TODO   | Link the step from the workflows that end a branch   | `cleanup-completed-issues` and the after-merge step of the pull-request loop link to the T3 step and do not repeat it. Skill-link markers of the changed skills are reviewed (Essential Rule 7). Depends on T3.                                       |

## Commit Points

| Task | Coherent change set                               | Commit policy                                        |
| ---- | ------------------------------------------------- | ---------------------------------------------------- |
| T1   | Evidence file for the stale-path check            | Commit after the result is recorded.                 |
| T2   | Decisions recorded in this specification          | Commit after maintainer approval.                    |
| T3   | The close-out step in its owner skill             | Commit after focused validation and required review. |
| T4   | Evidence and corrections to the step              | Commit after the scenarios are recorded.             |
| T5   | The `AGENTS.md` rule (only with D1 Option A)      | Commit after focused validation and required review. |
| T6   | The four replaced lines (none with D4 Option C)   | Commit after focused validation and required review. |
| T7   | The two updater skills                            | Commit after focused validation and required review. |
| T8   | The `docs/git-hooks.md` note                      | Commit after focused validation and required review. |
| T9   | Links from the other workflows                    | Commit after focused validation and required review. |

Use a Conventional Commit message with a narrow scope and sign every commit with GPG.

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

- 2026-12-03 13:24 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.

## Acceptance Criteria

- [ ] AC1: One document owns the close-out step. Every other skill that ends the use of a branch,
  a worktree or build output links to it and does not repeat its commands.
- [ ] AC2: The step removes a worktree only when all three conditions hold, and it names the
  command that checks each one:
  - its status is clean (`git status --porcelain` prints nothing);
  - no commit is missing from every remote branch (`git rev-list HEAD --not --remotes` prints
    nothing, after a fetch);
  - no process uses it (the command chosen in D7).
- [ ] AC3: When a condition of AC2 fails or cannot be checked, the step keeps the worktree and
  tells the user which condition failed. When the failed condition is the status or the commits,
  and no other process uses the worktree, the step frees only its `target/`. When another process
  uses the worktree, the step does not clean `target/` either: it keeps the build output until
  that process ends, and reports the cleanup as pending. The process that runs the step itself
  (for example an agent whose working directory is the worktree) is not "another process", if it
  started no build that still runs.
- [ ] AC4: The step uses `git worktree remove` without `--force` and never deletes a worktree
  directory with `rm`.
- [ ] AC5: The step says what is lost when a worktree is removed and is not covered by AC2:
  git-ignored files such as `.tmp/` evidence and `storage/`. It tells the user to copy what is
  still needed first.
- [ ] AC6: With D1 Option A, `AGENTS.md` states the principle and links to the step. With D1
  Option B, `AGENTS.md` has no such rule, the skill that owns the step states the principle, and
  the choice is recorded here.
- [ ] AC7: A case-insensitive search for "periodically" in `push-changes`, `run-pre-push-checks`
  and `run-pre-commit-checks` returns nothing, or the maintainer chose D4 Option C and this is
  recorded.
- [ ] AC8: The stale `CARGO_BIN_EXE_*` failure is either reproduced and documented in
  `docs/git-hooks.md`, or recorded as not reproduced and the item dropped.
- [ ] AC9: D1 to D7 are answered in this specification before the first file outside it changes.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout`
  and `-- --skill-descriptions`, because skills change
- Pre-commit checks (`./contrib/dev-tools/git/hooks/pre-commit.sh`)

No automated test is planned, because the change is a documented procedure. If the maintainer
wants the three conditions enforced by a tool, that is a follow-up issue.

### Manual Verification Scenarios

Each scenario uses a scratch worktree created with `git worktree add .tmp/<name> -b <scratch-branch>`
and follows the written step exactly.

| ID  | Scenario                             | Human-oriented command/steps                                                                                         | Expected Result                                                                    | Status | Evidence                                     |
| --- | ------------------------------------ | -------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | All conditions hold                  | Build in the scratch worktree, push its branch to the fork, then follow the step                                     | The worktree is removed with `git worktree remove`; `git worktree list` omits it   | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | Status is not clean                  | Leave one modified tracked file and one untracked file, then follow the step                                         | The worktree stays; only `target/` is freed; the step names the failed condition   | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | A commit is on no remote branch      | Commit in the scratch worktree and do not push, then follow the step                                                 | The worktree stays; only `target/` is freed; `git rev-list HEAD --not --remotes` lists the commit | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | A process uses the worktree          | Keep a shell or a `cargo` process running inside the worktree, then follow the step from another terminal            | The D7 command finds the process; the worktree stays; `target/` is not cleaned while the process runs, and the step reports the cleanup as pending | TODO   | `manual-verification-evidence.md` section V4 |
| M5  | Disk space is freed                  | Run `du -sh target` before and after the step in M2                                                                  | The size after the step is close to zero                                           | TODO   | `manual-verification-evidence.md` section V5 |
| M6  | Stale path after a copy (T1)         | Build, copy the checkout with `cp -a`, run `./contrib/dev-tools/git/hooks/pre-push.sh` in the copy                   | The failure is reproduced and matches the note, or it is recorded as not reproduced | TODO   | `manual-verification-evidence.md` section V6 |

Notes:

- Manual verification is mandatory even when automated checks pass.
- Record the Rust toolchain and the Git version with each result.
- If a scenario fails, record the failure and the diagnosis in the progress log before proceeding.

## Risks and Trade-offs

- **Data loss.** Removing a worktree deletes its git-ignored files. AC2 covers tracked work and
  commits; AC5 covers the rest by telling the user. The step keeps the worktree in any doubt.
- **The check for a running process is not complete.** A process search by path misses a process
  that changed directory. D7 must record what the chosen command does not see.
- **An agent cannot remove the worktree it runs in.** The step must not ask it to. The agent
  frees `target/` and reports that the worktree remains, so the worktree itself still needs a
  person or the application that created it.
- **Rebuild cost.** `cargo clean` in a checkout that is used again costs a full build. D3 limits
  the cleaning to checkouts that are finished.
- **Assumption.** The 555 GB figure comes from one report. The specification assumes the cause
  was `target/` directories left in each finished worktree, as reported. If the maintainer's own tooling
  already removes them, items 1 and 2 may shrink; T2 asks.
- **A rule nobody enforces.** A documented step can still be skipped. Enforcement by a tool is
  left out on purpose and can follow if the step is not enough.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Parent EPIC: #2003
- GitHub issue: #2979
- Related issue named by the GitHub issue: #2714 (the link to the stale-path failure is not
  verified, see T1)
- `docs/research/20261202-agent-bash-command-usage/README.md`, section 6
