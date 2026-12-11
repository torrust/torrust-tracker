# PR #3233 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3233.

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

All findings come from review 6304199935 of da2ce7 (state `APPROVED`, on the head of the first push of this PR). Six are inline threads; F7 is an assertion of the review body without a thread. The review of `claude[bot]` (6303515047) and the rate-limit notice of `coderabbitai[bot]` (comment 7629311694) are not processed: the first account is not a reviewer this process listens to (reported to the maintainer), the second holds no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3233-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3233-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3233-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3233-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3233-f5 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3233-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3233-f7 | da2ce7 | Nit | formatting | ORIGINAL | NO_ACTION | NON_RESOLVABLE |

## Finding Details

### F1 - Progress-log entry starts with a `%s` placeholder instead of its date and time

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892064868
- Concern: The entry of the implementation in the spec's Progress Log began with a literal `%s UTC` (a formatting placeholder that was never filled).
- Solution: Replaced the placeholder with `2026-12-11 17:32 UTC`, the time recorded in the frontmatter at the time of the work, and appended a dated correction entry. Swept the spec, the evidence file and the ADR for other unfilled placeholders: none.
- Current-tree verification: `grep -n '%s' docs/issues/open/3187-http-announce-empty-event/ISSUE.md` finds only the quoted word inside the correction entry; the 17:32 entry now starts with its date and time.
- Resolution reference: docs(issues): [#3187] record red and green runs and correct the spec after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892605924

### F2 - "no deviation" does not match the two-commit branch and the completion-review section disagrees with the log

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892064884
- Concern: The progress-log entry said the implementation followed the plan with no deviation, but the Commit Points table plans separate commits and the branch had two; the Implementation Completion Review section still read `Not yet assessed` and its checkpoint was unticked.
- Solution: Appended a correction entry to the Progress Log (the original entry is kept, as the log is append-only), named the deviation in the Implementation Completion Review section (`Retrospective: Not needed`, with the deviation and why no lesson came of it) and ticked its checkpoint.
- Current-tree verification: `grep -n 'Retrospective:' docs/issues/open/3187-http-announce-empty-event/ISSUE.md` shows `Not needed` with the deviation named; the checkpoint line reads `- [x] Evidence-based implementation completion review recorded`; the correction entry of 19:02 UTC names the wrong statement.
- Resolution reference: docs(issues): [#3187] record red and green runs and correct the spec after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892606268

### F3 - No red or green regression-test run is recorded in the evidence file

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892064895
- Concern: `fix-bug` asks for red output for every maintained regression test and green output after the fix, in `manual-verification-evidence.md`. The progress log and AC2 cite the red step, but no command or output was on record.
- Solution: Reran the mutation (remove the `""` arm, run both tests, restore the arm, run them again) and recorded the commands and output as section V3 of the evidence file. The rerun used the renamed parser test of F5. After the restore, the production arm is unchanged.
- Current-tree verification: `grep -n '^### V3' docs/issues/open/3187-http-announce-empty-event/manual-verification-evidence.md` finds the section; it holds both failing runs (`InvalidParam` for the parser test; `left: 0, right: 1` on the stored peers for the contract test) and both passing runs.
- Resolution reference: docs(issues): [#3187] record red and green runs and correct the spec after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892606672

### F4 - Frontmatter still describes the spec stage

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892064901
- Concern: `status: planned`, `branch` naming the spec branch and `related-pr: null` were stale once the implementation was done and the PR open.
- Solution: Set `status: in-review`, `branch: "3187-http-announce-empty-event"` and `related-pr: 3233`, and refreshed `last-updated-utc`.
- Current-tree verification: Lines 5, 10 and 11 of `docs/issues/open/3187-http-announce-empty-event/ISSUE.md` read `in-review`, the implementation branch and `3233`.
- Resolution reference: docs(issues): [#3187] record red and green runs and correct the spec after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892607029

### F5 - Test name says "as no event" but asserts `Some(Event::Empty)`

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892064909
- Concern: At the parser layer `event=` gives `Some(Event::Empty)` while an absent key gives `None`; they become one only in `peer_from_request`. The name and the spec's Regression Test Strategy said they were the same at this layer.
- Solution: Renamed the test to `it_should_read_an_empty_event_value_and_the_word_empty_as_the_empty_event` and reworded the Regression Test Strategy: `event=` gives the same event as `event=empty`, and the contract test checks the stored peer for the no-event outcome.
- Current-tree verification: `grep -n 'fn it_should_read_an_empty' packages/http-protocol/src/v1/requests/announce.rs` shows the new name; `cargo test -p torrust-tracker-http-protocol it_should_read_an_empty_event_value` passes (green run recorded in V3 of the evidence file).
- Resolution reference: test(http-protocol): [#3187] name the event test after the asserted Event::Empty
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892607382

### F6 - The ADR banner announces the earlier amendments but not this one

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892064918
- Concern: The banner at the top of the ADR lists the 2026-12-02 and 2026-12-03 amendments; the 2026-12-11 one was only in the Amendments section.
- Solution: Added an `Amended on 2026-12-11 (issue #3187)` paragraph to the banner that points to the Amendments section.
- Current-tree verification: `grep -n 'Amended on 2026-12-11' docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md` finds it at line 37.
- Resolution reference: docs(adrs): [#3187] announce the event-row amendment in the ADR banner
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#discussion_r4892607695

### F7 - The body of the fix commit closes a `"` quotation with a backtick

- PR number: 3233
- Source review ID: 6304199935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3233#pullrequestreview-6304199935
- Concern: In the review body: the body of the first commit of the PR (subject: fix(http-protocol), accept the empty event as no event) quotes BEP 3 with a double quote that is closed by a backtick.
- Solution: No change. The repository keeps intermediate commits and does not rewrite history to correct a commit message (`AGENTS.md`, "Commit history"). The error is in a message and has no effect on the tree.
- Current-tree verification: `git log --format=%b --grep="accept .event=. as no event"` shows the mismatched quote; no file of the tree is affected.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3233#issuecomment-7631718551
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3233#issuecomment-7631718551

## Processing Log

- 2026-12-11 19:00 UTC - Started audit after the maintainer asked about Cameron's review and the inline comments were found: they were first missed because the command that listed them printed nothing, and the PR was reported as ready to merge before this record existed (late start; no reply had been posted yet).

- 2026-12-11 19:07 UTC - Pushed the four commits of round 1 (six fixes and this record) to the fork branch; the pushed head moved from the head that held both `ACK`s.
- 2026-12-11 19:11 UTC - Replied on the six threads (F1 to F6), resolved them, and posted the conversation response for F7 (`https://github.com/torrust/torrust-tracker/pull/3233#issuecomment-7631718551`). Refreshed the GraphQL thread data: no unresolved thread. The new head needs new `ACK`s from the maintainer and da2ce7.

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
