---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3236 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3236.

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

Review 6304312726 (`da2ce7`, CHANGES_REQUESTED) has four inline comments, F1 to F4; its body only lists
them. A separate PR conversation comment by `da2ce7`, a hardening observation that asks for no change
here, adds no row; the Processing Log records it.
Review 6305141518 (`da2ce7`, APPROVED) has one inline comment, F5, and one finding in its body
with no thread, F6.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3236-f1 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3236-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3236-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3236-f4 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3236-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3236-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The ADR amendment says no client is known to send port 0, but the spec records one

- PR number: 3236
- Source review ID: 6304312726
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892150329
- Concern: The amendment entry of 2026-12-11 said no tolerance is registered "because no client is known to send port 0", while the issue spec (Evidence on real clients) cites a libtorrent bug report (Deluge 1.3.15) of `port=0` on IPv6 announces. Rule 3 of the ADR counts such a report as evidence, so the sentence stated the opposite of the record. The spec's Risks line said "No such client is known".
- Solution: The amendment entry and the inventory row for `port` now name the report (libtorrent through Deluge 1.3.15, `port=0` on IPv6 announces, not verified against the client source), say it describes a client bug in an old version and not a client that needs port 0, and the amendment states the bounded effect: HTTP now answers those IPv6 announces with a failure reason, and UDP already refused them. The spec's Risks line and the first sentence of its evidence section say the same. The wording keeps "not verified against the client source" from the spec instead of the suggested claim about the share of clients, which nothing measured.
- Current-tree verification: `grep -c 'no client is known to send port 0'` on the ADR prints 0 and `grep -c 'No such client is known'` on the spec prints 0; the ADR row and amendment and the spec's Risks line name the libtorrent report.
- Resolution reference: docs(adrs): name the libtorrent report of port 0 in the tolerance record
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892274557

### F2 - The UDP `handle_announce` errors doc omits port 0

- PR number: 3236
- Source review ID: 6304312726
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892150342
- Concern: The `# Errors` list of `AnnounceService::handle_announce` in `packages/udp-core/src/services/announce.rs` named the cookie, the negative byte counts and the whitelist, but not the port-zero refusal that its HTTP counterpart names.
- Solution: Added the line "The announced port is 0." to that list.
- Current-tree verification: `grep -n 'The announced port is 0' packages/udp-core/src/services/announce.rs` prints the line inside the `# Errors` list of `handle_announce`.
- Resolution reference: docs(udp-core): name the port-zero refusal in the announce handler errors
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892275099

### F3 - The progress log counts three assertions where the helper has two

- PR number: 3236
- Source review ID: 6304312726
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892150353
- Concern: A progress-log entry of the spec said the parity helper keeps "the two announces and their three assertions together for each port"; the helper holds two assertions per port (HTTP and UDP), and three is the number of ports.
- Solution: The entry now says "the two announces and their two assertions (HTTP and UDP) together for each of the three ports".
- Current-tree verification: `grep -c 'three assertions'` on the spec prints 0, and the entry of 2026-12-11 17:44 UTC carries the corrected text.
- Resolution reference: docs(adrs): name the libtorrent report of port 0 in the tolerance record
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892275561

### F4 - The parity test repeats the shared UDP handshake

- PR number: 3236
- Source review ID: 6304312726
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892150360
- Concern: `udp_announce_verdict` in `tests/protocol/announce_port_parity.rs` repeated the connect handshake and announce request that `tests/common/udp_requests.rs` already compiles into the binary; the shared builder refused port 0 only because it used `Port::new(NonZeroU16::new(port).expect(..))`.
- Solution: The shared `announce_request` builder now builds the port with `Port(port.into())`, with a comment saying why, and `udp_announce_verdict` matches on `common::udp_announce(..)`. The parity test file no longer builds a connect or an announce request itself.
- Current-tree verification: `grep -n 'common::udp_announce\|ConnectRequest' tests/protocol/announce_port_parity.rs` prints only the `common::udp_announce` call; `cargo test --test protocol-announce-port-parity` reports 1 passed; the pre-push hook (the full test suite) passed on the push that carried the change.
- Resolution reference: test(tracker): reuse the shared UDP handshake in the announce port parity test
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892276090

### F5 - The ADR has a banner per patch instead of the one-line amendment banner

- PR number: 3236
- Source review ID: 6305141518
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892832918
- Concern: `develop` now holds the rule for maintaining ADRs (`docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`, merged after this branch's base). Its rule 2 asks for one one-line banner under the title instead of a banner per patch, and its rule 1 asks a patch pull request to say in its description why the decision still stands. The banner this branch added was the third of its kind, and the description did not say why. Not blocking.
- Solution: The three dated banners under the ADR's title became the single line `> Amended: see [Amendments](#amendments).`; the `Amendments` section, which already held the three notes, is unchanged. The pull request description (edited, no push) now says the patch only applies rules 6 and 7 to `port`, so the core decision still stands.
- Current-tree verification: `grep -c '^> '` on the ADR prints 1, the one-line banner; the live description's ADR line contains "in-place patch: the ADR's core decision still stands".
- Resolution reference: docs(adrs): use the one-line amendment banner in the inbound tolerance ADR
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3236#discussion_r4892881808

### F6 - A reply calls the conversation comment "audit finding F5", which the audit does not have

- PR number: 3236
- Source review ID: 6305141518
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3236#pullrequestreview-6305141518
- Concern: Reply 7631109682 called the hardening observation "audit finding F5", but the audit record had no such row and said the comment adds none, so a reader following the label found nothing.
- Solution: Edited reply 7631109682 (no push) to remove the label and to say it was edited. The identifier F5 is now used in this record for the banner finding of review 6305141518, not for that comment.
- Current-tree verification: the live body of https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631109682 no longer calls the comment an audit finding; its last paragraph says the label was removed.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7632297515
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7632297515

## Processing Log

- 2026-12-11 18:45 UTC - Started audit for review 6304312726 (`da2ce7`, CHANGES_REQUESTED at the head it reviewed), after pushing the three fix commits and before any reply; recorded F1 to F4.
- 2026-12-11 18:45 UTC - Replied on the four threads of review 6304312726 and resolved them; recorded the reply URLs.
- 2026-12-11 18:47 UTC - `da2ce7` posted a PR conversation comment after review 6304312726, https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631029067: a hardening observation about the UDP ban counting connection-id errors from unproven source addresses. In its own words it does not change the review and was not introduced by this pull request, and it leaves a follow-up issue to the maintainers, so it adds no finding row. Replied in https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631109682 that it needs no change here; `git diff --stat torrust/develop...HEAD -- packages/udp-server/src/banning` prints nothing. The maintainer was told in the session chat.
- 2026-12-11 19:35 UTC - Review 6305141518 (`da2ce7`, APPROVED at the head it reviewed) raised F5 and F6. Pushed the banner commit, edited the pull request description and reply 7631109682, replied on the F5 thread and resolved it, and replied to F6 in the PR conversation; recorded F5 and F6. The `ACK` comments of `josecelano` and `da2ce7` name the head before the banner commit, so they are stale.
- 2026-12-11 21:17 UTC - Rebased the branch on `develop` at the maintainer's request, after the pull request for issue #3173 (`num_want`) merged and conflicted with it. Four conflicts, each resolved by keeping both sides: the `FromRequestError` variants in `packages/udp-core/src/peer_builder.rs`, the `# Errors` list of the UDP `handle_announce`, the tests next to the `numwant` test in `packages/http-core/src/services/announce.rs`, and the inventory rows and `Amendments` entries of the inbound tolerance ADR (the `num_want` row and entry from `develop`, the `port` row and entry from this branch). The `ACK` comments of `josecelano` and `da2ce7` name the head before the rebase, so they are stale.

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
