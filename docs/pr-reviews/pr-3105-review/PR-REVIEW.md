---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3105 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3105.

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

Findings F1 to F5 come from review 6130328417 by `da2ce7` (an approval at the head `ce67bd2eb`, five inline comments: two Minor, three Nit). The `claude[bot]` review (6128923283, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` comment (7307505227, review limit reached) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3105-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3105-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3105-f3 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3105-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3105-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC5 is marked done without the decision on the former checkpoint

- PR number: 3105
- Source review ID: 6130328417
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753409410
- Concern: The T9 task review handed T10 the question whether the draft and open specifications that still carry the template's former checkpoint "Committer verified spec progress is up to date before commit" count as live documents; AC5 was ticked without a recorded decision, and the 53 specifications that carry it (22 open, 31 drafts) were left out of its list.
- Solution: The AC5 evidence cell now records the decision: the template no longer has the checkpoint; the specifications that carry it are kept as written, as history of the template they were created from, and each is reworded when its issue is next worked; a bulk rewrite is not part of this issue and the EPIC's planning-template follow-up owns the template wording.
- Current-tree verification: `git grep -l 'Committer verified spec progress' -- docs/issues/open docs/issues/drafts` lists 56 files at this head: 31 drafts, and 25 under `open/` of which 22 are specifications (53 with the drafts, the review's figure); the other three are the specification of this issue and two reply files, which quote the phrase. `grep -rn "Committer verified spec progress" docs/templates .claude` printed nothing, so neither the template nor a skill carries the checkpoint.
- Resolution reference: docs(issues): [#2904] record the decision on the former checkpoint in the specifications
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753539890

### F2 - The reply files cite eight commits of this branch by id

- PR number: 3105
- Source review ID: 6130328417
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753409432
- Concern: The two T10 reply files cite eight commits of this branch by id; the ids resolve on `develop` only if the branch merges without a rebase.
- Solution: The reply files are not edited (a reply file is never edited after its round). The progress log now has an entry that maps each of the eight ids to its commit subject, and says the branch is merged without a rebase so the ids stay valid.
- Current-tree verification: Ran `git log -1 --format=%s <id>` for each of the eight ids and compared the subjects with the entry: all eight match, and the ids appear only in the two reply files and in that entry.
- Resolution reference: docs(issues): [#2904] map the commit ids of the T10 reply files to their subjects
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753540220

### F3 - The renamed validator test case passes with or without the change

- PR number: 3105
- Source review ID: 6130328417
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753409440
- Concern: The agent-file path of the ownership test never matched the `.agent.md` suffix, so restoring the removed rule left every test green.
- Solution: Renamed the case to `agent_file_is_repository` and added `former_agent_profile_suffix` for `.github/agents/implementer.agent.md`, which must be `Repository`.
- Current-tree verification: With `|| file_name.ends_with(".agent.md")` restored in `ownership`, `cargo test -p frontmatter-validator --lib dispatch_ownership` failed on the new case (5 passed, 1 failed); with the rule removed it passes (6 passed).
- Resolution reference: test(frontmatter-validator): [#2904] pin the removal of the agent profile suffix rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753540675

### F4 - `docs/agents/README.md` is listed twice in `related-artifacts`

- PR number: 3105
- Source review ID: 6130328417
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753409454
- Concern: The replacement for `.github/agents/README.md` duplicated an existing entry of the specification's `related-artifacts`.
- Solution: Removed the duplicate entry.
- Current-tree verification: `grep -c "^    - docs/agents/README.md" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` prints 1, and the pre-commit gate (frontmatter validator included) passed.
- Resolution reference: docs(issues): [#2904] list the agent catalog once in the related artifacts of the specification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753541110

### F5 - The T14 row of issue 1843 names a file with no hook path

- PR number: 3105
- Source review ID: 6130328417
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753409464
- Concern: The implementer agent file named in task T14 of issue #1843 holds no hook-script path; the pointer to `pre-commit.sh` is in the `implement-task` skill, which neither T13 nor T14 lists.
- Solution: The T14 row now lists `.claude/skills/implement-task/SKILL.md` as holding the script path, and says the agent file changes only for the NDJSON progress-event guidance.
- Current-tree verification: Ran `grep -n "pre-commit.sh" .claude/skills/implement-task/SKILL.md .claude/agents/implementer.md`: only the skill holds the path. The row was re-read after the edit and the pre-commit gate passed.
- Resolution reference: docs(issues): [#2904] name the implement-task skill in the hook scripts task of issue 1843
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3105#discussion_r4753541563

## Processing Log

- 2026-12-01 11:36 UTC - Review 6130328417 of `da2ce7` (approved, five inline comments) arrived at 11:29 UTC for the head `ce67bd2eb`; each finding was checked against the tree and all five are still valid. Fixes committed locally, one signed commit each, the last at 11:34 UTC (subjects in the Resolution reference of each finding).
- 2026-12-01 11:36 UTC - Started this audit record, before any reply to the review was posted (no reply exists yet).
- 2026-12-01 11:41 UTC - Pushed (11:41 UTC) the five fixes, the progress-log entry and this audit record in one push (the last commit is the start of this record). Posted the five replies at 11:42 UTC, one on each thread (F1 to F5), each with the disposition, the verification and the commit subject.
- 2026-12-01 11:43 UTC - Resolved the five threads (`viewerCanResolve` is `true` for the pull request author); GraphQL returned `isResolved` true for each. No unresolved actionable thread remains. This commit records the reply URLs and the thread state.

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
