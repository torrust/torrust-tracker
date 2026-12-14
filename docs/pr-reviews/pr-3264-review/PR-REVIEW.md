# PR #3264 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3264.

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

Reviews processed: `coderabbitai[bot]` 6330331825 (COMMENTED; F1 and F2 inline, F3 in the review body under "Failed pre-merge checks"). The `claude[bot]` review 6330249349 holds only a notice that automated review is disabled for a pull request from a fork, with no finding and no inline comment, so there was nothing to process. CodeRabbit's comment 7698318494 is its summary and holds no finding of its own.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3264-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3264-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3264-f3 | coderabbitai[bot] | Minor (inferred) | other | ORIGINAL | NO_ACTION | NON_RESOLVABLE |

## Finding Details

### F1 - The new amendment entry says no log records the truncation

- PR number: 3264
- Source review ID: 6330331825
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3264#discussion_r4912799933
- Concern: The entry of 2026-12-14 in the scrape cap ADR said that no log or metric records the truncation on either protocol. At log level `debug`, `ScrapeService::send_event` logs the `TcpScrape` event with its `truncated` field, and the manual evidence shows both values.
- Solution: The entry now says that no metric records the truncation, and that the only log record is that debug line on HTTP.
- Current-tree verification: Read `send_event` in `packages/http-core/src/services/scrape.rs` (a `tracing::debug!` of the event) and section V3 of `manual-verification-evidence.md`.
- Resolution reference: docs(adrs): [#3163] name the debug log line that shows a truncated HTTP scrape
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3264#discussion_r4912917908

### F2 - The manual-verification criterion cannot be met with M3 deferred

- PR number: 3264
- Source review ID: 6330331825
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3264#discussion_r4912799946
- Concern: The acceptance criterion asks for every manual scenario to be executed. M3 is `DEFERRED` with T7, so the criterion could not be met as written.
- Solution: The criterion, and the matching workflow checkpoint, now accept a scenario recorded as `DEFERRED` with the maintainer's decision, as AC6 does.
- Current-tree verification: Read the acceptance criteria, the workflow checkpoints and the M3 row of the issue specification.
- Resolution reference: docs(issues): [#3163] let a manual scenario be recorded as deferred
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3264#discussion_r4912918411

### F3 - The linked issue still lists a counter in its acceptance criteria

- PR number: 3264
- Source review ID: 6330331825
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3264#pullrequestreview-6330331825
- Concern: CodeRabbit's "Linked Issues check" compares the pull request with the description of issue #3163 on GitHub. That description asks, in its AC2, for a counter that makes each truncated scrape observable, so the check says the pull request cannot close the issue.
- Solution: No change in this pull request. The description on GitHub is the text of 2026-12-04, written before the maintainer's decisions; the issue specification in the repository is the source of truth, and its AC6, as amended in this pull request, records the deferral as an accepted outcome. The tests the check asks to confirm exist on `develop` since PR #3230. Bringing the description on GitHub up to date is proposed to the maintainer separately.
- Current-tree verification: Read the description of issue #3163 through the API and AC2, AC4 and AC6 of the issue specification; the tests are in `packages/http-protocol/src/v1/requests/scrape.rs`, `packages/udp-server` and `tests/scrape/protocol_parity.rs`.
- Resolution reference: N/A
- Follow-up PR URL: N/A
- Reply URL: N/A (finding in the review body, no thread)

## Processing Log

- 2026-12-14 12:19 UTC - Round 1: review 6330331825 of `coderabbitai[bot]` on the first head. Three findings, each checked against the tree. F1 and F2 are valid and each is fixed in its own commit. F3 needs no change in the pull request: see its details.
- 2026-12-14 12:24 UTC - Pushed round 1; `git ls-remote` showed the pushed head, the commit `docs(pr-reviews): record round 1 of the review of PR 3264`. The first push was stopped by the pre-push hook: the test `it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails` of the `torrust-tracker` crate failed with "Address already in use". This pull request changes only Markdown files; the test passed three times when run alone, and the second push passed the hook. Replied on the two threads of F1 and F2; both were already resolved when the replies were posted (not by this session), and a GraphQL refresh shows 2 threads and 0 unresolved. F3 has no thread. This entry is pushed by itself, so the record on the branch is complete.
- 2026-12-14 16:39 UTC - Rebased onto `develop` because GitHub reported a conflict after the maintainer's ACK of the previous head. Two conflicts. The `last-updated-utc` line of the issue spec: `develop` had a newer stamp from the commit `docs(issues): [#3175] say in the #3163 spec that all three promoted specs are archived`; the line now has a fresh stamp and that commit's text is kept. The `## Amendments` section of the tolerance ADR: `develop` added the entry of 2026-12-14 for issue #3234 at the same place; both entries are kept, the one of #3234 first. No other content changed. The ACK does not cover the new head.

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
