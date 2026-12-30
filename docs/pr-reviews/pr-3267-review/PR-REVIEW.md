---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- cspell:ignore downloaders -->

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
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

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
| F9 | review-finding:pr-3267-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3267-f10 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3267-f11 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3267-f12 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3267-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3267-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3267-f15 | da2ce7 | Nit | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3267-f16 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3267-f17 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3267-f18 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3267-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3267-f20 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3267-f21 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3267-f22 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3267-f23 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3267-f24 | da2ce7 | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3267-f25 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3267-f26 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3267-f27 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3267-f28 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3267-f29 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F30 | review-finding:pr-3267-f30 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3267-f31 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3267-f32 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3267-f33 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F34 | review-finding:pr-3267-f34 | da2ce7 | Nit | metadata | ORIGINAL | NO_ACTION | NON_RESOLVABLE |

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
- Solution: Confirmed by reading: the channel capacity is 65,536 and the listener logs a warning on `RecvError::Lagged` and continues. The existing `peer_role` gauges have the same limit, so it is not introduced by this feature. The spec records it as a design constraint and a risk, says the REST values are not affected, has T9 document the limit, and puts the reconciliation of all event-built gauges to the maintainer as an open question with a recommendation (a separate issue). It does not define a reconciliation for the new gauge alone: that would be a design decision the maintainer has not taken, and it would leave the new gauge inconsistent with the gauges beside it. Update of 2026-12-15: the maintainer decided that the limit is accepted and no gauge is reconciled, extending his decision of 2025-05-05 (issue #1449) to gauges; the spec cites it and the open question is removed. A separate pull request records it in an ADR. Round 3 itself was fixed in the commit "docs(issues): address review round 3 of the BEP 21 partial seeds draft spec"; the Resolution reference names the commit that closed the concern (finding F18).
- Current-tree verification: Read `CHANNEL_CAPACITY` in `packages/events/src/broadcaster.rs` and `handle_receive_error` in `packages/swarm-coordination-registry/src/statistics/event/listener.rs`; read the new constraint, risk and open question in the spec. Update of 2026-12-22 (finding F18): read the constraint and the risk again after the decision; the open question is gone, and the constraint links the ADR on lost statistics events.
- Resolution reference: docs(issues): accept the event-loss limit of the gauge in the BEP 21 draft spec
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

### F9 - The project's own scrape reader refuses an unknown key

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086776
- Concern: The spec says a reader that does not know `downloaders` ignores it, as the reason for having no setting (question 8.1), and lines 209 and 669 rest on the same reading. `parse_bencoded_file` in `http-protocol` returns `InvalidFileField` for any other key, and `torrust-tracker-client` (its `scrape` command and the HTTP scrape of its checker) uses it, as does release 3.0.0; a client built before T6 fails on every HTTP scrape of a tracker that returns the key. The reviewer asks to state the exception in question 8.1 and the strict-parser risk, and to plan a line in the 4.0.0 release notes.
- Solution: Question 2 now names this project's reader as the known exception and says the 4.0.0 release notes must tell users to update the client with the tracker; question 8.1 and the strict-parser risk say the same, and T10 has the release-notes line. The design stays.
- Current-tree verification: Read `parse_bencoded_file` in `packages/http-protocol/src/v1/responses/scrape/deserialization.rs` (the `else` branch returns `InvalidFileField`), `scrape_command` in `console/tracker-client/src/console/clients/unified/http.rs` (it bails with "unrecognized scrape response from tracker"), and `git grep InvalidFileField v3.0.0`; read question 2, question 8.1, T10 and the risk in the spec.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018108332

### F10 - The update place is guarded by a role comparison that a partial seed never changes

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086794
- Concern: The spec says the coordinator moves `downloaders` in the same places as `complete` and `incomplete`, "so the counters cannot drift apart". On update those move only when the role changes, and a partial seed and a downloader are both `Leecher`, so a counter moved there misses their transitions; `update_peer_connection_gauges` has the same guard for the gauge of T9.
- Solution: The design constraint now says the same three functions, with a comparison of its own on update, outside the role check, and names both guards; T4 and T9 say so too.
- Current-tree verification: Read `update_metadata_on_update` in `packages/swarm-coordination-registry/src/swarm/coordinator.rs` (`if previous_announce.role() != new_announce.role()`) and `update_peer_connection_gauges` in `statistics/event/handler.rs` (`if old_peer.role() != new_peer.role()`); read the constraint, T4 and T9.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018108837

### F11 - The check of T4 does not build the code that T4 breaks

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086811
- Concern: A new `SwarmMetadata` field breaks every struct literal and every call to the derived positional `new` in the workspace, among them library code in the benchmark package and the parity test helpers, while T4 only tests two packages. All the fields are `u32`, so a wrong argument order compiles. T8's conversions are in `rest-api-runtime-adapter`, which neither T8 nor the Automatic Checks name.
- Solution: T4 now updates every literal and positional call in the same commit, says the argument order is checked by hand, and adds `cargo check --workspace --all-targets`; question 2 names the positional calls. T8 and the Automatic Checks name `torrust-tracker-rest-api-runtime-adapter`.
- Current-tree verification: Listed the `SwarmMetadata { .. }` literals and `SwarmMetadata::new(` calls with `grep -rnE` over the workspace (among them `packages/torrent-repository-benchmarking/src/entry/single.rs`, `tests/common/http_requests.rs` and `tests/common/udp_requests.rs`); read the `Constructor` derive in `packages/primitives/src/swarm_metadata.rs` and the conversions in `packages/rest-api-runtime-adapter/src/v1/conversion.rs`; read T4, T8, question 2 and the Automatic Checks.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018109296

### F12 - No manual scenario reads the gauge, yet the capture waits for it

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086820
- Concern: M1 to M5 read the scrapes, the REST resource and a client's RPC, not the metrics endpoint, so AC11 has no manual check; and T12 depends on T9, which waits for the fix of #3290, so the capture waits for a metric it never reads. M5 could also say that `downloaders` goes down when the second file completes.
- Solution: New scenario M6 reads the partial-seed gauge and the `peer_role` gauges from the metrics endpoint through three state changes and is run with T9; T12 no longer depends on T9. M5 now expects `downloaders` down by one on completion.
- Current-tree verification: Read the M1 to M6 rows, T9 and T12 in the spec.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018109720

### F13 - The T5 cases already exist once #3205 is merged, with the opposite expectation

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086827
- Concern: The Regression Test Strategy of #3205 adds `paused` to the `http-core` table and wire event 4 to `udp-core`, both expecting the domain `None`, so T5 changes two expectations instead of adding two cases; saying so keeps the implementer from reading the red tests as a regression.
- Solution: T5 now says the tests of #3205 already have both cases expecting `None`, that T5 changes those two expectations, and that their failure is expected.
- Current-tree verification: Read the Regression Test Strategy table of `docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md` (the `http-core` row with `paused` and the `udp-core` row with wire event 4, both `None`) and T5.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018110165

### F14 - "The wire types do not change in this issue" is wider than what follows

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086843
- Concern: The bullet is about the announce event, but T6 changes the scrape reply type and `File` of `http-protocol`.
- Solution: The bullet now says "The announce wire types do not change in this issue".
- Current-tree verification: Read the first design constraint and T6.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018110562

### F15 - The ADR the event-loss constraint promises is now on `develop`

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086856
- Concern: The ADR on lost statistics events is on `develop` and covers gauges; the constraint, the Decision History row and the related ADRs can link it.
- Solution: Merged `develop` into the branch; the constraint, the Decision History row, the Architectural Decisions list, the References and the frontmatter link the ADR.
- Current-tree verification: The file `docs/adrs/20261215153316_accept_losing_statistics_events_under_high_load.md` exists on the branch after the merge; `linter all` (link check included) passes.
- Resolution reference: docs(issues): link the lost statistics events ADR in the BEP 21 draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018111029

### F16 - Say how the REST types read a reply without `partial_seeds`

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086869
- Concern: `Stats`, `Torrent` and `ListItem` derive `Deserialize`; the fields added to `Stats` later carry `#[serde(default)]` and a legacy-reply test, but nothing covers `Torrent` or `ListItem`. Without a default, a program built with the new types cannot read the reply of an older tracker.
- Solution: T8 now gives the new field `#[serde(default)]` in the three types and a test for each that reads a reply without it.
- Current-tree verification: Read the derives in `packages/rest-api-protocol/src/v1/context/torrent/resources/torrent.rs` and `stats.rs`, the `#[serde(default)]` fields and `it_should_deserialize_a_legacy_stats_response`; read T8.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018111447

### F17 - The client output in the documents task is a code change with no test

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086879
- Concern: `File` derives `Serialize` and the `scrape` command prints it, so an absent key prints as `null` unless skipped; "when present" is behavior to implement and test, but T10 is checked only by `cargo doc` and `linter all`.
- Solution: The output moved to T6: an absent key is skipped when `File` is serialized, with a test of the JSON in both cases, and T6 tests `torrust-tracker-client`. T10 no longer has it.
- Current-tree verification: Read the derives of `File` in `deserialization.rs` and `serialize_json(&scrape_response, ...)` in `scrape_command`; read T6 and T10.
- Resolution reference: docs(issues): address the da2ce7 review of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018111830

### F18 - The F6 entry names an open question that the specification no longer has

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086891
- Concern: The F6 verification line and Resolution reference still describe the state before the maintainer's decision; the reference could name the commit that closed the concern.
- Solution: F6 has a dated note in its verification line, and its Resolution reference is now the commit that closed the concern; the earlier commit is named in its Solution.
- Current-tree verification: Read the F6 entry.
- Resolution reference: docs(pr-reviews): record the findings of review round 4 of PR 3267
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018112221

### F19 - The description's file list leaves the audit record out

- PR number: 3267
- Source review ID: 6388625624
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r4960086900
- Concern: The "Files" section of the pull request description lists the two specification files and not this audit record; the merge commit copies the description.
- Solution: Added the audit record to the "Files" list of the pull request description (edited on 2026-12-17 09:44 UTC, before this round was pushed).
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3267 --jq .body` shows the three entries.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018112740
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018112740

### F20 - M1 and M6 do not give each peer its own announced port

- PR number: 3267
- Source review ID: 6461372115
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018270366
- Concern: The swarm keys a peer by its socket address (IP and announced `port`), not by `peer_id`. M1 sends its four announces from one host without a distinct port each, so they would replace one another and the expected counts could not occur; M6 builds on M1.
- Solution: M1 now gives each of the four peers its own `port` (for example 6881 to 6884, and the port field of the UDP probe) and says why; M6 reuses the port of the matching M1 peer.
- Current-tree verification: Read `peers: BTreeMap<SocketAddr, Arc<PeerAnnouncement>>` and `upsert_peer` in `packages/swarm-coordination-registry/src/swarm/coordinator.rs`, and `peer_addr: SocketAddr::new(*peer_ip, announce_request.port)` in `packages/http-core/src/services/announce.rs`; read M1 and M6.
- Resolution reference: docs(issues): address review round 5 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018358155

### F21 - M6 reads the gauge right after each announce

- PR number: 3267
- Source review ID: 6461372115
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018270383
- Concern: The statistics listener handles the swarm events after the announce returns, so an immediate read can show the previous value and fail M6 although the gauge is right. The reviewer asks to poll for each expected value with a bounded timeout.
- Solution: M6 now polls the metrics endpoint for each value until it shows the expected one or 10 seconds pass, and records a timeout as a failure.
- Current-tree verification: Read the swarm event listener in `packages/swarm-coordination-registry/src/statistics/event/listener.rs`, which reads the events from the channel apart from the announce; read M6.
- Resolution reference: docs(issues): address review round 5 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018358694

### F22 - The thread-state rules consult `viewerCanResolve` without `isResolved`

- PR number: 3267
- Source review ID: 6461372115
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018270394
- Concern: The Status Values and the Completion Rules of this record say a thread the identity cannot resolve is `OPEN`; GitHub also returns `viewerCanResolve=false` for a resolved thread, so the rule could record a resolved thread as `OPEN`.
- Solution: Both rules now have the wording of the current `docs/templates/PR-REVIEW-TEMPLATE.md`: read `isResolved` first, and record `OPEN` only when `isResolved` and `viewerCanResolve` are both `false`. The thread states recorded so far came from GraphQL listings that read `isResolved`, so no row changes.
- Current-tree verification: Compared the two rules with lines 45-51 and 139-142 of `docs/templates/PR-REVIEW-TEMPLATE.md` on `develop`.
- Resolution reference: docs(pr-reviews): record the findings of review round 5 of PR 3267
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018359308

### F23 - The processing log names ACKed heads by branch commit id

- PR number: 3267
- Source review ID: 6461372115
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#pullrequestreview-6461372115
- Concern: The entries of 2026-12-22 13:44 and 13:49 UTC name `93949de67` and `3754fd7b4`, which are pull-request branch heads; the completion rules forbid branch ids as references. The reviewer asks to keep the head identity with the review ID and the ACK comment URL, add the unique commit subject of each head, and append a dated correction instead of rewriting the entries.
- Solution: Appended a dated correction to the processing log that names each head by its unique commit subject, the review that reviewed it and the ACK comment URLs. The two entries are unchanged.
- Current-tree verification: Read the processing log; `git log --format=%s torrust/develop..HEAD | sort | uniq -d` prints nothing, so the subjects are unique on the branch.
- Resolution reference: docs(pr-reviews): record the findings of review round 5 of PR 3267
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7953954457

### F24 - The pull request grouping still puts the capture behind the gauge

- PR number: 3267
- Source review ID: 6461872622
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018650557
- Concern: T12 no longer depends on T9 (F12), but question 6 and the strategy say the groups depend on each other in a line, and the proposed pull requests put T9 with T8 in the third one and T12 in the fourth, so the capture still waits for the fix of issue #3290.
- Solution: T9 is a pull request of its own, once the fix of issue #3290 is merged, and may land before or after T10 to T12; only T13 waits for it. Question 6, the strategy, the 6A option row, the proposed pull requests and the summary of recommendations say so.
- Current-tree verification: Read the Size line of question 6, the strategy paragraph and the proposed pull requests in the specification against the Depends-on column of T9, T12 and T13.
- Resolution reference: docs(issues): address review round 6 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020302487

### F25 - The release note names only the new client

- PR number: 3267
- Source review ID: 6461872622
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018650574
- Concern: Users of release 3.0.0 run its `http_tracker_client` and `tracker_checker` binaries, which issue #2765 removed in favour of `tracker_client`; the release-note line names only `torrust-tracker-client`. The specification also does not say where the line is kept until the release, and the tracker release process collects only MSRV raises.
- Solution: Question 2, T10 and the risk name the two 3.0.0 binaries and their replacement. T10 keeps the line in the breaking-changes list of `console/tracker-client/README.md` until the release, and the description of its pull request asks the maintainer to copy it into the 4.0.0 release notes.
- Current-tree verification: Read the breaking-change note on issue #2765 in `console/tracker-client/README.md` and the release-notes steps of `docs/release-process/tracker.md`, which list only the MSRV raises.
- Resolution reference: docs(issues): address review round 6 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020302977

### F26 - The UDP probe announces a fixed port and info hash

- PR number: 3267
- Source review ID: 6461872622
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5018650592
- Concern: The probe of issue #3205 packs the constant port 6882 and a fixed info hash; M1 said the probe sets its port, and its example range 6881 to 6884 could give a `curl` peer the probe's port.
- Solution: M1 names the probe's port 6882 and its info hash, and gives the `curl` peers ports 6881, 6883 and 6884 and the same info hash. This replaces the port wording of the F20 fix.
- Current-tree verification: Read the probe in `docs/issues/open/3205-announce-event-paused-bep-21/manual-verification-evidence.md` (the `ih` line and the last field of the packed announce) and M1.
- Resolution reference: docs(issues): address review round 6 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020303521

### F27 - T9 does not depend on T5, which scenario M6 needs

- PR number: 3267
- Source review ID: 6464144421
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020454545
- Concern: T9 depends on T4 and the fix of issue #3290, but M6, which is run with T9, needs T5: before T5 a paused announce over either protocol is stored as `None`, so no peer is a partial seed and M6 times out.
- Solution: T9 now depends on T5 (which depends on T4) and the fix of issue #3290, and its notes say why M6 needs T5.
- Current-tree verification: Read the Depends-on column of T5 and T9 and the M6 row in the specification.
- Resolution reference: docs(issues): address review round 7 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020701691

### F28 - "The 4.0.0 `tracker_client`" names a client version that does not exist

- PR number: 3267
- Source review ID: 6464144421
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020454564
- Concern: The client package is versioned on its own (`version = "0.1.0"` in `console/tracker-client/Cargo.toml`), so the release-note line cannot say "the 4.0.0 `tracker_client`"; it must say how an operator gets the matching client.
- Solution: Question 2 and T10 now say the client is the `tracker_client` built from the tracker's 4.0.0 tag, package `torrust-tracker-client` in `console/tracker-client`, and that the note names the tag, not a client version.
- Current-tree verification: Read `version = "0.1.0"` in `console/tracker-client/Cargo.toml` and `version = "3.0.0-develop"` in the root `Cargo.toml`.
- Resolution reference: docs(issues): address review round 7 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5020702241

### F29 - Remove the commit ids from the F23 text

- PR number: 3267
- Source review ID: 6464144421
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#pullrequestreview-6464144421
- Concern: The F23 concern and its dated correction in the processing log repeat `93949de67` and `3754fd7b4`; the reviewer asks to call them the first and second heads instead.
- Solution: No change. The correction exists to map each commit id that the earlier entries use to its unique commit subject, review and ACK URLs; without the ids the mapping has nothing to map, and "the first head" would be ambiguous. The F23 concern quotes the ids to say what was wrong. The correction is also a processing-log entry, which is not rewritten. Neither text uses an id as a reference.
- Current-tree verification: Read the F23 entry and the processing-log correction of 2026-12-22 14:02 UTC.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7959554077
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7959554077

### F30 - The description still says three or four pull requests

- PR number: 3267
- Source review ID: 6464900895
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021058766
- Concern: The question 6 row of the table in the pull request description still says "one issue in three or four pull requests", while the specification now has a pull request per group and one for the metric, five before the close-out. The maintainer decides question 6 from that table, and the merge copies the description into the merge commit.
- Solution: Edited the question 6 row of the pull request description on 2026-12-22 17:20 UTC: "one issue in a pull request per group and one for the metric (five before the close-out)". No commit, so the Resolution reference is the reply, which states the fix, as for F19.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3267 --jq .body` shows the new row; compared with the proposed pull requests in the specification.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021185254
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021185254

### F31 - No task runs M1

- PR number: 3267
- Source review ID: 6464900895
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021058780
- Concern: T12 runs M2 to M5 and T9 runs M6, but no task names M1, the only manual scenario that reads the UDP scrape and the REST field; the gap would show only at the close-out.
- Solution: T12 is now "Manual scenarios and real-client capture": it runs M1 on a locally run tracker as well as M2 to M5, and is verified by sections V1 to V5. The permission to pull images applies to M2 to M5 only.
- Current-tree verification: Read the T12 row against the Verification Plan rows M1 to M6 and the Depends-on column of T9 and T12.
- Resolution reference: docs(issues): address review round 8 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021185759

### F32 - A risk still ties the release to the gauge

- PR number: 3267
- Source review ID: 6464900895
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021058795
- Concern: The risk of issue #3290 says a late fix makes the 4.0.0 target late, but the plan now lets only T9 and the close-out wait for it, and what needs the major version (the event variant and the field) does not wait for T9. The reviewer leaves the choice to the maintainer.
- Solution: The risk now says a late fix delays only T9 and the close-out, and delays 4.0.0 only if the release is held for the gauge, which is the maintainer's choice. The specification does not make that choice.
- Current-tree verification: Read the risk against the Size line of question 6, the public-API risk and option 4B.
- Resolution reference: docs(issues): address review round 8 of the BEP 21 partial seeds draft spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021186261

### F33 - F29's resolution reference is the review, not the reply

- PR number: 3267
- Source review ID: 6464900895
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021058805
- Concern: For a concern that needs no action, the template asks for the durable URL of the reply as the Resolution reference; F29 repeated its Source URL.
- Solution: F29's Resolution reference is now its reply, issuecomment-7959554077.
- Current-tree verification: Compared F29 with the Resolution reference rule of `docs/templates/PR-REVIEW-TEMPLATE.md`.
- Resolution reference: docs(pr-reviews): record the findings of review round 8 of PR 3267
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#discussion_r5021186794

### F34 - The thread replies cite commits by id

- PR number: 3267
- Source review ID: 6464900895
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3267#pullrequestreview-6464900895
- Concern: The five thread replies of rounds 6 and 7 cite commits of this branch by id, where the skill asks for the commit subject; each also gives the subject, so nobody is misled.
- Solution: No change. The posted replies are not edited; later replies cite the commit subject only.
- Current-tree verification: Read the replies of rounds 6 and 7; each gives the commit subject next to the id.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7960742848
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7960742848

## Processing Log

- 2026-12-14 14:19 UTC - Started audit. Recorded round 1 (F1 to F4) from CodeRabbit review 6332316471, before any reply. The threads are `OPEN` and the reply URLs are `NA` until the fix is pushed and the replies are posted. A review from `claude[bot]` (6332158916) is on the pull request; that login is not a listed reviewer, so it was not processed and the maintainer was told.
- 2026-12-14 14:25 UTC - Pushed the round 1 fix and the audit, then replied on the four threads and resolved F1, F2 and F3. The F4 thread was already resolved when the threads were listed after the replies (not by this session). Recorded the reply URLs and the thread states.
- 2026-12-14 14:29 UTC - Round 2: CodeRabbit review 6332494747 answered the F3 reply and re-raised the commit gate for the final increment (F5). Fixed in the spec. The F3 thread shows as resolved; the F5 reply goes on the same thread after the push, and its URL is `NA` until then.
- 2026-12-14 14:33 UTC - Pushed the round 2 fix and replied to F5 on the F3 thread; the thread is resolved. Recorded the reply URL.
- 2026-12-14 14:34 UTC - Correction: the F5 entry first gave the reply comment (`discussion_r4914506048`) as its Source URL, and the validator refused it because a reply is not a thread root. The Source URL is now the review that carries the reply.
- 2026-12-15 12:54 UTC - Round 3, after the push of 2026-12-15 that linked issue #3290 and recorded the 4.0.0 decision: CodeRabbit review 6351379720, three findings (F6 to F8). Fixed in the spec and in this record. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies.
- 2026-12-15 12:58 UTC - Pushed the round 3 fixes and this record, then replied on the three threads and resolved F6. The F7 and F8 threads were already resolved when the threads were listed after the replies (not by this session). Recorded the reply URLs and the thread states.
- 2026-12-15 15:31 UTC - F6: CodeRabbit (comment 4929764232) confirmed that the spec documents the limit but did not count the finding as addressed while the reconciliation was undecided. The maintainer has now decided it in this session (accept the limit, no reconciliation). Recorded in the spec and in the F6 entry; the reply follows the push.
- 2026-12-22 13:44 UTC - Round 4: da2ce7 review 6388625624 (approved at `93949de67`, with an ACK) has eleven findings (F9 to F19). The maintainer ACKed the same head again and then said in the session that the fixes are pushed before the merge. Fixed in the spec and in this record, and F19 in the pull request description. Merged `develop` for the ADR link (F15). The threads are `OPEN` and the reply URLs are `NA` until the push and the replies.
- 2026-12-22 13:49 UTC - Pushed round 4 (head `3754fd7b4`), then replied on the eleven threads and resolved them; a GraphQL listing afterwards shows no unresolved thread. F19 was fixed in the pull request description, so its Resolution reference is its reply, which states the fix. Recorded the reply URLs and the thread states. The ACKs of josecelano and da2ce7 name `93949de67` and are now stale.
- 2026-12-22 14:02 UTC - Round 5: CodeRabbit review 6461372115 on the head ACKed by josecelano in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7953497268 ("docs(pr-reviews): record the replies of review round 4 of PR 3267"): three inline findings (F20 to F22) and one in the review body (F23). Fixed in the spec and in this record. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies. This is the fifth round of fixes on this pull request.
- 2026-12-22 14:02 UTC - Correction (finding F23): the entries of 2026-12-22 13:44 and 13:49 UTC name pull-request heads by commit id. `93949de67` is the head whose last commit is "docs(pr-reviews): record the maintainer decision on F6 of PR 3267": da2ce7 reviewed it in review 6388625624 and ACKed it in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7801761630, and josecelano ACKed it in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7743170310 and https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7821835117. `3754fd7b4` is the head whose last commit is "docs(pr-reviews): record the findings of review round 4 of PR 3267", ACKed by josecelano in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7953388256. The two entries are left as they were.
- 2026-12-22 14:07 UTC - Pushed round 5, then replied on the three threads (F20 to F22) and answered F23, which has no thread, with a pull request comment. A GraphQL listing afterwards shows the three threads resolved by `coderabbitai[bot]`, not by this session, and no unresolved thread. Recorded the reply URLs and the thread states. The ACK of josecelano on the round 4 head is now stale.
- 2026-12-22 16:16 UTC - Round 6: da2ce7 review 6461872622 approved the head ACKed in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7954119901 ("docs(pr-reviews): record the replies of review round 5 of PR 3267") and ACKed it in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7954640010, with three findings (F24 to F26). Five rounds of fixes were used, so the session asked; the maintainer said in the session to fix them. Fixed in the spec and in this record. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies.
- 2026-12-22 16:22 UTC - Pushed round 6 ("docs(pr-reviews): record the findings of review round 6 of PR 3267"), then replied on the three threads and resolved them; a GraphQL listing afterwards shows no unresolved thread. Recorded the reply URLs and the thread states. The ACKs of josecelano and da2ce7 on the round 5 head are now stale.
- 2026-12-22 16:46 UTC - Round 7: CodeRabbit review 6464144421 on the round 6 head ("docs(pr-reviews): record the replies of review round 6 of PR 3267"): two inline findings (F27, F28) and one in the review body (F29). Six rounds of fixes were used, so the session asked; the maintainer said in the session to do a seventh. F27 and F28 are fixed in the spec; F29 needs no change. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies.
- 2026-12-22 16:51 UTC - Pushed round 7 ("docs(pr-reviews): record the findings of review round 7 of PR 3267"), then replied on the F27 and F28 threads and answered F29, which has no thread, with a pull request comment. The two threads were already resolved when they were listed after the replies (not by this session); a GraphQL listing shows no unresolved thread. Recorded the reply URLs and the thread states. The ACK of josecelano on the round 6 head (https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7959012426), given before he asked for this round, is now stale.
- 2026-12-22 17:21 UTC - Round 8: da2ce7 review 6464900895 approved the round 7 head ("docs(pr-reviews): record the replies of review round 7 of PR 3267") and ACKed it in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7960432784; josecelano ACKed the same head in https://github.com/torrust/torrust-tracker/pull/3267#issuecomment-7960304222. Four inline findings (F30 to F33) and one in the review body (F34). The maintainer said in the session to fix minor findings and nits at once rather than in a later edit. F30 is fixed in the pull request description, F31 and F32 in the spec, F33 in this record; F34 needs no change. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies.
- 2026-12-22 17:26 UTC - Pushed round 8 ("docs(pr-reviews): record the findings of review round 8 of PR 3267"), then replied on the four threads (F30 to F33) and resolved them, and answered F34, which has no thread, with a pull request comment. A GraphQL listing afterwards shows no unresolved thread. Recorded the reply URLs and the thread states. The ACKs of josecelano and da2ce7 on the round 7 head, given before the maintainer asked for this round, are now stale. The F33 reply says the new reference carries a note of the change; the note was then dropped, because the validator reads that field as a reference only, and F33 records the change. The F30 Resolution reference is its reply, as for F19.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
