# PR #3149 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3149.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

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

Rows F1 to F3 come from the first CodeRabbit review (the replies to them were posted before this record existed), F4 to F7 from the later CodeRabbit comments, and F8 to F22 from the review of `da2ce7` (review 6166654854), and F23 to F29 from his review 6175479598. The review of `claude[bot]` (6156290192) only says that automated review is disabled for a fork pull request and contains no request, so, as `process-pr-review` says, it has no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3149-f1 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3149-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3149-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3149-f4 | coderabbitai[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3149-f5 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3149-f6 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3149-f7 | coderabbitai[bot] | Minor (inferred) | documentation | RE_RAISE_OF:F6 | FIXED | RESOLVED |
| F8 | review-finding:pr-3149-f8 | da2ce7 | Minor | documentation | RE_RAISE_OF:F6 | FIXED | RESOLVED |
| F9 | review-finding:pr-3149-f9 | da2ce7 | Minor | documentation | RE_RAISE_OF:F5 | FIXED | RESOLVED |
| F10 | review-finding:pr-3149-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3149-f11 | da2ce7 | Minor | correctness | RE_RAISE_OF:F4 | FIXED | RESOLVED |
| F12 | review-finding:pr-3149-f12 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3149-f13 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3149-f14 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3149-f15 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3149-f16 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3149-f17 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3149-f18 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3149-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3149-f20 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3149-f21 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3149-f22 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3149-f23 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3149-f24 | da2ce7 | Minor | correctness | RE_RAISE_OF:F17 | FIXED | RESOLVED |
| F25 | review-finding:pr-3149-f25 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3149-f26 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3149-f27 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3149-f28 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3149-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Add the spec links to the GitHub issues

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091681
- Concern: The goal says each GitHub issue points to its spec, but the plan forbade editing the issues and no step added the link.
- Solution: Added a step: after a batch's spec merges, the session posts one `Spec:` comment per issue, if the maintainer approves (Open Question 6); AC6 verifies it.
- Current-tree verification: Read the Delivery Strategy and AC6 of the EPIC at the head: the step and the criterion are there.
- Resolution reference: docs(issues): address review round 1 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774171515

### F2 - Spec-only batches still need manual verification or a documented exception

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091705
- Concern: The draft dropped the template's manual verification for these batches with the reason that no code changes.
- Solution: Defined a manual verification scenario per batch and claimed no exception; added AC6 and its verification row.
- Current-tree verification: Read the Delivery Strategy: the scenarios are defined, no exception is claimed.
- Resolution reference: docs(issues): address review round 1 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774172278

### F3 - Exclude the work assigned to EPIC #1347 from the exit check

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091720
- Concern: The exit check could not pass while #2986 or #3095 stay open without a spec.
- Solution: The Phase 2 exit criterion and AC1 exempt both issues.
- Current-tree verification: Read Phase 2 and AC1 of the EPIC: both exempt #2986 and #3095.
- Resolution reference: docs(issues): address review round 1 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774173058

### F4 - The scenario cannot use the issue comment if Open Question 6 chooses another way

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091705
- Concern: The verification scenario opens each spec from an issue comment that Open Question 6 may reject. (raised in CodeRabbit's reply 4774372353 on this thread; the validator keys a thread by its first comment, so the first comment is cited as source)
- Solution: Split the manual verification into two scenarios: the first runs on the PR branch by path, the second runs only if Open Question 6 is approved and follows the approved way.
- Current-tree verification: Read the Delivery Strategy of the EPIC at the head: two numbered scenarios, the second conditional.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788778745

### F5 - The verification plan must include the issue-local manual-verification-evidence.md

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091705
- Concern: `create-issue` requires the commands and output in `manual-verification-evidence.md`; the draft named only the progress log. (raised in CodeRabbit's reply 4774372353 on this thread; the validator keys a thread by its first comment, so the first comment is cited as source)
- Solution: The plan now records commands and output in the issue-local `manual-verification-evidence.md` of each batch sub-issue.
- Current-tree verification: Read the Delivery Strategy and AC6 of the EPIC: the evidence file is named.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788778745

### F6 - The review audit record and its validator were not run

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091681
- Concern: The reviewer would not mark the finding addressed because the PR has no review audit record validated by the repository's script. (raised in CodeRabbit's reply 4774374327 on this thread; the validator keys a thread by its first comment, so the first comment is cited as source)
- Solution: Created this record from the template with a late-start entry and ran `validate-audit-record.py` before resolving.
- Current-tree verification: Listed `docs/pr-reviews/pr-3149-review/PR-REVIEW.md` at the head and ran the validator (exit code in the Processing Log).
- Resolution reference: docs(pr-reviews): record the review of PR 3149
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788778212

### F7 - The review audit record and its validator were not run (re-raise)

- PR number: 3149
- Source review ID: 6156596095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4774091720
- Concern: The same request on the thread about #2986 and #3095: no thread resolution without the validated record. (raised in CodeRabbit's reply 4774510607 on this thread; the validator keys a thread by its first comment, so the first comment is cited as source)
- Solution: Same fix as F6.
- Current-tree verification: See F6.
- Resolution reference: docs(pr-reviews): record the review of PR 3149
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788779940

### F8 - Review replies are posted and resolved, but the head carries no review audit record

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301485
- Concern: Three threads were answered and resolved before any `PR-REVIEW.md` existed; the record must log the late start and give the two requests of comment 4774372353 their own rows.
- Solution: Created the record, logged the late start, and gave the two requests of comment 4774372353 rows F4 and F5.
- Current-tree verification: Listed the record at the head; the Processing Log has the late-start entry.
- Resolution reference: docs(pr-reviews): record the review of PR 3149
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788784806

### F9 - The manual verification plan omits the issue-local evidence file

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301503
- Concern: Point 1 of the comment: `create-issue` wants commands and output in an issue-local `manual-verification-evidence.md`.
- Solution: Same fix as F5.
- Current-tree verification: See F5.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788782670

### F10 - The template checkpoint for manual verification is missing

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301503
- Concern: Point 2: the checkpoint 'For each implemented subissue: manual verification completed and recorded' is absent between the automatic checks and the acceptance review.
- Solution: Added the checkpoint.
- Current-tree verification: Read the Workflow Checkpoints of the EPIC: the line sits before the acceptance-criteria line.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788782670

### F11 - The scenario depends on an undecided question and the later change that carries the result is not named

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301503
- Concern: Point 3: the scenario runs after the merge from an issue comment that Open Question 6 may reject, and no later change carries the result.
- Solution: Scenario 1 runs on the branch before the merge; scenario 2 is conditional and its result is recorded in the batch's close-out pull request.
- Current-tree verification: Read the Delivery Strategy of the EPIC: both points are stated.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788782670

### F12 - `status: proposed` is not an allowed frontmatter value

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301513
- Concern: The validator accepts only `draft`, `planned`, `in-progress`, `blocked`, `in-review` and `done`.
- Solution: Open Question 4 now recommends `status: planned`.
- Current-tree verification: Read `STATUS_VALUES` in `contrib/dev-tools/checks/frontmatter-validator/src/profile.rs` and grepped the EPIC for `proposed`: none left.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788777091

### F13 - Batch 1 no longer matches the CLI output contract EPIC on develop

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301520
- Concern: On develop, EPIC #2758 has rows 14 (#3122) and 15 (#3125) and keeps #3124 outside the EPIC; "rows 14 to 16" would duplicate rows.
- Solution: Batch 1 is now #3124 only, with no EPIC row; the scope, Open Question 3, Phase 1 and AC4 no longer name #2758; #3122 and #3125 are written by their issue sessions.
- Current-tree verification: Read the Subissues table of EPIC #2758 on `torrust/develop` (`git show`): rows 14 and 15 exist, line 120 keeps #3124 outside.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788779336

### F14 - Issue #3137 already has a spec on develop

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301536
- Concern: The merge of #3141 added the #3137 spec, so Batch 3 would write a second one.
- Solution: Removed #3137 from Batch 3 and its sub-issue title; added that each batch session rechecks its list against develop when it starts.
- Current-tree verification: Listed `docs/issues/open/` on `torrust/develop`: `3137-do-not-block-on-workflow-run-approval` exists.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788784315

### F15 - EPIC #1347 does not take #2986 and #3095

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301542
- Concern: The EPIC #1347 spec does not name them, so the exemption left them without an owner.
- Solution: The EPIC now records where they are handled: the progress log entry of 2026-12-02 18:04 UTC of EPIC #1347 lists both as open follow-ups handled outside that EPIC, and the #1347 coordinator session owns their specs. The GitHub parent links cannot be read from the repository.
- Current-tree verification: Grepped `torrust/develop`'s EPIC #1347 for 2986 and 3095: the progress log entry lists both.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788783817

### F16 - The sub-issue process of the coordinator model is not defined in the repository

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301554
- Concern: Nothing in the repository defines it, and the root AGENTS.md says to stop when a process is undocumented.
- Solution: The Delivery Strategy now names `create-issue` for the specs and `open-pull-request` for the pull request.
- Current-tree verification: Grepped the EPIC for `coordinator model`: none left.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788781715

### F17 - The plan changes a documented policy but does not update it

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301557
- Concern: `docs/issues/open/README.md` says not every open issue has a spec; the goal contradicts it, and no scope item updates it.
- Solution: Added a scope item and a Phase 2 exit criterion to update the README in the close-out of the EPIC.
- Current-tree verification: Read the README note and the EPIC Scope.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788782138

### F18 - The PR description counts six open questions, the head has seven

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301563
- Concern: The merge tool copies the description into the merge commit.
- Solution: Edited the PR description: seven questions, with the spec-link question named.
- Current-tree verification: Read the description with `gh-bot pr view` after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3149#issuecomment-7386701659
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788783193

### F19 - The exit criterion of Phase 1 omits EPIC #2278

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301572
- Concern: Batch 2 contains #2982, whose parent is #2278.
- Solution: Phase 1 now names #2003 and #2278.
- Current-tree verification: Read Phase 1 of the EPIC.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788781249

### F20 - "The rest of Batch 6" is empty and #1166 is not only a discussion

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301581
- Concern: The question skipped five of the seven issues and named two, leaving none; EPIC #2387 and EPIC #2993 treat #1166 as the owner of log levels.
- Solution: Open Question 4 now skips #163, #977, #73 and #1651 and keeps #1166, #317 and #1448 as specs.
- Current-tree verification: Read Open Question 4; grepped `docs/issues` for #1166: the #2387 and #2993 specs cite it.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788780635

### F21 - Say which link form the comment uses

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301594
- Concern: A link to `docs/issues/open/...` on develop breaks when the spec moves to closed.
- Solution: Open Question 6 now says the link is a permalink to the merge commit.
- Current-tree verification: Read Open Question 6.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788785305

### F22 - Name a limit for the issue listing

- PR number: 3149
- Source review ID: 6166654854
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4782301604
- Concern: `gh issue list` returns 30 issues by default and the plan counted 45.
- Solution: AC1 evidence now writes the exact command with `--limit 1000`.
- Current-tree verification: Read the AC1 verification row.
- Resolution reference: docs(issues): address review round 2 on the sync EPIC spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4788777604

### F23 - The cited log says EPIC #1347 does not handle #2986 and #3095

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090439
- Concern: The EPIC #1347 log entry says both were handled outside that EPIC, so the claim that its coordinator owns their specs has no support, and the exemption would let both end without a spec.
- Solution: The maintainer decided on 2026-12-08 that no owner is set in this sync; #2986 and #3095 are written in Batch 2 like the others, and the exemption and the owner claim are gone from the EPIC.
- Current-tree verification: Grepped the EPIC for `handled outside` and `owns their specs`: none left; Batch 2 lists #2986 and #3095.
- Resolution reference: docs(issues): rewrite the sync EPIC for the maintainer decisions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846341403

### F24 - The README exit criterion passes without any edit

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090462
- Concern: The criterion quoted a sentence the README never had, and no acceptance criterion checked the update.
- Solution: The README note is replaced in this pull request with the two legacy-issue rules, the criterion is removed from the exit criteria, and AC6 checks the wording in the skill and the README.
- Current-tree verification: Read the Notes of `docs/issues/open/README.md` and the new Legacy Issues section of the skill at the head.
- Resolution reference: docs(issues): rewrite the sync EPIC for the maintainer decisions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846341948

### F25 - AC1 and the Phase 2 check also wait on EPIC #2758

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090473
- Concern: #3122 and #3125 are not exempt, but their specs come from the issue sessions of EPIC #2758, so the checks cannot pass until then.
- Solution: The scope, AC1 and the Phase 2 exit criterion state that #3122 and #3125 are written by EPIC #2758 and are checked again when their specs exist.
- Current-tree verification: Read Scope, AC1 and Phase 2 of the EPIC.
- Resolution reference: docs(issues): rewrite the sync EPIC for the maintainer decisions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846342568

### F26 - Batch 1 no longer touches an EPIC table

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090485
- Concern: Only the #2003 children batches edit EPIC tables.
- Solution: The Delivery Strategy says that batches 3 and 4 edit the EPIC #2003 table and must not run at the same time; batch 1 is the closing batch.
- Current-tree verification: Read the Delivery Strategy of the EPIC.
- Resolution reference: docs(issues): rewrite the sync EPIC for the maintainer decisions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846343096

### F27 - EPIC #2993 does not treat #1166 as an owner

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090499
- Concern: Only EPIC #2387 treats #1166 as the owner of request-handling log levels.
- Solution: The sentence about #1166 went with the rewrite; #1166 is a copied spec in Batch 7 and the EPIC makes no claim about other EPICs.
- Current-tree verification: Grepped the EPIC for `2993`: none left.
- Resolution reference: docs(issues): rewrite the sync EPIC for the maintainer decisions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846343597

### F28 - The reason given for leaving one review without a row

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090521
- Concern: The skill's reason is that a review with no request gets no row, not who the author is.
- Solution: The Findings introduction of this record now gives the skill's reason: review 6156290192 only says that automated review is disabled for a fork and contains no request.
- Current-tree verification: Read the Findings introduction of this record at the head.
- Resolution reference: docs(pr-reviews): record review round 3 of PR 3149
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846344095

### F29 - Three replies reported the validator result before it ran

- PR number: 3149
- Source review ID: 6175479598
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4789090536
- Concern: Replies 4788778212, 4788779940 and 4788784806 (17:33:50 to 17:34:20 UTC) pointed to a validator result in the Processing Log that existed only from the later commit, and the log disclosed only the early comment on the description.
- Solution: Added a log entry that discloses the three replies; swept the other replies of round 2.
- Current-tree verification: Listed the replies of round 2 with their creation times: the replies to F4, F5 and F12 to F22 point to commits and EPIC text that existed at the head they were posted on.
- Resolution reference: docs(pr-reviews): record review round 3 of PR 3149
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3149#discussion_r4846344622

## Processing Log

- 2026-12-03 17:30 UTC - Started audit, late: the first review round (CodeRabbit, 2026-12-02 18:34 UTC) was answered and resolved on 2026-12-02 18:40 UTC before this record existed, and the review of `da2ce7` (2026-12-03 09:07 UTC) was read at 17:25 UTC because the review poller was not running.
- 2026-12-03 17:34 UTC - Round 2: fixes pushed (`docs(issues): address review round 2 on the sync EPIC spec`, `docs(pr-reviews): record the review of PR 3149`), the description corrected through the REST API (`gh pr edit` failed with a missing GraphQL scope; the conversation comment about F18 was posted a minute before the edit finished), replies posted on the 16 threads, reply URLs recorded in this entry's commit.
- 2026-12-03 17:35 UTC - `validate-audit-record.py --pr-number 3149 --base torrust/develop` (run with the bot token) printed status ok, 22 rows, 0 failures.
- 2026-12-08 17:33 UTC - Round 3 started: review 6175479598 of `da2ce7` (submitted 2026-12-03 17:58 UTC, with an approval) was read on 2026-12-08 after the maintainer asked, because no poller was running between the two dates; the findings are F23 to F29.
- 2026-12-08 17:33 UTC - Disclosure for F29: replies 4788778212, 4788779940 and 4788784806 (2026-12-03 17:33:50 to 17:34:20 UTC) pointed to the validator result in the Processing Log before it existed; the entry of 17:35 UTC and the commit `docs(pr-reviews): record the reply URLs and the validation of PR 3149` came after them. The sweep of the other replies of round 2 found no other reply that cited text or a commit that did not exist yet at its time.
- 2026-12-08 19:19 UTC - Round 3: fixes pushed (`docs(issues): rewrite the sync EPIC for the maintainer decisions`, `docs(pr-reviews): record review round 3 of PR 3149`), replies posted on the 7 threads, `validate-audit-record.py --pr-number 3149 --base torrust/develop` (run with the bot token) printed status ok, 29 rows, 0 failures.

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
