---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3297 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3297.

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

All rows come from CodeRabbit (`coderabbitai[bot]`). F1 to F4 are from review 6356183280. F2 and F3 are two separate
findings in one inline thread, so they share a source URL and a reply. F5 and F6 are from its review
6358358388 (round 2). F7 raises F2 again, in a follow-up comment on the same thread (review
6358438603, round 3), so its source URL is the review.
F8 is from review 6359006428 (round 4).
F9 is from review 6367615741 (round 5).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3297-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3297-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3297-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3297-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3297-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3297-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3297-f7 | coderabbitai[bot] | Minor (inferred) | correctness | RE_RAISE_OF:F2 | FIXED | RESOLVED |
| F8 | review-finding:pr-3297-f8 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3297-f9 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Silent reply not scoped to strict validation

- PR number: 3297
- Source review ID: 6356183280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4933458766
- Concern: D2, T4 and AC2 required no reply for an invalid connection ID without naming a mode, while the spec keeps `connection_id_validation = "disabled"`, which accepts any ID and answers.
- Solution: D2, T4 and AC2 of the #3295 spec now apply to `strict` only. The design text says `disabled` still processes and answers the request, and the test strategy has a contract test for it.
- Current-tree verification: Read D2, the paragraph that starts "D2 applies only", the test strategy, T4 and AC2 in the #3295 spec: each names `strict`, and T4, AC2 and the `disabled` test say the request is still answered.
- Resolution reference: docs(issues): [#3295] scope the silent reply to strict validation and align the spec with #3205
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935194997

### F2 - Event 5 is refused in the parser, before the connection-ID check

- PR number: 3297
- Source review ID: 6356183280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4933458781
- Concern: An announce with event 5 and an invalid ID fails in the parser with a sendable event error, so silencing the connection-ID error alone does not give the no-reply result the spec stated. The reviewer asked for the validation order and a test.
- Solution: The spec no longer states that result for D2 alone. It says the parser check runs first today, that #3205 owns moving it, and that the packet gets no reply once both issues have landed. The order change is not added to this issue, because #3205 already specifies it. The test strategy has the event-5 tests (invalid ID: no reply; valid ID: event error), to run if #3205 has landed.
- Current-tree verification: Read the action `1` branch of the request parser in `packages/udp-protocol/src/request.rs`: an event outside `0..=3` returns `RequestParseError::sendable_text("Invalid announce event", ...)`. Read the #3205 item of "Overlap with other open issues" and the test strategy in the #3295 spec: they describe that order and the two tests.
- Resolution reference: docs(issues): [#3295] scope the silent reply to strict validation and align the spec with #3205
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935195767

### F3 - AC4 of #3205 still requires the reply that D2 removes

- PR number: 3297
- Source review ID: 6356183280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4933458781
- Concern: AC4 of #3205 requires an event-5 announce with an invalid connection ID to get the connection-ID reply, and no task of the #3295 spec changed it, so the result depended on which issue landed first.
- Solution: T9 changes AC4 and the test plan of #3205 to "no reply" if #3205 has not landed; T4 changes its test if it has. The scope section lists the alignment. The #3205 spec itself is not changed in this pull request.
- Current-tree verification: Read AC4 in the #3205 spec: it still asks for the connection-ID reply. Read T4, T9 and the In Scope list of the #3295 spec: they cover both orders.
- Resolution reference: docs(issues): [#3295] scope the silent reply to strict validation and align the spec with #3205
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935195767

### F4 - T5 removes the ban metrics that D5 and T8 keep

- PR number: 3297
- Source review ID: 6356183280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4933458844
- Concern: The exit condition of T5 required that no ban metric is left, but D5 and T8 keep both `/metrics` families at `0`.
- Solution: T5 now requires that no code updates a ban metric, and that the two `/metrics` families and the two `/stats` fields stay at `0`. D1 says the same.
- Current-tree verification: Read D1, D5, T5 and T8 in the #3295 spec: all four keep the metrics at `0`.
- Resolution reference: docs(issues): [#3295] scope the silent reply to strict validation and align the spec with #3205
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935196686

### F5 - Event-5 silence rule not scoped to strict validation

- PR number: 3297
- Source review ID: 6358358388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935267944
- Concern: The event-5 test, the #3205 overlap text, T4 and T9 required no reply for an invalid connection ID without naming a mode. Under `disabled`, once #3205 has landed, such a packet reaches the event check and gets the event error. Round 1 scoped D2, T4 and AC2 for F1, but not these event-5 statements.
- Solution: The overlap text, the event-5 test, T4 and T9 of the #3295 spec now require no reply under `strict` only, and keep the event error under `disabled`.
- Current-tree verification: Read the #3205 item of "Overlap with other open issues", the event-5 test, T4 and T9 in the #3295 spec: each names `strict` for the missing reply and `disabled` for the event error. Read the `Disabled` branch of the announce handler (`packages/udp-server/src/handlers/announce.rs`): it reports the cookie error and continues with the request.
- Resolution reference: docs(issues): [#3295] keep the event error under disabled validation and state what the error counters count
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935330488

### F6 - The connection-ID error counter does not count scrapes

- PR number: 3297
- Source review ID: 6358358388
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935267958
- Concern: AC3 and M2 expected the connection-ID error counter to count an invalid scrape, but it counts announces only, and T4 left the counters unchanged. The reviewer proposed to extend the counter to scrapes.
- Solution: The spec was corrected, not the counter. Its labels are the client software, read from the peer ID, and a scrape has no peer ID; the approved design (D3) keeps the counters as they are. The spec now says what each counter counts, AC3 and M2 expect that, T4 requires both to count also when no reply is sent, and the test strategy has a test for each request kind.
- Current-tree verification: Read `update_all_errors_counter` and `update_connection_id_errors_counter` in `packages/udp-server/src/statistics/event/handler/error.rs`: the first counts every error event with a `request_kind` label, the second only `UdpRequestKind::Announce` with `ErrorKind::ConnectionCookie`. Read D3, T4, AC3, M2 and the test strategy in the #3295 spec: they match this.
- Resolution reference: docs(issues): [#3295] keep the event error under disabled validation and state what the error counters count
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935331198

### F7 - AC2 still requires no reply for event 5 before #3205 lands

- PR number: 3297
- Source review ID: 6358438603
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#pullrequestreview-6358438603
- Concern: The follow-up comment (https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935336771) says that AC2 required no reply for every invalid-ID announce under `strict`, while the overlap text says that event 5 keeps the event error if #3295 lands before #3205. It asked to make AC2 conditional on #3205 or to move the validation order into #3295.
- Solution: D2 and AC2 of the #3295 spec now apply to requests that the parser accepts, and AC2 says that event 5 is such a request only once #3205 has landed. The design text says that a request the parser refuses keeps today's answer. The validation order stays with #3205. A second commit, `docs(issues): [#3295] limit the D2 rationale to the connection-ID error path`, corrects the reason given in D2, which was too broad in the same way.
- Current-tree verification: Read D2, the paragraph that starts "D2 applies only to a request", the #3205 overlap item and AC2 in the #3295 spec: all say that event 5 keeps the event error until #3205 lands. Read `parse_bytes` in `packages/udp-protocol/src/request.rs`: it refuses an event outside `0..=3` before any connection-ID check.
- Resolution reference: docs(issues): [#3295] limit the silent reply to requests that the parser accepts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935473694

### F8 - T9 does not cover the design text of #3205

- PR number: 3297
- Source review ID: 6359006428
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935814346
- Concern: T9 changed only AC4 and the test plan of #3205. The "Order of the checks" item of its design text also says that an event-5 packet with an invalid connection ID gets the connection-ID reply and counts for the ban service, so an implementer could still follow that.
- Solution: T9 and the overlap text of the #3295 spec now cover AC4, the "Order of the checks" item and the other statements of #3205 about this packet, and say that the ban service no longer exists. The connection-ID error, its counters and the `udp-core` test stay. A second commit, `docs(issues): [#3295] keep the dated answers of #3205 as history`, says that dated entries there get a dated correction. The #3205 spec itself is not changed in this pull request, because that depends on which issue lands first.
- Current-tree verification: Searched the #3205 spec for the ban and for the connection ID: the statements about this packet are the "Order of the checks" item, the `udp-core` test row, AC4 and the dated correction in the answer to its question 5. Read the overlap item and T9 in the #3295 spec: they cover these.
- Resolution reference: docs(issues): [#3295] align the whole #3205 specification with the silent reply
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4935888543

### F9 - The no-reply check was placed in a `udp-core` test

- PR number: 3297
- Source review ID: 6367615741
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4943050782
- Concern: If #3205 lands first, T4 changed "its `strict` test" for event 5 with an invalid connection ID to expect no reply. The test that #3205 plans for this packet is a `udp-core` unit test of the returned error, which cannot see whether the server sends a reply, and the overlap text also says that this test stays.
- Solution: The overlap text and T4 of the #3295 spec now keep the `udp-core` test on the connection-ID error and check the missing reply in a `udp-server` contract test. The test strategy says that its event-5 tests are contract tests.
- Current-tree verification: Read the Regression Test Strategy of the #3205 spec: its only row for event 5 with an invalid connection ID is the `udp-core` `handle_announce` test, which expects the connection cookie error. Read the #3205 overlap item, the event-5 item of the test strategy and T4 in the #3295 spec: all put the no-reply check in a `udp-server` contract test.
- Resolution reference: docs(issues): [#3295] check the silent reply for event 5 at the udp-server level
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3297#discussion_r4943097726

## Processing Log

- 2026-12-15 19:05 UTC - Started audit for review 6356183280, submitted at 2026-12-15T17:06:38Z. The fixes of F1 to F4 were already in a local commit, not pushed; no reply had been posted.
- 2026-12-15 19:09 UTC - The fix commit is on the pull request. Replied on the three threads between 19:09:11 and 19:09:17 UTC (GitHub times) and resolved them; a GraphQL fetch afterwards showed all three resolved. The reply URLs of F1 to F4 are recorded.
- 2026-12-15 19:16 UTC - Round 2: recorded F5 and F6 from review 6358358388, submitted at 2026-12-15T19:14:17Z. Their fix is committed; no reply had been posted.
- 2026-12-15 19:18 UTC - The round 2 fix commit is on the pull request. Replied on the threads of F5 and F6 at 19:18:44 and 19:18:47 UTC (GitHub times) and resolved them; a GraphQL fetch afterwards showed all five threads of the pull request resolved. The reply URLs are recorded.
- 2026-12-15 19:29 UTC - Round 3: recorded F7 from the follow-up comment of 2026-12-15T19:19:13Z on the thread of F2 and F3. The fix commits are on the pull request; replied at 19:29:09 UTC (GitHub time). The thread was already resolved in round 1. The other two follow-up comments of CodeRabbit confirm that the spec addresses F1 and F5. Its check on the two heads pushed after round 2 was found ended with "Review rate limited", so it did not review those heads.
- 2026-12-15 19:59 UTC - Round 4: recorded F8 from review 6359006428, submitted at 2026-12-15T19:53:24Z. The fix commits are on the pull request; replied at 19:58:47 UTC (GitHub time), ran the validation script and resolved the thread. A GraphQL fetch afterwards showed all six threads resolved.
- 2026-12-16 08:54 UTC - Round 5: recorded F9 from review 6367615741, submitted at 2026-12-16T08:52:47Z. Its fix is committed; no reply had been posted.
- 2026-12-16 08:57 UTC - The round 5 fix commit is on the pull request. Replied at 08:56:58 UTC (GitHub time), ran the validation script and resolved the thread. A GraphQL fetch afterwards showed all seven threads resolved. The reply URL of F9 is recorded.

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
