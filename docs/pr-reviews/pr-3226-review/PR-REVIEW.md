---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3226 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3226.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7696135117 (retrospective record: the follow-up started on 2026-12-11 at 21:35 UTC, the time of its first commit, without asking first; the maintainer's approval comment was created on 2026-12-14 at 10:52 UTC)

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3226-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3226-f2 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3226-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3226-f4 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3226-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3226-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3226-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3226-f8 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3226-f9 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F10 | review-finding:pr-3226-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3226-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3226-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3226-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3226-f14 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3226-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3226-f16 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3226-f17 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3226-f18 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3226-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3226-f20 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3226-f21 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3226-f22 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3226-f23 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3226-f24 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3226-f25 | da2ce7 | Minor | correctness | RE_RAISE_OF:F24 | FIXED | RESOLVED |
| F26 | review-finding:pr-3226-f26 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - A floor raise is lost when the lockfile does not change

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889098687
- Concern: Step 1b of the `update-dependencies` skill commits a raise locally, and Step 2 then says to exit early when `Cargo.lock` has no changes, so the raise would never be pushed.
- Solution: Step 2 exits early only when the lockfile is unchanged and the floor was not raised. With a raise and no dependency change, the skill sends the raise alone through Step 4, the push and the PR step.
- Current-tree verification: `grep -c 'and Step 1b did not raise the floor' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] deliver an MSRV raise when the lockfile does not change
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889267903

### F2 - The testing workflow lacks the `# adr:` marker for the new ADR

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889098702
- Concern: The job comment names the ADR by timestamp only; workflow-to-ADR links use an `# adr:` comment with the repository path near the `name:` line.
- Solution: `testing.yaml` has a second `# adr:` line with the path of the MSRV policy ADR, below the existing one.
- Current-tree verification: `grep -c '^# adr: docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md' .github/workflows/testing.yaml` prints `1`; `grep -c '^# adr:' .github/workflows/testing.yaml` prints `2`.
- Resolution reference: ci: [#2183] link the MSRV policy ADR from the testing workflow
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889268295

### F3 - AC4 is marked done before the `msrv` job ran on GitHub

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889098721
- Concern: The verification plan requires the `msrv` job to be green on the pull request. The AC4 checkbox was ticked and its row said `DONE` on the evidence of a local check, while the row itself said the GitHub run was pending.
- Solution: The AC4 checkbox is unticked and its row is `TODO`, stating that the job must still pass on the pull request. They change back only with the result of the GitHub run as evidence.
- Current-tree verification: The spec is now in `docs/issues/closed/`, and AC4 changed back as this Solution required, with the hosted run of the `msrv` job as evidence (section V5 of `manual-verification-evidence.md`): `grep -c '^- \[x\] AC4:' docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `1`; `grep -c '^| AC4   | DONE ' docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#2183] reopen AC4 until the msrv job passes on the pull request
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889268835

### F4 - The release can be staged from a local `develop` without the floor raise

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889098734
- Concern: Step 2 of the tracker release process pushes the local `develop`. If the pull request of the raise is merged after the local branch was last updated, the staged release omits it.
- Solution: Step 1 now says to fetch and fast-forward local `develop` after that pull request is merged and before listing the pin changes, and the listing reads local `develop`, the branch Step 2 pushes.
- Current-tree verification: `grep -c 'git merge --ff-only torrust/develop' docs/release-process/tracker.md` prints `1`.
- Resolution reference: docs: [#2183] make the list of MSRV pin changes complete at release time
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889269237

### F5 - `git log -G` skips a pin change made in a merge commit

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889098739
- Concern: A change of `rust-version` made while resolving a merge conflict is not listed by `git log -G`, in the tracker release process and in the package release process.
- Solution: Both commands use `--remerge-diff`. In a throwaway repository with one pin change in a conflict resolution and one in a branch merged with `--no-ff`, plain `-G` listed only the branch commit, `-m` listed four lines (the two merges, one of them twice, and the branch commit), and `--remerge-diff` listed exactly the two commits that changed the pin.
- Current-tree verification: `grep -c -- "--remerge-diff -G" docs/release-process/tracker.md docs/release-process/workspace-packages.md` prints `1` for each file.
- Resolution reference: docs: [#2183] make the list of MSRV pin changes complete at release time
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889269678

### F6 - A raise merged after the listing can be missing from the package changelog

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889098749
- Concern: Another floor raise can be merged between the listing and the merge of the version-bump pull request; the published commit then carries a raise its changelog entry omits.
- Solution: The MSRV Floor section says to repeat the listing against the commit to be published, and to add a missing raise through a pull request and publish the merged commit that carries it.
- Current-tree verification: `grep -c 'with the commit to be published in place of' docs/release-process/workspace-packages.md` prints `1`.
- Resolution reference: docs: [#2183] make the list of MSRV pin changes complete at release time
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889270064

### F7 - The Quick Reference of the skill omits the new steps

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#pullrequestreview-6300433696
- Concern: Finding in the review body ("Outside the diff"): the Quick Reference of the `update-dependencies` skill runs `cargo update` without the recomputation step and without the held list.
- Solution: The Quick Reference names the recomputation step before `cargo update` and runs the held-list command after it.
- Current-tree verification: `sed -n '/^## Quick Reference/,/^## Complete Workflow/p' .claude/skills/update-dependencies/SKILL.md | grep -c -e 'Recompute the MSRV floor' -e 'held-by-msrv'` prints `2`.
- Resolution reference: docs: [#2183] deliver an MSRV raise when the lockfile does not change
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7624091143

### F8 - The ADR repeats the issue reference of its frontmatter

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#pullrequestreview-6300433696
- Concern: Finding in the review body ("Additional findings"): `## References` listed issue #2183, which `semantic-links.related-artifacts` already records; `docs/skills/semantic-skill-link-convention.md` says not to duplicate `related-artifacts` in a body section.
- Solution: The entry is removed from `## References`; the other entries are not in the frontmatter and stay.
- Current-tree verification: `sed -n '/^## References/,$p' docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md | grep -c '2183'` prints `0`.
- Resolution reference: docs(adrs): [#2183] drop the issue reference the ADR frontmatter already holds
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7624091143

### F9 - The pull request does not match the text of the GitHub issue

- PR number: 3226
- Source review ID: 6300433696
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#pullrequestreview-6300433696
- Concern: The review body lists a failed "Linked Issues check"; its explanation is in the reviewer's summary comment (https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7623503117). The description of GitHub issue #2183 still states a one-year window and calls a raise a breaking change, while this pull request implements a three-month window and says a raise is not breaking.
- Solution: No change. The Git-tracked specification is the source of truth (`AGENTS.md`, "Repository records over GitHub"). It was amended to three months by maintainer decision and merged in PR #3218, and it states that a raise is not a semver-breaking change. The issue description predates that amendment; the contributor account cannot edit it, and the maintainer was told that it is out of date.
- Current-tree verification: `grep -c 'at least three months before the day the pin is com' docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md` prints `2`, and `grep -c 'not a semver-breaking change'` on the same file prints `1`; the progress-log entry of 2026-12-11 12:16 UTC in that file records the change of the window.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7624091143
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7624091143

### F10 - The audit record cited by the progress log is not at the reviewed head

- PR number: 3226
- Source review ID: 6301186936
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889665450
- Concern: Every thread was answered and resolved, but the head the reviewer read had no `docs/pr-reviews/pr-3226-review/PR-REVIEW.md`, which the progress log of the specification cites.
- Solution: The record is pushed with the rows F1 to F9. It was written before the first reply and committed locally after the replies, but the commit was held back for a later push; it should have been pushed at once.
- Current-tree verification: `git ls-tree -r --name-only HEAD -- docs/pr-reviews/pr-3226-review/` prints `docs/pr-reviews/pr-3226-review/PR-REVIEW.md`.
- Resolution reference: docs(pr-reviews): [#2183] record review round 1 of PR 3226
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889732237

### F11 - The Quick Reference does not name the raise-alone path

- PR number: 3226
- Source review ID: 6301186936
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889665459
- Concern: After the early-exit line, the Quick Reference still runs `git add Cargo.lock` and the dependency commit, which has nothing to commit when only the floor was raised.
- Solution: The Quick Reference says, for an unchanged lockfile with a raised floor, to skip the dependency commit, push the raise and use the title `chore: raise the MSRV from <old> to <new>`.
- Current-tree verification: `grep -c 'skip the dependency' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] name the raise-alone path in the Quick Reference of update-dependencies
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889732770

### F12 - The MSRV sentence of the dev-environment skill carries a date

- PR number: 3226
- Source review ID: 6301186936
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889665476
- Concern: The sentence said `since 2026-12-11`; the recomputation step asks only for the number to be updated, so the next raise would leave the date behind.
- Solution: The date is removed; the sentence keeps the number.
- Current-tree verification: `grep -c 'since 2026-12-11' .claude/skills/setup-dev-environment/SKILL.md` prints `0`.
- Resolution reference: docs: [#2183] drop the date from the MSRV sentence of the dev-environment skill
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889733319

### F13 - The description's file list omits `project-words.txt`

- PR number: 3226
- Source review ID: 6301186936
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#pullrequestreview-6301186936
- Concern: Finding in the review body, with no thread.
- Solution: The description was edited through the REST API: it lists `project-words.txt` and the audit record, and summarizes what the reviews changed.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3226 --jq .body | grep -c 'project-words.txt'` prints `1`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7625126407
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7625126407

### F14 - The Quick Reference stops before the held-list command

- PR number: 3226
- Source review ID: 6301479836
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889891213
- Concern: When neither the lockfile nor the floor changed, the Quick Reference stopped before the held-list command, so the pass could omit the versions the floor blocks.
- Solution: The held-list command runs before the stop. The Quick Reference and Step 2 say to report the list in the result of the pass when no pull request is opened.
- Current-tree verification: `grep -c 'report the held list in the result of the pass' .claude/skills/update-dependencies/SKILL.md` prints `1` (Step 2), and `grep -c 'held list in the result of the pass and stop here' .claude/skills/update-dependencies/SKILL.md` prints `1` (the Quick Reference, where the sentence wraps).
- Resolution reference: docs: [#2183] report the held list of update-dependencies in every outcome
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889951588

### F15 - The held list is stale after a deferral

- PR number: 3226
- Source review ID: 6301479836
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889891228
- Concern: A deferral in Step 3 changes the lockfile after the held list of Step 2 was captured, so the pull request would report the earlier state.
- Solution: Step 3 says to run the held-list command again after a deferral or rework, to report that output, and to say which entries are deferrals.
- Current-tree verification: `grep -c 'run the held-list command of Step 2 again' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] report the held list of update-dependencies in every outcome
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889951998

### F16 - The package listing can read a stale `torrust/develop`

- PR number: 3226
- Source review ID: 6301479836
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889891240
- Concern: Without a fetch, the listing misses a raise already merged upstream.
- Solution: `git fetch torrust` precedes the listing command.
- Current-tree verification: `grep -c '^git fetch torrust$' docs/release-process/workspace-packages.md` prints `1`.
- Resolution reference: docs: [#2183] fetch before listing pin changes and recheck each commit to be published
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889952445

### F17 - The commit of a correction pull request is not rechecked

- PR number: 3226
- Source review ID: 6301479836
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889891247
- Concern: Another raise can merge while the changelog correction is open; its merged commit would then carry a raise the changelog omits.
- Solution: The merged commit of a correction is checked with the same command, and only a commit whose listing matches its changelog entry is published.
- Current-tree verification: `grep -c 'run the command against it too' docs/release-process/workspace-packages.md` prints `1`.
- Resolution reference: docs: [#2183] fetch before listing pin changes and recheck each commit to be published
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4889952918

### F18 - A verification command of this record reads a ref only the author's clone has

- PR number: 3226
- Source review ID: 6302336547
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890581854
- Concern: The verification of F10 read `josecelano-bot/2183-adopt-calendar-msrv-policy`, a remote-tracking name that exists only in the clone that wrote it.
- Solution: The command reads `HEAD`, so it runs on any checkout of the branch.
- Current-tree verification: Read in this file: the "Current-tree verification" line of F10 runs `git ls-tree` on `HEAD`. A `grep` for the old ref name would match this entry's own Concern, so no count is given.
- Resolution reference: docs(pr-reviews): [#2183] make the F10 verification command of the PR 3226 audit run on any checkout
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890647593

### F19 - The description overstates the task review and its list of review changes stops early

- PR number: 3226
- Source review ID: 6302336547
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#pullrequestreview-6302336547
- Concern: Finding in the review body, with no thread: the description said the task review passed all acceptance criteria while AC4 waits on the hosted `msrv` run, and its list of review changes did not include the later threads.
- Solution: The description was edited through the REST API. It says the task review ran before the pull request was opened, on local evidence, and that AC4 is open until the `msrv` job passes on the pull request. Its list of review changes includes the held list, the fetch, the recheck of a correction and the removed date.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3226 --jq .body | grep -c 'passed all acceptance criteria'` prints `0`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7627259140
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7627259140

### F20 - A failed held-list command passes through `tee`

- PR number: 3226
- Source review ID: 6302563465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890768105
- Concern: If Cargo fails, for example because the registry is unreachable, `tee` still succeeds and the error text would be reported as the held list.
- Solution: The Quick Reference and Step 2 set `pipefail` before the command and say to stop when it fails.
- Current-tree verification: `grep -c '^  set -eo pipefail$' .claude/skills/update-dependencies/SKILL.md` prints `3`: the options are now set inside a subshell in each block, the held-list block of Step 2 included.
- Resolution reference: docs: [#2183] stop on a failed held-list command and list manifest-pinned deferrals; docs: [#2183] make the update-dependencies blocks stop on failure and describe a raise-only PR; docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890855231

### F21 - What a raise involves is recorded only in the skill

- PR number: 3226
- Source review ID: 6302563465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890768123
- Concern: The Clippy step and the documents that repeat the number were only in the `update-dependencies` skill; ADR `20260821172000` says a skill must not be the sole record of a workflow or validation requirement.
- Solution: The Enforcement section of the MSRV policy ADR records them, and the skill step points to that section.
- Current-tree verification: `grep -c 'A raise is more than the manifest edit' docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md` prints `1`.
- Resolution reference: docs(adrs): [#2183] record in the ADR what a raise of the pin involves
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890855661

### F22 - A manifest-pinned deferral is invisible in the held list

- PR number: 3226
- Source review ID: 6302563465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890768139
- Concern: Step 3 asks for a manifest pin to defer a breaking release durably; that pin removes the release from the dry run, so the output cannot show it as a deferral.
- Solution: Step 3 says to list every deferral by crate and deferred version in the PR description.
- Current-tree verification: `grep -c 'list every deferral by crate and deferred' .claude/skills/update-dependencies/SKILL.md` prints `1`.
- Resolution reference: docs: [#2183] stop on a failed held-list command and list manifest-pinned deferrals
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890856084

### F23 - The changelog check blocks a package without a changelog

- PR number: 3226
- Source review ID: 6302563465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890768150
- Concern: The gate said to publish only a commit whose listing matches its changelog entry, while a changelog is optional for a package.
- Solution: The check applies only to a package that keeps a changelog.
- Current-tree verification: `grep -c 'applies only to a package that keeps a changelog' docs/release-process/workspace-packages.md` prints `1`.
- Resolution reference: docs: [#2183] limit the changelog check of a package release to packages with a changelog
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4890856531

### F24 - A failed first `cargo update` passes through `tee`

- PR number: 3226
- Source review ID: 6302849069
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4891003713
- Concern: The held-list command had `pipefail`, but the first `cargo update` of the Quick Reference and of Step 2 did not. If it fails and the registry recovers before the dry run, `tee` hides the failure and the dry run on the stale lockfile lists ordinary updates as held by the MSRV floor.
- Solution: In the Quick Reference and in Step 2 the update now runs in a subshell that first sets `set -eo pipefail`, so a failed update stops the block and a stale lockfile never reaches the dry run; the held-list block sets the same options itself. The first commit of the follow-up set `set -o pipefail` before the update; two later commits of the same pull request, after reviews on it, added `-e` and moved the commands into subshells. The fix is in pull request https://github.com/torrust/torrust-tracker/pull/3249, because the review arrived after the fifth round of fixes and the maintainer ACKed the head with the thread open (https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7632031144).
- Current-tree verification: In `.claude/skills/update-dependencies/SKILL.md`, `awk '/^  set -eo pipefail$/{p=NR} /^  cargo update 2>&1 \| tee "\$UPDATE_OUTPUT"/{print p, NR}'` prints two pairs, one for the Quick Reference and one for Step 2, in which the first number is smaller than the second: in each block the options are set before the update.
- Resolution reference: docs: [#2183] stop the update-dependencies workflow when the first cargo update fails; docs: [#2183] make the update-dependencies blocks stop on failure and describe a raise-only PR; docs: [#2183] run the update-dependencies commands in a subshell with their own prerequisites
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3249
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4894378410

### F25 - The same point, raised by the second reviewer

- PR number: 3226
- Source review ID: 6303064659
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4891174472
- Concern: `pipefail` is set after the first `cargo update` pipeline, so a failed update leaves `Cargo.lock` unchanged, the no-change exit applies, and the dry run on the stale lockfile lists every compatible update as held by the floor.
- Solution: As for F24; the reviewer also asked to set it before the update of Step 2 and to stop when the update fails, which the same change does.
- Current-tree verification: As for F24.
- Resolution reference: docs: [#2183] stop the update-dependencies workflow when the first cargo update fails
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3249
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#discussion_r4894378738

### F26 - An automated thread opened after the last commit has no reply or row

- PR number: 3226
- Source review ID: 6303064659
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3226#pullrequestreview-6303064659
- Concern: Finding in the review body, with no thread: the CodeRabbit thread of F24 opened after the head's last commit and had no reply or row in this record.
- Solution: F24 and F25 are recorded here and both threads are answered and resolved.
- Current-tree verification: `grep -c '^| F2[456] ' docs/pr-reviews/pr-3226-review/PR-REVIEW.md` prints `3`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7636021188
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7636021188

## Processing Log

- 2026-12-11 14:45 UTC - Started audit. Review 6300299109 (`claude[bot]`, `COMMENTED`) has no inline comment, and its body only says that automated review is disabled for a pull request from a fork; it holds no request and no row. Review 6300433696 (`coderabbitai[bot]`, `COMMENTED`) has six inline findings and two more in its body; recorded as F1 to F8. Its body also lists a failed "Linked Issues check", explained in the reviewer's summary comment; recorded as F9. Pushed five fix commits in one push, then replied on the six threads and posted one conversation comment for F7 to F9 (14:45 UTC, GitHub `created_at`). A GraphQL refresh after the replies showed all six threads resolved; this account did not resolve them.
- 2026-12-11 15:20 UTC - Round 2. Review 6301186936 (`da2ce7`, `COMMENTED`) has three inline findings and one more in its body; recorded as F10 to F13. Its other body items are checks with no request. F10 is about this record: it was written to disk before the first reply of round 1 and committed locally after those replies, but not pushed until this round, so the head the reviewer read cited a file it did not have. Pushed two fix commits and the round 1 record commit in one push, edited the description, then replied on the three threads and posted one conversation comment for F13.
- 2026-12-11 15:36 UTC - Round 3. Review 6301479836 (`coderabbitai[bot]`, `COMMENTED`, on the head of round 2) has four inline findings and no finding in its body; recorded as F14 to F17. Pushed two fix commits in one push, replied on the four threads, and pushed this record in a push of its own right after the replies.
- 2026-12-11 15:39 UTC - Correction to the F14 entry: its verification said the first `grep` prints `2`; it prints `1`, because the sentence wraps in the Quick Reference. The entry now gives one command for each place.
- 2026-12-11 16:30 UTC - Round 4. Review 6302336547 (`da2ce7`, `APPROVED`, on the head of round 3) has one inline finding and one more in its body, both Nits it calls non-blocking; recorded as F18 and F19. Its other body items are checks with no request. Pushed the one-line fix of this record, edited the description, replied on the thread, posted one conversation comment for F19, and pushed these rows in a push of their own. The reviewer's `ACK` comment names the head of round 3; the two pushes of this round moved the head after it.
- 2026-12-11 16:47 UTC - Round 5. Review 6302563465 (`coderabbitai[bot]`, `COMMENTED`, on the head of round 4) has four inline findings and no finding in its body; recorded as F20 to F23. Pushed three fix commits in one push, replied on the four threads, and pushed this record in a push of its own. This is the fifth round of review fixes; the review loop stops here and a further round is the contributor's decision.
- 2026-12-11 21:50 UTC - Close-out. After the merge of this pull request, the two threads left open at the merge (CodeRabbit review 6302849069 and `da2ce7` review 6303064659, both about `pipefail` before the first `cargo update`) and the body finding of review 6303064659 are recorded as F24 to F26. The maintainer had ACKed the head with those threads open, and five rounds of fixes had been used, so the fix went into the close-out pull request https://github.com/torrust/torrust-tracker/pull/3249. The replies were posted on the merged pull request after the push of that branch (GitHub `created_at` of the first reply), the two threads were resolved by this account, and the review body finding was answered in a conversation comment (21:50 UTC).
- 2026-12-14 09:53 UTC - Correction, after review 6307907231 on the follow-up pull request https://github.com/torrust/torrust-tracker/pull/3249: four current-tree checks of this record no longer held at the head of that pull request. F24 counted an unindented `set -o pipefail` line that later commits moved into subshells (F25 refers to it), the held-list finding counted the same line, and two checks read the spec at its old `open/` path. Each now gives a check that holds, and F24's Solution and Resolution reference describe the fix as it stands. The F24 and F25 threads were resolved before the follow-up merged, while the skill asks for that after it merges; the fix and this record reach `develop` in the same merge.
- 2026-12-14 10:52 UTC - Post-merge approval. The follow-up in https://github.com/torrust/torrust-tracker/pull/3249 started without the maintainer's approval, which the skill asks for before any change. After review 6307907231 pointed this out, the maintainer approved it in a durable comment (https://github.com/torrust/torrust-tracker/pull/3226#issuecomment-7696135117, GitHub `created_at` 2026-12-14 10:52 UTC), now in the Ownership section with the time the follow-up started.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
