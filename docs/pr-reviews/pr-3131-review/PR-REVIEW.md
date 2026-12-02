# PR #3131 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3131.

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

Reviews processed: coderabbitai[bot] 6146987288 (COMMENTED; F1 to F3, all inline) and 6150878655 (COMMENTED; F4, inline). The `claude[bot]` review 6146919118 only says that its automated review is disabled for fork pull requests and has no row; CodeRabbit's summary comment has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3131-f1 | coderabbitai[bot] | Minor | link-integrity | ORIGINAL | FOLLOW_UP | OPEN |
| F2 | review-finding:pr-3131-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3131-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3131-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | SUPERSEDED |

## Finding Details

### F1 - Parent EPIC still links the closed spec at its old path

- PR number: 3131
- Source review ID: 6146987288
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4766568723
- Concern: `docs/issues/open/2392-test-isolation/EPIC.md` names the spec at its old `open/` path in its frontmatter and its row for #2925.
- Solution: Not changed here: the EPIC spec belongs to the EPIC coordinator, who syncs the link and the row. The thread stays open until that sync.
- Current-tree verification: Read the EPIC: the frontmatter and row 10 still name the `open/` path.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769565937
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769565937

### F2 - Acceptance criteria are ticked without a reviewer record

- PR number: 3131
- Source review ID: 6146987288
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4766568737
- Concern: The implementer ticked AC1 to AC5; only a reviewer may tick criteria.
- Solution: Unticked AC1 to AC5, the `linter all` box and the two review checkpoints; the acceptance table shows `TODO (reviewer)`; appended a correction entry to the progress log.
- Current-tree verification: Read the acceptance criteria, the checkpoints and the acceptance table of the spec: none is ticked.
- Resolution reference: docs(issues): [#2925] leave the acceptance criteria to a reviewer and keep the completion entry in the progress log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769566448

### F3 - Completion entry is under References, not in the progress log

- PR number: 3131
- Source review ID: 6146987288
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4766568742
- Concern: The 2026-12-02 08:10 UTC entry was under `## References`.
- Solution: Moved the entry to the end of `### Progress Log`.
- Current-tree verification: Read the end of the progress log and `## References` of the spec.
- Resolution reference: docs(issues): [#2925] leave the acceptance criteria to a reviewer and keep the completion entry in the progress log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769566953

### F4 - Exclude approved follow-ups from the final thread check

- PR number: 3131
- Source review ID: 6150878655
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769633225
- Concern: The Completion Rules line that asks to confirm that no unresolved actionable thread remains cannot pass while F1 stays open.
- Solution: No change. The line is the repository's standard Completion Rules text, kept verbatim in every audit record; F1 is the approved follow-up and stays open until the EPIC coordinator syncs the link.
- Current-tree verification: Read the Completion Rules of this record and of the audit record of PR 3117; the line is identical.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769938315
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3131#discussion_r4769938315

## Processing Log

- 2026-12-02 12:34 UTC - Round 1: coderabbitai[bot] review 6146987288 has three inline findings (F1 to F3). The commit `docs(issues): [#2925] leave the acceptance criteria to a reviewer and keep the completion entry in the progress log` was pushed before the replies. F1 is a follow-up for the EPIC coordinator and stays open; F2 and F3 are fixed and their threads are resolved.
- 2026-12-02 13:03 UTC - Round 2: coderabbitai[bot] review 6150878655 has one inline finding (F4) on this audit record. No code or spec change was needed; the reply is the durable reference and the thread is resolved. This audit commit is the only push of the round.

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
