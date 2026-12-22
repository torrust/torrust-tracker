---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3340 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3340>.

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
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

F1 to F4 come from review 6468313403 by `da2ce7`, an approval of the head `docs(skills): explain the audit record in the pull request description`; its body summarizes the same four and makes no other request. Review 6467994201 by `claude[bot]` and the comment of `coderabbitai[bot]` (review limit reached) hold no finding and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3340-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3340-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3340-f3 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3340-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The skill does not say what to do when the check flags the record anyway

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806498
- Concern: The paragraph covers prevention only. Earlier records answer such a flag in two ways, and only the specification says that the first flag ends the trial.
- Solution: The skill says to keep the file and the sentence, answer `NO_ACTION` and tell the maintainer, because the first such flag ends the trial. It also says that a finding about the record's content is processed like any other.
- Current-tree verification: `grep -c 'the first such flag ends the trial' .claude/skills/process-pr-review/SKILL.md` prints `1`.
- Resolution reference: `docs(skills): say what to do when the scope check still flags the audit record`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023906349

### F2 - The checklist item always applies, but the paragraph covers only the time before the first push

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806507
- Concern: Two cases are left to guess: the record is already pushed, or another pull request carries it, as in a follow-up after a merge.
- Solution: The sentence goes in the description of the pull request that carries the record, and before the next push when the record is already pushed. The checklist item says the same. That a flag on a pull request opened before T1 merges can end the trial but not count as a run is intended: the counting rules say so.
- Current-tree verification: `grep -c 'the description of the pull request that carries the' .claude/skills/process-pr-review/SKILL.md` prints `2`: the paragraph and the checklist item.
- Resolution reference: `docs(skills): say which description gets the audit-record sentence, and when`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023906744

### F3 - Nobody is named to save the evidence of a run

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806515
- Concern: The runs happen on other pull requests, whose agents follow `process-pr-review`, and that skill does not ask them to save the result before the service overwrites it.
- Solution: Whoever processes the reviews saves the evidence as a comment on issue #3339 before the next push. The specification says the same, and that T2 copies it into the evidence file.
- Current-tree verification: `grep -c 'comment on issue #3339' .claude/skills/process-pr-review/SKILL.md docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints a count of at least `1` for each file.
- Resolution reference: `docs(skills): name who saves the evidence of the audit-record trial`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023907115

### F4 - The time stamp and one sentence of the specification stop before T1

- PR number: 3340
- Source review ID: 6468313403
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023806532
- Concern: `last-updated-utc` is one minute older than the last log entry, and the stale-text section says in the present tense that the skill has no step that edits the description.
- Solution: The time stamp is updated, and the section says that the step was missing when the specification was drafted and that T1 adds it.
- Current-tree verification: `grep -c 'when this was drafted' docs/issues/open/3339-coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): bring the spec of issue #3339 up to date with T1`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3340#discussion_r5023907436

## Processing Log

- 2026-12-22 21:01 UTC - Claude Code (Opus 5.6). Started audit. Round 1: review 6468313403, findings F1 to F4, all valid; the fixes are committed and not yet pushed.
- 2026-12-22 21:05 UTC - Claude Code (Opus 5.6). Added the sentence about this record to the pull request description, then pushed the round 1 fixes. Replied on the four threads, resolved them and recorded the reply URLs.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
