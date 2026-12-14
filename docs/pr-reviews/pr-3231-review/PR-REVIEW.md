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

One row for each independent concern, from the reviews of `coderabbitai[bot]` (review 6303404030) and da2ce7 (reviews 6304130218 and 6305465057), and `coderabbitai[bot]` (reviews 6305709582 and 6305825442).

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
| F9 | review-finding:pr-3231-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3231-f10 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3231-f11 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3231-f12 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3231-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3231-f14 | da2ce7 | Suggestion | metadata | ORIGINAL | NO_ACTION | RESOLVED |
| F15 | review-finding:pr-3231-f15 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3231-f16 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3231-f17 | coderabbitai[bot] | Minor | other | RE_RAISE_OF:F16 | NO_ACTION | SUPERSEDED |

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
- Current-tree verification: `git grep -n -w -e ZeroPort -e PortZero -e announce_port_parity` on this branch finds them only in the spec (and in this record); read the provisional paragraph, M1 and T0 in the spec.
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

### F9 - AC7 cannot hold as written once `Peer`'s address type changes

- PR number: 3231
- Source review ID: 6305465057
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893103596
- Concern: Both named tests build their `Peer` with a `SocketAddr`, so under decision 3 they must change how they build the peer; "pass unchanged" cannot be met.
- Solution: AC7 now says the tests keep their expected values and only the construction of the peer in them changes.
- Current-tree verification: `it_should_serialize_every_field_in_its_json_form` in `packages/primitives/src/peer.rs` builds `peer_addr: SocketAddr::new(..)`; read AC7 in the spec.
- Resolution reference: docs(issues): address review round 3 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893186045

### F10 - D4's opening sentence gives each wire type its own conversion, against decision 5

- PR number: 3231
- Source review ID: 6305465057
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893103616
- Concern: The D4 heading, its opening sentence and the In Scope line read as one conversion per wire type, while decision 5 is one `TryFrom<u16>` in the domain crate.
- Solution: The D4 heading and opening sentence and the In Scope line now name one `TryFrom<u16>` in the domain crate that both protocols call.
- Current-tree verification: Read the D4 heading and first sentence and the In Scope list in the spec.
- Resolution reference: docs(issues): address review round 3 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893186561

### F11 - The log cites a branch commit id

- PR number: 3231
- Source review ID: 6305465057
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893103627
- Concern: The round 2 Processing Log entry names the reviewed head and the stale ACKs by the branch commit id, which a rebase can change.
- Solution: The entry is kept as written, as the skill asks for a pushed log, and a correction entry appended after it names that head by its commit subject.
- Current-tree verification: Read the Processing Log of this record: the correction entry follows the round 2 entry.
- Resolution reference: docs(pr-reviews): [PR 3231] audit review round 3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893186966

### F12 - The recorded grep command fails as written

- PR number: 3231
- Source review ID: 6305465057
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893103635
- Concern: The F5 verification command takes `PortZero` as a revision and fails; as three patterns without `-w` it also matches `PortZeroMetricsPolicyConfiguration`.
- Solution: The F5 verification now gives `git grep -n -w -e ZeroPort -e PortZero -e announce_port_parity`, and a log entry records the change.
- Current-tree verification: Ran `git grep -n -w -e ZeroPort -e PortZero -e announce_port_parity` on this branch: matches only in the spec and in this record.
- Resolution reference: docs(pr-reviews): [PR 3231] audit review round 3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893187359

### F13 - Three sentences still read as before the decisions

- PR number: 3231
- Source review ID: 6305465057
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893103648
- Concern: "The plan keeps it" reads as `NonZeroU16`; the ADR line still waits for answers to D2 and D3; the wide-reach risk still offers option B or C.
- Solution: D1 now says "The plan keeps D1"; the ADR line says decision 3 is a newtype as ADR rule 9 asks and sets no new pattern, so no ADR; the risk names decision 3 (option C).
- Current-tree verification: Read the end of D1, the Architectural Decisions list and the wide-reach risk in the spec.
- Resolution reference: docs(issues): address review round 3 of the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893187857

### F14 - Give decisions 3 to 9 a source a reader can open

- PR number: 3231
- Source review ID: 6305465057
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893103665
- Concern: Decisions 3 to 9 cite only a session chat, which no reader can open.
- Solution: A checkable source needs a comment by the maintainer on this pull request listing decisions 3 to 9; the agent cannot write it. The maintainer is asked; when the comment exists, the decision table cites its URL.
- Current-tree verification: Read the decision table in Background: its source column cites the session chat only.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4911987911
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4911987911

### F15 - The REST address is not pinned independently

- PR number: 3231
- Source review ID: 6305709582
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893285909
- Concern: The REST torrent resource test builds its expected peer with the same `from_domain_peer` it checks, so a wrong `Display` of the new address type could pass it while changing the REST address; the JSON test checks serialization, not `Display`.
- Solution: AC7 and T3 now add a REST adapter test that asserts literal `peer_addr` strings for an IPv4 and an IPv6 peer, written in the test and not computed by `from_domain_peer`.
- Current-tree verification: `torrent_resource_should_be_converted_from_torrent_info` in `packages/rest-api-runtime-adapter/src/v1/conversion.rs` expects `from_domain_peer(sample_peer())`; no REST test asserts a literal address string; read AC7 and T3 in the spec.
- Resolution reference: docs(issues): pin literal REST peer addresses in the peer port spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893345753

### F16 - The round 2 log entry still holds a branch commit id

- PR number: 3231
- Source review ID: 6305709582
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893285920
- Concern: The F11 correction kept the round 2 entry as written, so the record still holds a PR-branch commit id, which the open-pull-request commit-id check reports.
- Solution: The round 2 entry is rewritten in place: the commit id is replaced by the commit subject. A correction entry records the rewrite. The commit-id check now prints nothing.
- Current-tree verification: Ran the commit-id check of the open-pull-request skill against `torrust/develop`: empty output.
- Resolution reference: docs(pr-reviews): [PR 3231] audit review round 4
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893346065

### F17 - The two skills disagree on rewriting a pushed log entry

- PR number: 3231
- Source review ID: 6305709582
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893285920
- Concern: A follow-up on the F16 thread (comment https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893368025, review 6305825442; the thread is cited by its root comment because GitHub attaches every reply to the root), reviewed at the commit "docs(pr-reviews): [PR 3231] audit review round 4": F16's reply URL was still a placeholder, the validator had not run, and process-pr-review (restore a rewritten log entry) conflicts with open-pull-request (no branch commit id in a durable record).
- Solution: No change in this PR. The placeholder was replaced in the next commit, "docs(pr-reviews): [PR 3231] record the round 4 replies", after the validator passed. Reconciling the two skills changes agent files, which a review finding cannot ask for here; the maintainer is told.
- Current-tree verification: `grep -c pending` on this record prints 0; the validator reports 0 failures; the commit-id check prints nothing.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893387976
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893387976

## Processing Log

- 2026-12-11 17:37 UTC - Started audit before the first reply. Review 6303333610 by `claude[bot]` is a notice that automated review is disabled for forks, from an account that is not a listed reviewer; not processed, and the maintainer is told. CodeRabbit comment 7628976701 is its "review in progress" placeholder and carries no finding.
- 2026-12-11 17:41 UTC - Fix and audit pushed (after "docs(pr-reviews): [PR 3231] add review audit record"); replied to F1 and recorded its reply URL. The thread is resolved after the validator runs.
- 2026-12-11 18:29 UTC - Round 2: da2ce7 approved head "docs(pr-reviews): [PR 3231] record the round 1 reply" (review 6304130218) with seven non-blocking findings, F2 to F8. Fixes and audit pushed (after "docs(pr-reviews): [PR 3231] audit review round 2"); replied to F2 to F7 on their threads and to F8 (a review-body finding, no thread) in a PR conversation comment; recorded the reply URLs. This push makes the ACKs of josecelano and da2ce7 on that head stale; the maintainer is told.
- 2026-12-11 19:58 UTC - Correction (F11): the round 2 entry above names a head by its branch commit id. That head is the commit "docs(pr-reviews): [PR 3231] record the round 1 reply"; both the approved head and the head whose ACKs went stale are that commit. The entry is kept as written.
- 2026-12-11 19:58 UTC - Round 3: da2ce7 approved the head "docs(issues): record the maintainer's decisions on the peer port spec" (review 6305465057) with six non-blocking findings, F9 to F14. F5's verification command is corrected in place (F12). F14 needs a comment by the maintainer and stays open. Fixes and audit pushed (after "docs(pr-reviews): [PR 3231] audit review round 3"); replied on each thread and recorded the reply URLs. This push makes the ACKs of josecelano and da2ce7 on that head stale; the maintainer is told.
- 2026-12-11 20:11 UTC - Correction (F16): the round 2 entry was rewritten in place. Its two branch commit ids were replaced by the commit subject "docs(pr-reviews): [PR 3231] record the round 1 reply" and by "that head", because the open-pull-request skill forbids a PR-branch commit id in a durable record. This supersedes the F11 correction's choice to keep the entry as written.
- 2026-12-11 20:11 UTC - Round 4: `coderabbitai[bot]` review 6305709582 with two findings, F15 and F16, both fixed. Fixes and audit pushed (after "docs(pr-reviews): [PR 3231] audit review round 4"); replied on each thread and recorded the reply URLs.
- 2026-12-11 20:18 UTC - Round 5: `coderabbitai[bot]` review 6305825442 is a follow-up on the F16 thread, recorded as F17 (re-raise, no change). The conflict between the process-pr-review and open-pull-request skills goes to the maintainer.
- 2026-12-14 11:05 UTC - Correction (F14): the F14 detail entry above, written in round 3, says a maintainer comment on the pull request is needed and the decision table will cite its URL. On 2026-12-14 the maintainer decided otherwise, in the session chat, and asked for this docs PR to record it: git is the source of truth, so the decision table in `docs/issues/open/3254-peer-port-nonzero-domain-type/ISSUE.md` is the record of decisions 3 to 9, and a GitHub comment is at most a pointer. F14 is closed as NO_ACTION with that reason; the thread has the reply cited in the Reply URL field and is resolved. The maintainer's approval of this audit update is chat-only: the process-pr-review skill asks for a durable comment URL as long-term evidence, and merging this PR is the durable confirmation. The F14 detail entry is kept as written, apart from its Resolution reference and Reply URL, which now cite the new reply; the earlier reply is https://github.com/torrust/torrust-tracker/pull/3231#discussion_r4893188291.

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
