---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- cspell:ignore subshell -->

# PR #3130 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3130.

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

Six inline findings came from review 6141655949, five from reviews 6141803012 and 6142161977, one from review 6142539704, and one from review 6142848753. Every reply URL is recorded. Eleven threads are resolved; two candidate follow-ups remain open.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3130-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3130-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3130-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3130-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3130-f5 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3130-f6 | coderabbitai[bot] | Major | correctness | ORIGINAL | FOLLOW_UP | OPEN |
| F7 | review-finding:pr-3130-f7 | Copilot | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3130-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3130-f9 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3130-f10 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3130-f11 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3130-f12 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3130-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FOLLOW_UP | OPEN |

## Finding Details

### F1 - Search both draft path forms

- PR number: 3130
- Source review ID: 6141655949
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762173660
- Concern: The post-move search named only unprefixed draft paths, so references to a subissue's parent-prefixed draft path could remain; issue-local markers need to keep their key.
- Solution: Name both draft path forms in the search and state the existing marker distinction between affected artifacts and issue-local documents.
- Current-tree verification: `create-issue/SKILL.md` names both move forms; `semantic-skill-link-convention.md` requires an `issue:` marker outside the issue folder and retains `issue-spec` inside it.
- Resolution reference: docs(skills): [#3073] search both draft path forms when opening issues
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762542027

### F2 - Stop the scan after a failed fetch

- PR number: 3130
- Source review ID: 6141655949
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762173693
- Concern: The commit-id scan could continue using a stale upstream `develop` ref after a failed fetch.
- Solution: Exit the snippet immediately if the fetch fails.
- Current-tree verification: The scan's fetch command now ends with `|| exit 1`, before the diff and token scan.
- Resolution reference: docs(skills): [#3073] stop the commit-id scan when fetch fails
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762542347

### F3 - Describe the effective nursery lint level

- PR number: 3130
- Source review ID: 6141655949
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762173699
- Concern: The guide says `nursery` warns without explaining that the higher-priority denied `warnings` group makes its diagnostics errors.
- Solution: State both the configured `warn` level and the effective error behavior in the lint guide.
- Current-tree verification: `Cargo.toml` sets `nursery` to `warn` at priority -2 and `warnings` to `deny` at priority -1; the guide now names both.
- Resolution reference: docs(skills): [#3073] clarify the effective nursery lint level
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762542692

### F4 - Make policy application conditional

- PR number: 3130
- Source review ID: 6141655949
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762173705
- Concern: The workflow note allowed an action update without a policy update, but step 5 still required administrator application of a revised list.
- Solution: Request administrator application and confirmation only when the policy changes; record when existing policy already permits the updated references.
- Current-tree verification: The workflow skill's step 5 now conditions both pattern addition and administrator application on a needed policy change.
- Resolution reference: docs(skills): [#3073] condition workflow policy updates on need
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762543084

### F5 - Keep browser navigation outstanding

- PR number: 3130
- Source review ID: 6141655949
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762173713
- Concern: M3 was marked done after an API observation that did not follow links in a browser; its page list omitted the two changed issue-local files.
- Solution: Preserve the API result, mark M3 in progress pending browser navigation, add both issue-local files to the page list, and re-anchor the link moved by the create-issue edit.
- Current-tree verification: The published observation covered thirty rendered row-file pages and 37 link occurrences through the forge API; the issue specification's rendered link predates this branch, and the evidence file's apparent link is inside a code span. At the current branch tip, all 37 source lines contain their listed destinations.
- Resolution reference: docs(issues): [#3073] keep browser link verification open; docs(issues): [#3073] re-anchor the link list after draft-path wording
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762543384

### F6 - Allow findings without a submitted-review ID

- PR number: 3130
- Source review ID: 6141655949
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762173716
- Concern: An actionable pull-request conversation comment has no submitted-review ID, while the audit template requires one.
- Solution: Filed as [issue #3157](https://github.com/torrust/torrust-tracker/issues/3157). A sentinel in the template alone would not work: the audit validator accepts only discussion and review URLs and checks the submitted-review ID, so a truthful fix requires validator code outside this issue's text-only scope.
- Current-tree verification: The template requires `Source review ID`; `validate-audit-record.py` rejects a source URL that is neither a discussion nor a review URL. This inline finding has review ID 6141655949 and can be recorded normally.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762543714
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762543714

### F7 - List native tracker fixture files

- PR number: 3130
- Source review ID: 6141803012
- Reviewer finding ID: F1
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762285428
- Concern: The `tests/AGENTS.md` structure tree omitted six tracked files under `common/native_tracker/` despite the specification's complete-inventory rule.
- Solution: Expand that directory entry to list all six modules.
- Current-tree verification: `git ls-files tests/common/native_tracker` names six files, and the tree now names each one; the original thread is outdated but the omission remained in the current text.
- Resolution reference: docs(tests): [#3073] list native tracker fixture files
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762878502

### F8 - Fetch into the comparison ref

- PR number: 3130
- Source review ID: 6142161977
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762584770
- Concern: A remote fetch mapping can omit `develop`, leaving the comparison ref stale after a successful fetch.
- Solution: Give the fetch an explicit destination for the remote-tracking ref the scan reads, while retaining `UPSTREAM_REMOTE=torrust`.
- Current-tree verification: The snippet fetches `refs/heads/develop` into `refs/remotes/$UPSTREAM_REMOTE/develop` and the scan reads `$UPSTREAM_REMOTE/develop`; Decision 4 and AC5 still keep the upstream line.
- Resolution reference: docs(skills): [#3073] fetch develop into the ref the scan reads
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762878934

### F9 - Check actions against the complete organization policy

- PR number: 3130
- Source review ID: 6142161977
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762584776
- Concern: The workflow instruction required every third-party action to match the allowlist even when broader organization policy permits it.
- Solution: Check references against the full policy, including verified-creator settings, and add patterns only when the policy requires them.
- Current-tree verification: The same workflow paragraph already recognized broader policy; its comparison sentence now agrees with that rule.
- Resolution reference: docs(skills): [#3073] check workflow actions against full policy
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762879327

### F10 - Reconcile the issue's delivery plan

- PR number: 3130
- Source review ID: 6142161977
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762584781
- Concern: The forge issue's Scope still describes 65 rows followed by seven, while the implementation follows a 72-row single-pull-request plan.
- Solution: The later specification records the combined plan in Decision 7 and its 2026-11-26 16:22 UTC Progress Log entry, and was merged through pull request #3079. The issue comment at https://github.com/torrust/torrust-tracker/issues/3073#issuecomment-7330247432 records the change beside the older issue body; the thread reply cites it.
- Current-tree verification: The captured issue body has the old split; the merged specification records all 72 rows in one implementation pull request, and the issue comment records that the older Scope was superseded.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762879665
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762879665

### F11 - Include the audit page in M3

- PR number: 3130
- Source review ID: 6142161977
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762584787
- Concern: M3's remaining page list omitted the required review audit and later conditional artifacts.
- Solution: Add the audit page and any later conditional artifact to the observation plan; keep M3 in progress until those pages and their added links are checked.
- Current-tree verification: The earlier browser observation covered thirty-two pages and 37 links before the audit existed. The later audit page rendered with 31 link occurrences; the pull request loaded, and the issue and review-comment targets appeared, the latter after pagination. Navigation to the named comments in view was not established.
- Resolution reference: docs(issues): [#3073] include the review audit in link verification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762880036

### F12 - Stop a failed fetch without closing the shell

- PR number: 3130
- Source review ID: 6142539704
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4762909744
- Concern: A failed fetch in the pasted commit-id scan could close the calling interactive shell.
- Solution: Enclose the fetch and scan in a subshell, retaining the remote assignment and the output-based result after a successful fetch.
- Current-tree verification: The block encloses the fetch and scan in parentheses; a failed-command shell probe skipped the scan and continued in the calling shell.
- Resolution reference: docs(skills): [#3073] keep failed fetch inside scan subshell
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4763118221

### F13 - Bound the commit-id scan's result

- PR number: 3130
- Source review ID: 6142848753
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4763158906
- Concern: Ambiguous commit abbreviations are skipped, and the scan reads current working-tree text rather than committed content, so empty output can miss a branch commit reference.
- Solution: Qualify the empty-output sentence to describe what the current scan establishes. Checking ambiguous abbreviations and committed content requires a change to the scan, filed as [issue #3158](https://github.com/torrust/torrust-tracker/issues/3158).
- Current-tree verification: The scan skips tokens that do not resolve to local commits and reads changed files from the working tree; the paragraph now limits its empty-output claim to that behavior.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4763301825
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3130#discussion_r4763301825

## Processing Log

- 2026-12-01 22:53 UTC - Review 6141655949 supplied six inline findings on the implementation pull request.
- 2026-12-01 23:10 UTC - Started the audit with six findings; replies and thread resolutions remain open.
- 2026-12-01 23:32 UTC - Replies were posted on all six original threads; five addressed fixes and one recorded a candidate follow-up.
- 2026-12-01 23:33 UTC - The five fixed threads were resolved; the candidate follow-up thread remained open.
- 2026-12-01 23:56 UTC - Added five further inline findings from reviews 6141803012 and 6142161977; their replies remain pending.
- 2026-12-02 00:11 UTC - The delivery-plan change was recorded on issue #3073, then replies were posted on the five newer threads.
- 2026-12-02 00:11 UTC - A capture at 00:11:56 UTC showed those five threads resolved. The pull-request author account resolved the threads of F7 and F10; the resolver of F8, F9 and F11 was not captured. F6 remained open.
- 2026-12-02 00:15 UTC - A further inline finding identified that a failed fetch could close an interactive shell when the commit-id scan is pasted.
- 2026-12-02 00:20 UTC - Follow-up comments acknowledged the updated fetch ref, withdrew the delivery-plan concern after the issue comment, and confirmed that M3 includes the audit and conditional artifacts while remaining in progress.
- 2026-12-02 00:40 UTC - The subshell finding received a reply at 00:40:00 UTC; the pull-request author account resolved its thread at 00:40:03 UTC.
- 2026-12-02 00:45 UTC - A further inline finding raised ambiguous commit abbreviations and the scan's use of working-tree content.
- 2026-12-02 01:04 UTC - The pull-request author account replied to that finding at 01:04:21 UTC, citing the qualified wording and the candidate follow-up.
- 2026-12-02 01:04 UTC - A follow-up comment at 01:04:57 UTC accepted the wording correction and left the committed-content concern open; the thread remained open.
- 2026-12-02 16:20 UTC - A maintainer's [pull-request conversation comment](https://github.com/torrust/torrust-tracker/pull/3130#issuecomment-7351800372) raised stale Agent Skill placement guidance, the scope of workflow policy advice, commit-id scan wording, the need to file the audit-source follow-up, and the retrospective assessment. It has no submitted-review ID or inline thread, so it is recorded here without a Findings row.
- 2026-12-03 08:01 UTC - The Agent Skill guidance and issue row were corrected by `docs(skills): [#3073] scope nested links to Agent Skills`; workflow policy advice was narrowed by `docs(skills): [#3073] defer Actions policy assessment to administrator` and `docs(skills): [#3073] limit list instructions to list changes`; scan wording was clarified by `docs(skills): [#3073] clarify commit-id scan explanation`; the audit-source gap remains an open candidate follow-up with an issue draft awaiting filing; and reusable lessons were recorded by `docs(issues): [#3073] record review lessons in retrospective`. A browser retry and prior node results were recorded by `docs(issues): [#3073] record browser retry and node checks`. A response to the conversation comment has been drafted but has not been posted.
- 2026-12-03 08:05 UTC - The audit-source follow-up was filed as [issue #3157](https://github.com/torrust/torrust-tracker/issues/3157). F6 retains `FOLLOW_UP` and `OPEN`; its resolution reference is the posted thread reply.
- 2026-12-03 09:15 UTC - The commit-id scan follow-up was filed as issue #3158. A [response to the maintainer's conversation comment](https://github.com/torrust/torrust-tracker/pull/3130#issuecomment-7372867470) was posted at 08:52 UTC. F13 retains `FOLLOW_UP` and `OPEN`; its resolution reference remains the posted thread reply.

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
