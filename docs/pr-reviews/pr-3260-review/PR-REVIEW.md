---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3260 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3260>.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3260-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3260-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3260-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The connection id is checked before the event after the move

- PR number: 3260
- Source review ID: 6332108295
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3260#discussion_r4914208452>
- Concern: Today the parser refuses event 5 before the connection cookie is validated. After the check moves to `peer_builder::from_request`, cookie validation runs first, so a packet with event 5 and an invalid cookie gets the cookie error, not today's event error. The spec said the number 5 stays refused with today's reply and did not say for which requests.
- Solution: Valid. The spec now has a design constraint "Order of the checks": the connection id is validated first, a packet with event 5 and an invalid connection id is answered with the connection-id text and counts as a connection-id error, and the event refusal applies to a request with a valid connection id. This is the order `port = 0`, the byte counts and `num_want` already have; no second, earlier event check is added. AC4 and the Regression Test Strategy (a new `handle_announce` row) say the same.
- Current-tree verification: Read `packages/udp-core/src/services/announce.rs`: `handle_announce` calls `self.authenticate(...)` when `validate_cookie` is true, then `peer_builder::from_request`. Read `packages/udp-protocol/src/request.rs`: the `0..=3` check is in `Request::parse_bytes`, before any cookie handling.
- Resolution reference: docs(issues): [#3205] say the connection id is checked before the UDP event
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3260#discussion_r4914413086>

### F2 - The udp-protocol conversion already maps unknown events to None

- PR number: 3260
- Source review ID: 6332108295
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3260#discussion_r4914208458>
- Concern: `From<AnnounceEventBytes> for AnnounceEvent` in `udp-protocol` maps every value other than 1, 2 and 3 to `None`, and `peer_builder::from_request` calls it first. So moving the check into `from_request` does not refuse event 5 unless it reads the raw wire value, and the spec was wrong to say the last domain conversion is the only place that maps `paused` to `None` and that `udp-protocol` holds no tolerance.
- Solution: Valid. The spec now names that conversion, requires the check to read the raw wire value before it, says `udp-protocol` keeps its lossy conversion (so it is not free of leniency), and lists the two UDP places the BEP 21 feature must change. How `udp-protocol` represents `paused` is left open until the BEP 21 design; this issue adds no `Paused` variant there. T5 and the `udp-protocol` test row follow.
- Current-tree verification: Read `packages/udp-protocol/src/announce.rs`: the `From<AnnounceEventBytes>` match ends in `_ => Self::None` and the enum has `Started`, `Stopped`, `Completed`, `None`. Read `packages/udp-core/src/peer_builder.rs`: `from_request` starts with `AnnounceEvent::from(announce_request.event)`.
- Resolution reference: docs(issues): [#3205] say the UDP event check reads the raw wire value
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3260#discussion_r4914413669>

### F3 - The reply text of a refused event changes when the check moves

- PR number: 3260
- Source review ID: 6332108295
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3260#discussion_r4914208473>
- Concern: For event 5 with a valid cookie, a `FromRequestError` goes through the `InvalidAnnounceRequest` path, which sends `Invalid announce request: {source}`, not today's `Invalid request: Invalid announce event`. The reviewer asks for a server-side client-message mapping so that the reply stays unchanged.
- Solution: The observation is valid; the proposed mapping is not applied. The spec no longer promises the old text: it says the reply changes to the `Invalid announce request:` form through the existing path, with a new `FromRequestError` variant that names the field and the refused number. Reason: the `port = 0` issue (#3169) made the same move and accepted the same text change, and the client error text ADR lets a reply text change; a special mapping for one field would keep a parser-era text for a check the parser no longer makes. AC4, T5, the test table and a dated correction under open question 5 follow. The maintainer was told on 2026-12-14 that "the reply text stays"; the hand-over report of this round corrects that, and his ACK of the new head is his review of it.
- Current-tree verification: Read `packages/udp-server/src/error.rs`: `client_message` formats `UdpAnnounceError::InvalidAnnounceRequest { source }` as `Invalid announce request: {source}` and `InvalidRequest` as `Invalid request: {reply_message}`. Read `docs/issues/closed/3169-announce-port-zero-udp-http-parity/ISSUE.md`: "The error text changes from `Invalid request: Port can't be 0` to an `Invalid announce request:`" form.
- Resolution reference: docs(issues): [#3205] say the reply text of a refused UDP event changes
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3260#discussion_r4914414296>

## Processing Log

- 2026-12-14 14:16 UTC - Started audit. Review 6332108295 (`coderabbitai[bot]`, COMMENTED, three inline comments) arrived on the head pushed after a rebase that resolved a conflict on `last-updated-utc`. The earlier `coderabbitai[bot]` comment 7697596171 is a rate-limit notice with no finding. Review 6329855844 is from `claude[bot]`, which is not a listed reviewer: not processed, reported to the maintainer.
- 2026-12-14 14:16 UTC - All three findings checked against the code and found valid. Fixed in three commits, one per finding. F3 is fixed by changing what the spec promises, not by the mapping the reviewer proposed.
- 2026-12-14 14:20 UTC - Pushed the round (three fix commits, the spec log entry and this record) in one push, after checking that no `ACK` named the head it replaced. Replied on the three threads and recorded the reply URLs. The F1 thread was resolved by `coderabbitai[bot]` after the reply; resolved the F2 and F3 threads. GraphQL shows no unresolved thread.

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
