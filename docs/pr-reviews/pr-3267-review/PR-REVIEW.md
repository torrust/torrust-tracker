---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3267 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3267.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3267-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3267-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3267-f3 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3267-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3267-f5 | coderabbitai[bot] | Minor (inferred) | maintainability | RE_RAISE_OF:F3 | FIXED | RESOLVED |
| F6 | review-finding:pr-3267-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3267-f7 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3267-f8 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The partial-seed gauge can stay too high when a swarm is removed

- PR number: 3267
- Source review ID: 6332316471
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914368807
- Concern: Cleanup can check that a swarm is empty and remove it after an announce added a partial seed. The announce emits `PeerAdded`; cleanup emits only `TorrentRemoved` (`packages/swarm-coordination-registry/src/swarm/registry.rs` lines 287-299). A gauge driven only by peer events then stays too high.
- Solution: Read `Registry::remove_peerless_torrents`: the swarm lock is released between the emptiness check and the removal, so the ordering is possible by reading. It was not reproduced, and it would affect the existing `peer_role` gauges too, so it is not introduced by this feature. The spec now records it as a design constraint, a risk and an unverified point; T9 first confirms or refutes it with a test and, if it is real, waits for its fix in a separate issue. No new event is added. Update of 2026-12-15 (finding F8): issue #3290 later reproduced the race, and the spec now says so and makes T9 depend on its fix instead of testing the ordering first.
- Current-tree verification: Read `packages/swarm-coordination-registry/src/swarm/registry.rs` lines 281-300 and `handle_torrent_removed` in `statistics/event/handler.rs`; read the new constraint, the T9 row, the risk and the "What could not be verified" entry in the spec.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914480603

### F2 - T3 does not build the exhaustive matches on the event

- PR number: 3267
- Source review ID: 6332316471
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914368821
- Concern: Adding `AnnounceEvent::Paused` makes the coordinator match (`coordinator.rs` lines 35-41) and the benchmark helper match (`packages/http-core/benches/helpers/util.rs` lines 189-194) non-exhaustive, and the T3 test does not compile those targets.
- Solution: T3 now says the same commit adds the arm to every exhaustive match outside `primitives`, names both places and what `Paused` does in the coordinator, and is verified with `cargo check --workspace --all-targets` as well as the package test.
- Current-tree verification: `grep -rn "AnnounceEvent::" --include=*.rs packages` shows the two matches at the lines the finding names; read the T3 row.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914481180

### F3 - Commit points and the maintainer review gate disagree

- PR number: 3267
- Source review ID: 6332316471
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914368837
- Concern: The table lets T3 to T9 commit after the test design review, while the closing paragraph waits for maintainer review until the final increment of each pull request; the `create-issue` skill puts the maintainer review before final verification, commit or pull request.
- Solution: The paragraph under the table now says the T3 to T9 commits are local commits that each follow their own test design review and are not pushed on their own, and that the session stops for maintainer review after the final increment of each pull request, before the final verification, the push and the pull request. The per-increment commits stay, as `docs/templates/ISSUE.md` asks ("Commit each reviewed test-design increment before starting the next").
- Current-tree verification: Read lines 220-224 of `.claude/skills/create-issue/SKILL.md`, the Commit Points guidance of `docs/templates/ISSUE.md`, and the paragraph under the Commit Points table in the spec.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914481755

### F4 - M3 cannot show UDP event 4 with the default log level

- PR number: 3267
- Source review ID: 6332316471
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914368851
- Concern: M3 confirms event 4 from the tracker log, but UDP requests are logged at debug level and the default level is info (`packages/udp-server/src/handlers/mod.rs` line 92, `packages/configuration/src/v3_0_0/logging.rs` lines 35-36).
- Solution: The setup now runs the tracker with `trace_filter = "debug"` and reads the event from a packet capture (the 32-bit event at offset 80 of the UDP announce, the `event=` parameter over HTTP), with the capture command and decoded values recorded in the evidence. M2 reads the capture and the log.
- Current-tree verification: Read `packages/udp-server/src/handlers/mod.rs` line 92 (`tracing::debug!("Handling Packets: ...")`) and `default_trace_filter` (`Threshold::Info`); offset 80 is the BEP 15 announce layout quoted in the evidence of issue 3205; read the setup list and the M2 row.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914482342

### F5 - The final increment's commit still has no maintainer review gate

- PR number: 3267
- Source review ID: 6332494747
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#pullrequestreview-6332494747
- Concern: In its reply comment 4914506048 on the F3 thread (a reply is not a thread root, so this entry cites its review) the reviewer withdrew the request for a maintainer review before every T3 to T9 commit, and said the paragraph still lacks the gate the `create-issue` skill asks for: maintainer review before the commit of the final increment.
- Solution: The paragraph under the Commit Points table now says the session stops for maintainer review before it commits the final increment of each pull request, and so before the final verification, the push and the pull request. The earlier local commits stay.
- Current-tree verification: Read lines 223-224 of `.claude/skills/create-issue/SKILL.md` ("Stop for maintainer review after the final increment before final verification, commit, or pull request") and the paragraph under the Commit Points table in the spec.
- Resolution reference: docs(issues): gate the final increment's commit on maintainer review in the BEP 21 draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4914604437

### F6 - The partial-seed gauge is wrong after the statistics listener skips events

- PR number: 3267
- Source review ID: 6351379720
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4929657092
- Concern: A statistics listener that falls more than 65,536 events behind skips events and continues without replay. A skipped `PeerAdded` leaves the proposed gauge too low. The fix of #3290 does not cover this path. The reviewer asks the spec to define how the gauge is reconciled after event loss.
- Solution: Confirmed by reading: the channel capacity is 65,536 and the listener logs a warning on `RecvError::Lagged` and continues. The existing `peer_role` gauges have the same limit, so it is not introduced by this feature. The spec records it as a design constraint and a risk, says the REST values are not affected, has T9 document the limit, and puts the reconciliation of all event-built gauges to the maintainer as an open question with a recommendation (a separate issue). It does not define a reconciliation for the new gauge alone: that would be a design decision the maintainer has not taken, and it would leave the new gauge inconsistent with the gauges beside it. Update of 2026-12-15: the maintainer decided that the limit is accepted and no gauge is reconciled, extending his decision of 2025-05-05 (issue #1449) to gauges; the spec cites it and the open question is removed. A separate pull request records it in an ADR.
- Current-tree verification: Read `CHANNEL_CAPACITY` in `packages/events/src/broadcaster.rs` and `handle_receive_error` in `packages/swarm-coordination-registry/src/statistics/event/listener.rs`; read the new constraint, risk and open question in the spec.
- Resolution reference: docs(issues): address review round 3 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4929747735

### F7 - The Transmission image for M4 needs a version with the RPC field

- PR number: 3267
- Source review ID: 6351379720
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4929657108
- Concern: M4 reads `tracker_stats.downloader_count` over Transmission's RPC, which Transmission added in 4.1.0; the setup did not require such a version.
- Solution: The setup now requires Transmission 4.1.0 or later and says why. The spec named no Transmission version before, so any version was allowed.
- Current-tree verification: Read Transmission's `docs/rpc-spec.md` at commit `4c99ee734`: the 4.1.0 section lists the new `torrent_get` field `tracker_stats.downloader_count`. Read the setup list of the verification plan in the spec.
- Resolution reference: docs(issues): address review round 3 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4929748227

### F8 - The F1 entry does not record the later verification

- PR number: 3267
- Source review ID: 6351379720
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4929657120
- Concern: The F1 entry still says the race was not reproduced and T9 tests it first, while the spec now says issue #3290 reproduced it and T9 depends on its fix. The reviewer asks for a dated update that leaves the processing log unchanged.
- Solution: The Solution of F1 has a dated note with the later result. The processing log entries of 2026-12-14 are unchanged.
- Current-tree verification: Read the F1 entry and the spec's constraint and T9 row.
- Resolution reference: docs(pr-reviews): record the findings of review round 3 of PR 3267
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4929748712

## Processing Log

- 2026-12-14 14:19 UTC - Started audit. Recorded round 1 (F1 to F4) from CodeRabbit review 6332316471, before any reply. The threads are `OPEN` and the reply URLs are `NA` until the fix is pushed and the replies are posted. A review from `claude[bot]` (6332158916) is on the pull request; that login is not a listed reviewer, so it was not processed and the maintainer was told.
- 2026-12-14 14:25 UTC - Pushed the round 1 fix and the audit, then replied on the four threads and resolved F1, F2 and F3. The F4 thread was already resolved when the threads were listed after the replies (not by this session). Recorded the reply URLs and the thread states.
- 2026-12-14 14:29 UTC - Round 2: CodeRabbit review 6332494747 answered the F3 reply and re-raised the commit gate for the final increment (F5). Fixed in the spec. The F3 thread shows as resolved; the F5 reply goes on the same thread after the push, and its URL is `NA` until then.
- 2026-12-14 14:33 UTC - Pushed the round 2 fix and replied to F5 on the F3 thread; the thread is resolved. Recorded the reply URL.
- 2026-12-14 14:34 UTC - Correction: the F5 entry first gave the reply comment (`discussion_r4914506048`) as its Source URL, and the validator refused it because a reply is not a thread root. The Source URL is now the review that carries the reply.
- 2026-12-15 12:54 UTC - Round 3, after the push of 2026-12-15 that linked issue #3290 and recorded the 4.0.0 decision: CodeRabbit review 6351379720, three findings (F6 to F8). Fixed in the spec and in this record. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies.
- 2026-12-15 12:58 UTC - Pushed the round 3 fixes and this record, then replied on the three threads and resolved F6. The F7 and F8 threads were already resolved when the threads were listed after the replies (not by this session). Recorded the reply URLs and the thread states.
- 2026-12-15 15:31 UTC - F6: CodeRabbit (comment 4929764232) confirmed that the spec documents the limit but did not count the finding as addressed while the reconciliation was undecided. The maintainer has now decided it in this session (accept the limit, no reconciliation). Recorded in the spec and in the F6 entry; the reply follows the push.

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
