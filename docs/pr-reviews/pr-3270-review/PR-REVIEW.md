---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3270 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3270.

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

Round 1, on the head `docs(issues): [#3268] add issue specification for SI-2 of #2387`: CodeRabbit review 6334591140 (three inline threads, all fixed). Review 6334476920 of `claude[bot]` (2026-12-14 16:11 UTC) is not from a listed reviewer account; its body says only that automated review is disabled for forks, so it holds no finding and has no row. The maintainer is told.

Round 2, on the head `docs(pr-reviews): [#3268] record the replies of review round 1 of PR 3270`: CodeRabbit review 6334827366 (two inline threads, both fixed).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3270-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3270-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3270-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3270-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3270-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The opening paragraph still tells the session to stop for approval and create the issue

- PR number: 3270
- Source review ID: 6334591140
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916181142
- Concern: The paragraph described the draft workflow, which is complete: the maintainer approved on 2026-12-14 and issue #3268 and this pull request exist.
- Solution: The paragraph is now an "Approved specification" paragraph that says the implementation session starts after this pull request merges and does not repeat those steps.
- Current-tree verification: `grep -n 'Approved specification' docs/issues/open/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md` shows it and `grep -c 'stops for the maintainer' ...` prints 0.
- Resolution reference: docs(issues): [#3268] correct the three lines of the SI-2 spec that review round 1 found stale
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916244340

### F2 - `Depends on: #2766` says it is open

- PR number: 3270
- Source review ID: 6334591140
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916181168
- Concern: The dependency line said #2766 was open and that SI-2 starts only after it closes, but #2766 closed on 2026-12-02 (line 83 and the EPIC record it).
- Solution: The line says #2766 closed on 2026-12-02, so the dependency is satisfied.
- Current-tree verification: `grep -n 'Depends on' ...ISSUE.md` shows the new wording.
- Resolution reference: docs(issues): [#3268] correct the three lines of the SI-2 spec that review round 1 found stale
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916244770

### F3 - The reserved-key line renames `message` like the other keys

- PR number: 3270
- Source review ID: 6334591140
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916181189
- Concern: The recheck bullet said a clashing event field becomes `field_<name>` for all five reserved keys, but an event field named `message` is the record's `message` and is not renamed (line 77 says so; `src/bootstrap/logging/record.rs`).
- Solution: The bullet lists `timestamp`, `level`, `kind` and `target` as renamed to `field_<name>` and says the event's own `message` field is the record's `message`.
- Current-tree verification: `grep -n 'Reserved record keys' ...ISSUE.md` shows the new sentence.
- Resolution reference: docs(issues): [#3268] correct the three lines of the SI-2 spec that review round 1 found stale
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916245171

### F4 - The collision rule omits the repeated prefix

- PR number: 3270
- Source review ID: 6334827366
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916371721
- Concern: The corrected reserved-key sentence said a clashing field becomes `field_<name>` but not that the prefix is repeated until the key is free (`field_field_kind` when `field_kind` is taken), as the code does (`src/bootstrap/logging/record.rs`, tests `it_should_prefix_the_field_that_is_recorded_second_when_two_fields_collide`).
- Solution: The sentence says the prefix is repeated until the key is free and gives the `field_field_kind` example; the separate `message` rule is kept.
- Current-tree verification: `grep -n 'Reserved record keys' docs/issues/open/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md` shows the sentence.
- Resolution reference: docs(issues): [#3268] state the repeated prefix of the key collision rule and record the claude review without findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916440962

### F5 - The audit excludes a review because of its author

- PR number: 3270
- Source review ID: 6334827366
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916371746
- Concern: The audit said review 6334476920 was not processed because its author is not a listed reviewer, but `process-pr-review` processes reviews from every author, and the review holds no findings.
- Solution: The review was read: it says only that automated review is disabled for forks and holds no finding, so the audit records that result. The maintainer's session instruction that reviews from accounts outside the listed reviewers are not acted on, and are reported to him, is unchanged; here there was nothing to act on.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3270/reviews/6334476920 --jq .body` prints the disabled-review notice and no finding.
- Resolution reference: docs(issues): [#3268] state the repeated prefix of the key collision rule and record the claude review without findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3270#discussion_r4916441666

## Processing Log

- 2026-12-14 16:17 UTC - Started audit before the first reply. Review 6334591140 by `coderabbitai[bot]` has three inline findings (F1 to F3), all valid. Review by `claude[bot]` (2026-12-14 16:11 UTC) is not from a listed reviewer account and was not processed.
- 2026-12-14 16:20 UTC - Pushed the round 1 fixes (`docs(issues): [#3268] correct the three lines of the SI-2 spec that review round 1 found stale`), replied to F1 to F3, recorded the reply URLs and resolved the three threads.
- 2026-12-14 16:31 UTC - Round 2: CodeRabbit review 6334827366 on `docs(pr-reviews): [#3268] record the replies of review round 1 of PR 3270`, findings F4 and F5, both valid. Correction of the first entry above: review 6334476920 of `claude[bot]` was read and holds no finding (F5).
- 2026-12-14 16:34 UTC - Pushed the round 2 fixes (`docs(issues): [#3268] state the repeated prefix of the key collision rule and record the claude review without findings`), replied to F4 and F5, recorded the reply URLs and resolved the two threads.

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
