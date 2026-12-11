---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3231-review/PR-REVIEW.md. -->

# PR #3231 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3231.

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

One row for each independent concern, from the reviews of `coderabbitai[bot]` (review 6303404030) and da2ce7 (review 6304130218).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3231-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3231-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3231-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3231-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3231-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3231-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3231-f7 | da2ce7 | Suggestion | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3231-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The UDP manual scenario cannot use the tracker client

- PR number: 3231
- Source review ID: 6303404030
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4891445908
- Concern: Scenario M1 offered the tracker client for a UDP announce with port 0, but the client refuses port 0 before sending; and since #3169 the check runs after authentication, so the announce needs a valid connection id.
- Solution: M1 now uses a packet tool that sends a BEP 15 connect request, takes the connection id, then sends the announce with `port = 0`, as the #3169 evidence (V2 recheck) does with Python's standard library.
- Current-tree verification: `parse_non_zero_port` in `console/tracker-client/src/console/clients/unified/udp.rs` bails on port 0; read scenario M1 in `docs/issues/drafts/peer-port-nonzero-domain-type/ISSUE.md`.
- Resolution reference: docs(issues): use a packet tool for the UDP port 0 manual check
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4891536393

### F2 - The REST API's `peer_addr` and `Peer`'s JSON are not kept unchanged

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892008395
- Concern: Under D2 option B or C a new address type could change the REST torrent resource's `peer_addr` string or `Peer`'s derived JSON, and no criterion would fail.
- Solution: Out of Scope now names the REST `peer_addr` and `Peer`'s JSON as outputs kept unchanged (same `Display` and `Serialize` as `SocketAddr`, IPv6 brackets included); T3 and the new AC7 check them with the existing tests.
- Current-tree verification: `packages/rest-api-runtime-adapter/src/v1/conversion.rs` builds `peer_addr` with `value.peer_addr.to_string()`; `it_should_serialize_every_field_in_its_json_form` in `packages/primitives/src/peer.rs` pins `"peer_addr": "126.0.0.1:8080"`; read Out of Scope, T3 and AC7 in the spec.
- Resolution reference: docs(issues): address review round 2 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892076755

### F3 - AC1 and AC3 cannot be checked as written

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892008404
- Concern: AC1 read literally forces a rewrite of the tracker client's `NonZeroU16` fallback to its local port, and AC3's "does not compile" names no check.
- Solution: AC1 now says `Port::new` takes a `u16` parameter and the client checker still replaces a missing or 0 port with its local port; AC3 asks for a `compile_fail` doctest.
- Current-tree verification: `console/tracker-client/src/console/clients/udp/checker.rs` uses `params.port.and_then(NonZeroU16::new).unwrap_or(local_port)`; read AC1 and AC3 in the spec.
- Resolution reference: docs(issues): address review round 2 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892077239

### F4 - `Port::new` is not a `const fn` today

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892008411
- Concern: D1 said `Port::new` "stays" a `const fn`, but today it is a plain `pub fn`.
- Solution: D1 now says it becomes a `const fn` and that it is a plain `pub fn` today.
- Current-tree verification: `packages/udp-protocol/src/common.rs` declares `pub fn new(v: NonZeroU16)`; read D1 in the spec.
- Resolution reference: docs(issues): address review round 2 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892077660

### F5 - Names from the unmerged #3169 branch cannot be checked from the tree

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892008416
- Concern: The error names, the parity test path and the "V2 recheck" come from the unmerged #3169 branch and are on neither `develop` nor the #3169 spec.
- Solution: The spec marks these names as provisional under "The problem today" and in M1, and T0 re-checks them when #3169 merges. The F1 Solution of this audit names the same V2 recheck; it is left as written (an audit row is not rewritten) and this row records that it is provisional.
- Current-tree verification: `git grep ZeroPort PortZero announce_port_parity` on this branch finds them only in the spec; read the provisional paragraph, M1 and T0 in the spec.
- Resolution reference: docs(issues): address review round 2 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892078061

### F6 - The closed-issue crate stops building after D1

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892008431
- Concern: The manual-verification crate in the closed issue folder depends on `packages/udp-protocol` by path and will stop building after D1.
- Solution: The spec says so next to the twelfth call site, as expected and not a regression.
- Current-tree verification: Its `Cargo.toml` depends on `udp-protocol` by path and calls `Port::new(NonZeroU16::new(6881)...)`; read the sentence after the call-site table in the spec.
- Resolution reference: docs(issues): address review round 2 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892078483

### F7 - Give the recorded decision its date and source

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892008437
- Concern: The maintainer's decision is recorded with neither a date nor a source, unlike the #3169 spec's decision table.
- Solution: Background now holds a decision table with the date (2026-12-11, time not recorded), the decisions and their source (session chat of the #3169 implementation session), and says no GitHub comment holds them.
- Current-tree verification: Read the decision table in Background of the spec.
- Resolution reference: docs(issues): address review round 2 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4892078958

### F8 - The description's Files list omits the audit record

- PR number: 3231
- Source review ID: 6304130218
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#pullrequestreview-6304130218
- Concern: The PR description lists only the spec under Files, and the merge tool copies the description into the merge commit.
- Solution: The PR description now also lists `docs/pr-reviews/pr-3231-review/PR-REVIEW.md`; the description is not in the tree, so no commit fixes it.
- Current-tree verification: Read the Files section of the PR description through the REST API after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3231#issuecomment-7630632228
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#issuecomment-7630632228

## Processing Log

- 2026-12-11 17:37 UTC - Started audit before the first reply. Review 6303333610 by `claude[bot]` is a notice that automated review is disabled for forks, from an account that is not a listed reviewer; not processed, and the maintainer is told. CodeRabbit comment 7628976701 is its "review in progress" placeholder and carries no finding.
- 2026-12-11 17:41 UTC - Fix and audit pushed (after "docs(pr-reviews): [PR 3231] add review audit record"); replied to F1 and recorded its reply URL. The thread is resolved after the validator runs.
- 2026-12-11 18:29 UTC - Round 2: da2ce7 approved head 7af3ec0a7 (review 6304130218) with seven non-blocking findings, F2 to F8. Fixes and audit pushed (after "docs(pr-reviews): [PR 3231] audit review round 2"); replied to F2 to F7 on their threads and to F8 (a review-body finding, no thread) in a PR conversation comment; recorded the reply URLs. This push makes the ACKs of josecelano and da2ce7 on 7af3ec0a7 stale; the maintainer is told.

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
