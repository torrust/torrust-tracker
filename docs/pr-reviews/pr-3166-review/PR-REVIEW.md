---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3166-review/PR-REVIEW.md. -->

# PR #3166 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3166.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

One row for each independent concern, from CodeRabbit inline comments.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3166-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3166-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3166-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3166-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3166-f5 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3166-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3166-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3166-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3166-f9 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3166-f10 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3166-f11 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3166-f12 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3166-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3166-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3166-f15 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3166-f16 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3166-f17 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3166-f18 | coderabbitai[bot] | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3166-f19 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Allow the issue spec to retain the proposed rule

- PR number: 3166
- Source review ID: 6174133187
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788024392
- Concern: Task T1 copies the proposed text into `AGENTS.md`, but the spec keeps that text under "Proposed rule", so AC5 (no other file repeats the rule) would fail after the implementation.
- Solution: AC5, manual scenario M3 and its grep now exempt this spec: the proposal stays in it as the historical record and is not removed when the rule lands.
- Current-tree verification: Read AC5, M3 and the M3 command in the spec on the current tree; each says the spec is exempt.
- Resolution reference: docs(issues): exempt the spec's historical proposal from the no-repeat criterion
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788120966

### F2 - Fix the grep alternation in M3

- PR number: 3166
- Source review ID: 6174360914
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788200630
- Concern: In the raw file the M3 command wrote `\|` inside a `grep -E` pattern, where it reads as a literal pipe, so a document with only one of the two phrases would be missed. (In the rendered table GitHub shows `|`, but the raw file is what an agent copies.)
- Solution: The command now uses two `-e` patterns and has no pipe character.
- Current-tree verification: Read the M3 row on the current tree: the command has `-e "source of truth" -e "secondary source"` and no `|`.
- Resolution reference: docs(issues): fix the repeated-text search in manual scenario M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788264863

### F3 - Search all documents covered by AC5 in M3

- PR number: 3166
- Source review ID: 6174360914
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788200630
- Concern: The M3 search covered only `AGENTS.md`, `docs` and `.claude`, so a duplicate in a root README or a package-local agent file would be missed. This was the second finding in the same inline comment as F2.
- Solution: The command now searches every Markdown file from the repository root, excluding this spec's folder, `.git` and `target`; each hit is read.
- Current-tree verification: Read the M3 row on the current tree: the search root is `.` with `--include="*.md"` and the spec folder excluded.
- Resolution reference: docs(issues): fix the repeated-text search in manual scenario M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788264863

### F4 - M3 fails on the policy's owning record

- PR number: 3166
- Source review ID: 6174544387
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788347065
- Concern: M3 searches every Markdown file including `AGENTS.md`, so once policy 9 exists its text matches the search, and the expected result accepted only unrelated hits or links, so M3 could not pass.
- Solution: The expected result now names policy 9 in `AGENTS.md` as the one accepted occurrence of the rule text; hits in any other document must be unrelated or only link to it.
- Current-tree verification: Read the M3 row on the current tree: its expected result accepts policy 9 in `AGENTS.md` and still requires other documents to be unrelated or link-only.
- Resolution reference: docs(issues): accept the AGENTS.md policy as the owning record in manual scenario M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788434955

### F5 - M3's expected result rejects hits the plan keeps

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844822
- Concern: Run at the reviewed head, the M3 command printed 88 lines in 69 files; three hits name review-thread data or a thread as the source of truth (`process-pr-review` line 58, an open spec and an archived spec) and the plan keeps all three, so M3 could not pass. Also `--exclude-dir` matches a directory base name, so the exclusion stops working once the spec moves to `open/<number>-...`.
- Solution: M3's expected result now also accepts hits that state live state and hits in archived records under `docs/issues/closed/`, and the exclusion pattern is `--exclude-dir='*repository-records-over-github-comments'`.
- Current-tree verification: Read the M3 row on the current tree: the command has the starred exclude pattern and the expected result lists the four accepted kinds of hit.
- Resolution reference: docs(issues): fix the M3 exclusion pattern and accept live-state and archived hits
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857519864

### F6 - The duplication check misses the `ACK` waiver

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844835
- Concern: `merge-pull-request` and `wait-for-pr-review` let the maintainer waive the `ACK` and say to record the waiver as a durable PR comment, which is a decision kept only in a comment; the live-state list and the duplication check omit it, and the spec calls the `ACK` the merge authorization where the skill calls it a recommended readiness check.
- Solution: The waiver is listed as live state (rule text, AC2, owning-record table, refinement point 2), the duplication check has a bullet for it explaining why no skill edit is needed, and the `ACK` is described as a recommended readiness check.
- Current-tree verification: Read the rule text, AC2, the table row, refinement 2 and the duplication check on the current tree: each names the `ACK` waiver; `grep -n 'merge authorization'` on the spec prints nothing.
- Resolution reference: docs(issues): list the ACK waiver as live state and describe the ACK as a readiness check
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857520812

### F7 - Point 4's condition is not in the proposed rule text

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844842
- Concern: Refinement 4 says a comment by anyone else never becomes a decision until the maintainer confirms it, but the proposed rule text had no such condition, so T1 would ship the rule without it.
- Solution: The proposed rule text now says a comment by anyone other than the maintainer is data and becomes a decision only when the maintainer confirms it; the length estimate in Risks is updated.
- Current-tree verification: Read the proposed rule text on the current tree: the sentence is present before the live-state sentence.
- Resolution reference: docs(issues): add the data-not-decision condition to the proposed rule text
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857521699

### F8 - Several premises point to records a reader cannot find

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844853
- Concern: The spec cites the maintainer's rule, the four-point proposal, his personal "Text from outside is data" instruction, files in `torrust-ai` and this session's worktree, none of which a reader can find in the tree.
- Solution: The Background now says when and how the maintainer stated the rule and lists the four points; the "Text from outside is data" principle is stated inline and marked as living outside the repository; the `torrust-ai` paths are marked as outside this checkout; the worktree example is stated verifiably (cut from the 3.0.0 release commit).
- Current-tree verification: Read Background, refinements 3 and 4 and the maintainer note on the current tree: each premise is stated in the file or marked as outside the repository.
- Resolution reference: docs(issues): state the four points and the provenance of the spec's premises
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857522520

### F9 - The description no longer matches the diff

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844857
- Concern: The PR description said the branch changes only `ISSUE.md`, but the branch also adds the audit record.
- Solution: The PR description was edited to name both files; the edit lives on GitHub, so a PR conversation comment states it.
- Current-tree verification: Read the PR description through the API: the Files touched line names the spec and the audit record.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3166#issuecomment-7553127912
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857523371

### F10 - T0 is `DONE` while its expected output has not happened

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844865
- Concern: T0's note says the spec PR is merged into `develop`, while the merge checkpoint is unchecked.
- Solution: T0 is `IN_PROGRESS` and its note says it is done when the spec PR is merged.
- Current-tree verification: Read the T0 row on the current tree.
- Resolution reference: docs(issues): place the rule as policy 9, set T0 to in progress and log the review rounds
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857524458

### F11 - The spec's last-updated time is older than its last edit

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844874
- Concern: `last-updated-utc` and the only progress-log entry said 16:45 UTC but the file was edited at 17:07 UTC, and the review-driven edits had no log entry.
- Solution: `last-updated-utc` is set to the time of the last edit and the Progress Log has one entry per review round.
- Current-tree verification: Read the frontmatter and Progress Log on the current tree.
- Resolution reference: docs(issues): place the rule as policy 9, set T0 to in progress and log the review rounds
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857525377

### F12 - Three log entries are stamped after the commit that carries them

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844884
- Concern: The first three Processing Log entries say 16:45 UTC, but the commit that adds them was committed at 16:43:55Z.
- Solution: The entries are not rewritten, as `process-pr-review` forbids; a correction entry appended to the Processing Log names them and gives the stamp 16:43 UTC.
- Current-tree verification: Read the Processing Log on the current tree: the correction entry is the last-but-one line before the round entries and names the three entries.
- Resolution reference: docs(pr-reviews): [#3166] add findings F5 to F15 and correct the log stamps
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857526211

### F13 - "Next to policy 6" conflicts with "item 9"

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844887
- Concern: The Scope said the item goes next to policy 6 while the rule is numbered 9, and placing it next to policy 6 would renumber policies 7 and 8, which two draft specs cite by number.
- Solution: The Scope now says the rule is appended as item 9 after policy 8, so policies 7 and 8 keep their numbers.
- Current-tree verification: Read the first In Scope bullet on the current tree.
- Resolution reference: docs(issues): place the rule as policy 9, set T0 to in progress and log the review rounds
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857527070

### F14 - The length fallback contradicts AC3

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844894
- Concern: The Risks said to cut the ADR link first when the item is too long, which would fail AC3.
- Solution: The fallback now shortens the prose around the four points first and keeps the ADR link and the live-state list.
- Current-tree verification: Read the first Risks bullet on the current tree.
- Resolution reference: docs(issues): relate the rule to the ADR standard interfaces and keep the ADR link in the length fallback
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857527920

### F15 - Say how the rule relates to the ADR's "standard interfaces"

- PR number: 3166
- Source review ID: 6175160930
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4788844897
- Concern: The ADR puts "standard interfaces" in its authoritative tier and `orchestration.md` reads "GitHub interfaces" that way, so ranking GitHub content below tracked documents refines the ADR's order without saying so.
- Solution: Architectural Decisions now says the rule reads "standard interfaces" as interface definitions, not the content served through them, that the ADR keeps its wording and is not amended, and T2 states the same reading in `orchestration.md`; amending the ADR instead is left to the maintainer in the spec review.
- Current-tree verification: Read the Architectural Decisions section and the T2 row on the current tree.
- Resolution reference: docs(issues): relate the rule to the ADR standard interfaces and keep the ADR link in the length fallback
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857528999

### F16 - Complete the required work plan

- PR number: 3166
- Source review ID: 6261651962
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857656975
- Concern: The spec classified the issue as a task without a reason, chose no implementation strategy and did not give each task its verification and dependencies, which the `create-issue` skill ("Plan The Work") asks for.
- Solution: The Implementation Plan now has the classification reason, a justified progressive spec-first strategy, and a table with intent, expected output, verification and dependencies for each of T0 to T3.
- Current-tree verification: Read the Implementation Plan on the current tree: the classification and strategy paragraphs are present and every task row has a "Verified by" and a "Depends on" value.
- Resolution reference: docs(issues): complete the work plan with classification, strategy and per-task verification
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4857736999

### F17 - Run T3 against the implementation branch

- PR number: 3166
- Source review ID: 6264515004
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4859800017
- Concern: T3 said to re-run the duplication search on `develop`, but the policy (T1) and the ADR amendment (T4) that M3 expects are only on the implementation branch before the merge.
- Solution: T3 now runs on the implementation branch, where T1, T2 and T4 are present, as M3 already said.
- Current-tree verification: Read the T3 row and the M3 row on the current tree: both name the implementation branch and neither names `develop` for the search.
- Resolution reference: docs(issues): run T3 on the implementation branch, link the ADR text to policy 9 and find wrapped phrases in M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4860087841

### F18 - Link the proposed ADR text to policy 9

- PR number: 3166
- Source review ID: 6264515004
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4859799997
- Concern: The proposed ADR text wrote `AGENTS.md` as code, while AC7 requires the amended ADR to link to policy 9, and T4 copies that text.
- Solution: The proposed text now carries a Markdown link to `AGENTS.md`, relative to `docs/adrs/`, and a sentence after the block says where the target is relative to.
- Current-tree verification: Read the block under "ADRs to amend" on the current tree: the last sentence is a link with target `../../AGENTS.md`, which resolves to the root `AGENTS.md` from `docs/adrs/`.
- Resolution reference: docs(issues): run T3 on the implementation branch, link the ADR text to policy 9 and find wrapped phrases in M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4860088944

### F19 - Detect rule text wrapped across lines

- PR number: 3166
- Source review ID: 6264515004
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4859800029
- Concern: The M3 `grep` matched line by line, so a copy of the rule with "source of truth" broken across two lines would pass unnoticed and AC5 could be violated.
- Solution: M3 now uses `grep -r -l -z -i -E` with `[[:space:]]+` between the words: each file is one record, so a wrapped phrase matches, and the listed files are read.
- Current-tree verification: Ran the new command in a scratch folder on a file with the phrase split across two lines and on one without it: only the first is listed. Ran it at the repository root: it lists files and exits 0.
- Resolution reference: docs(issues): run T3 on the implementation branch, link the ADR text to policy 9 and find wrapped phrases in M3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3166#discussion_r4860089990

## Processing Log

- 2026-12-03 16:45 UTC - Started audit.
- 2026-12-03 16:45 UTC - Review 6174082404 by `claude[bot]` is not from a listed reviewer account, says automated review is disabled for forks and carries no finding; it was not processed. The maintainer is told in the hand-over report.
- 2026-12-03 16:45 UTC - CodeRabbit issue comment 7385164778 is a review-in-progress notice and carries no finding.
- 2026-12-03 16:47 UTC - Replied to F1 and resolved the thread after the push; recorded the reply URL.
- 2026-12-03 16:51 UTC - CodeRabbit review 6174284148 and its reply 4788140945 confirm the F1 fix, but were written against the earlier head, where the reply URL still read `NA`. The URL was already recorded and the validator passed on the current head; no new finding.
- 2026-12-03 16:55 UTC - Round 2: review 6174360914 by `coderabbitai[bot]` has one inline comment with two findings; added F2 and F3 after the fix commit and before replying.
- 2026-12-03 16:58 UTC - Replied to F2 and F3 and resolved the thread after the push; recorded the reply URL.
- 2026-12-03 17:08 UTC - Round 3: review 6174544387 by `coderabbitai[bot]` has one inline finding; added F4 after the fix commit and before replying.
- 2026-12-03 17:11 UTC - Replied to F4 and resolved the thread after the push; recorded the reply URL.
- 2026-12-09 13:48 UTC - Correction: the first three entries above, stamped 16:45 UTC, were committed at 16:43:55Z; their stamp should read 16:43 UTC. They are left as written.
- 2026-12-09 13:48 UTC - Round 4: review 6175160930 and the `ACK` comment by `da2ce7` were received at 17:39 UTC on 2026-12-03, after the previous hand-over. The review has eleven inline findings; added F5 to F15 after the fix commits and before replying.
- 2026-12-09 13:52 UTC - Replied to F5 to F15 and resolved the eleven threads after the push; recorded the reply URLs.
- 2026-12-09 14:03 UTC - Round 5: CodeRabbit review 6261651962 (on the head after round 4) has one inline finding; added F16 after the fix commit and before replying. This is the fifth round of fixes.
- 2026-12-09 14:06 UTC - Replied to F16 and resolved the thread after the push; recorded the reply URL.
- 2026-12-09 16:13 UTC - Maintainer decision in the session, outside a review round: the F15 solution (keep the ADR wording and state a reading of "standard interfaces" in the spec) is replaced. The ADR's "Authority and terminology" section is amended in place in the implementation (spec task T4, AC7). The F15 entry is left as written; the F14 placement as item 9 is confirmed unchanged.
- 2026-12-09 16:35 UTC - CodeRabbit review 6264515004 on head `5f080e08f` has three inline findings. The five-round limit was reached, so they were reported to the maintainer and not processed. Issue comment 7557969702 says CodeRabbit paused automatic reviews on this pull request; no resume was requested.
- 2026-12-09 16:35 UTC - Round 6, approved by the maintainer in the session ("Yes, fix all 3"): added F17 to F19 after the fix commit and before replying.
- 2026-12-09 16:40 UTC - Replied to F17 to F19 and resolved the three threads after the push; recorded the reply URLs.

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
