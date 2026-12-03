# PR #3146 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3146.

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

Reviews processed: da2ce7 6166314293 (APPROVED; F1 to F6 inline, F7 from its body). The rest of the da2ce7 body is a summary, checks and verdict with no further request. The `claude` review only says its automated review is disabled for fork pull requests and has no row. The CodeRabbit conversation comment reports that its review limit was reached and has no finding.

Round 2: da2ce7 6175373824 (APPROVED; F8 to F15 inline). The rest of its body is a summary, checks and verdict; its note that the amendment request is recorded only in the author's text is covered by F9.

Round 3: coderabbitai[bot] 6175706453 (COMMENTED; F16 inline). The rest of its body repeats F16 and holds tool settings.

Round 4: coderabbitai[bot] 6175837889 (COMMENTED, empty body; its reply on thread 4789270797 read the head before the F16 reply URL was recorded and was answered in comment 4789391379, so it has no row). da2ce7 6176162452 (APPROVED; F17 to F19 inline, all Nit). The rest of its body is a summary, checks and verdict; its note that the amendment request is recorded only in the author's text is already covered by F9.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3146-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3146-f2 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3146-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3146-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3146-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3146-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3146-f7 | da2ce7 | Minor (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3146-f8 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3146-f9 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3146-f10 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3146-f11 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3146-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3146-f13 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3146-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3146-f15 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3146-f16 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3146-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3146-f18 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3146-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - A new UdpAnnounceError variant would reach the client as an internal failure

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4782034470
- Concern: `UdpAnnounceError` is `#[non_exhaustive]` and `udp-server` maps unknown variants to an internal failure, so T3's planned new variant would send `-2` an internal-error text and record it as `InternalServer`; AC3 would not notice. Suggests routing the refusal through `InvalidAnnounceRequest`, requiring AC3 to name the field and value, and listing the client-error-text ADR.
- Solution: T3 now plans a new `FromRequestError` variant carried by the existing `UdpAnnounceError::InvalidAnnounceRequest` (the negative byte counts precedent) and says why a new `UdpAnnounceError` variant is wrong; the D3 sketch names the wrapping. AC3 requires the bad-request text naming the field and value, a bad-request event and no registered peer. The client-error-text ADR joins Related ADRs.
- Current-tree verification: Read `packages/udp-server/src/error.rs` (`_ => internal_failure("announce", request_id)`, and `InvalidAnnounceRequest` mapped to `Invalid announce request: {source}`), `packages/udp-server/src/event.rs` (`invalid_request @ ... => Self::BadRequest`, `unknown => Self::InternalServer`) and `packages/udp-core/src/services/announce.rs` (`#[non_exhaustive] pub enum UdpAnnounceError`, `InvalidAnnounceRequest { source: FromRequestError }`).
- Resolution reference: docs(issues): answer the first review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4788710394

### F2 - The parity test cannot compare PeersWanted on the HTTP side

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4782034480
- Concern: `http-core`'s `AnnounceService::peers_wanted` is private, so a root `tests/` test cannot compare `PeersWanted` while T4 expects no HTTP production change; suggests comparing the peers returned by the public `handle_announce` methods.
- Solution: D5, the parity row of the layer table and AC6 now compare the number of peers in the `AnnounceData` returned by the public `handle_announce` of `udp-core` and `http-core` against the same swarm, or the refusal. `PeersWanted` itself is compared in the per-layer unit tests where it is visible. The test-placement risk now records that the root crate already depends on both cores and no visibility is widened.
- Current-tree verification: Read `packages/http-core/src/services/announce.rs` (`fn peers_wanted` without `pub`, line 319; `pub async fn handle_announce`, line 203), `packages/udp-core/src/services/announce.rs` (`pub async fn handle_announce`, line 96) and the root `Cargo.toml` (dependencies `torrust-tracker-http-core` and `torrust-tracker-udp-core`).
- Resolution reference: docs(issues): answer the first review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4788711087

### F3 - No reproduction outcome is recorded before review

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4782034486
- Concern: The fix-bug skill's "Reproduce Before Review" asks for the reproduction to be attempted while drafting, recorded in `manual-verification-evidence.md` and classified; the folder holds only `ISSUE.md`. The HTTP `numwant=0` run is missing.
- Solution: Ran the reproduction on a debug build of `torrust/develop` (`3ba95877322a0838aa5a0cd2aada8c1a35ba87c0`): four UDP leechers, then a fifth UDP announce with `num_want` `0`, `-1`, `-2`, `-2147483648` and `1`, then an HTTP announce with no `numwant`, `0`, `1` and `-1`. Recorded in `manual-verification-evidence.md` (V1, outcome Reproduced) with the full outputs in `evidence/reproduction-udp.txt` and `evidence/reproduction-http.txt`; the spec's Bug-Fix Process step 2 and the M1 and M2 rows point to it.
- Current-tree verification: Over UDP `0`, `-1`, `-2` and `-2147483648` each returned all four other peers and `1` returned one; over HTTP `numwant=0` returned an empty peer list, `numwant=1` one peer and `numwant=-1` the failure reason `Invalid announce request: invalid param value -1 for numwant` (captured outputs).
- Resolution reference: docs(issues): record the reproduction of the num_want disagreement over UDP and HTTP
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4788711659

### F4 - The HTTP server docs also say numwant is not implemented

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4782034497
- Concern: `packages/axum-http-server/src/lib.rs` documents `numwant` as "Not implemented" with a default of `50`; Consequence 5, In Scope, T5 and AC7 name only the `udp-server` notice.
- Solution: Added the `axum-http-server` crate docs to Consequence 5, In Scope, T5 and AC7.
- Current-tree verification: Read `packages/axum-http-server/src/lib.rs` line 55: the `numwant` row says `**Not implemented**` with default `50`.
- Resolution reference: docs(issues): answer the first review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4788712302

### F5 - The BEP statements behind D1 go further than the tree records

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4782034505
- Concern: The draft says BEP 3 defines `numwant` as a count and that BEP 15 and BEP 3 read `0` as zero peers, while the tree's docs say BEP 3 defines only `ip` and `event` as optional and BEP 15 lists `num_want` only as `-1 // default`.
- Solution: Checked the BEPs in the `bittorrent/bittorrent.org` repository at `7b7b41f46d57ff1d1cb1e24ed6e9bacfbf958c06` and added a "What the BEPs say" section: BEP 15 line 178 gives `num_want` only `-1 // default`; BEP 3 does not mention `numwant`; BEP 8 uses it only as a variable in sample code. Background item 2, D1's and D4's context, the D1 risk and References now say that no BEP defines `numwant` for HTTP or `0` on either protocol, and that D1 rests on what clients mean and on the current HTTP behavior.
- Current-tree verification: `grep -n -i numwant` over `beps/bep_0003.html` printed nothing; `grep -n -i num_want beps/bep_0015.rst` printed only line 178 (`92 32-bit integer num_want -1 // default`); `grep -rln -i numwant beps` listed only BEP 8 and BEP 15 files.
- Resolution reference: docs(issues): answer the first review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4788712841

### F6 - Cite the recorded decision and evidence that D1 and D3 change

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4782034510
- Concern: DEC-10 in `docs/issues/open/1669-overhaul-packages/DECISIONS.md` adopted `PeersWanted::from_client_request(i32)`, which D3 removes, and the #2246 evidence records UDP `0` returning as many peers as possible as the expected result, which D1 reverses.
- Solution: Background now lists both under "Recorded decisions and evidence this issue reverses", notes that the cap injection DEC-10 chose (`PeersWanted::limit` at call time) is kept, and adds a DEC-10 note to In Scope, T5 and AC7.
- Current-tree verification: Read DEC-10 (reason 5: `from_client_request(i32)` replaces the `From` impls) and `docs/issues/closed/2246-2243-review-domain-numeric-conversions/manual-verification-evidence.md` V1 (`0` and `-1` each returned 2 peers, expected "As many as possible").
- Resolution reference: docs(issues): answer the first review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4788713651

### F7 - The PR description lists neither the files touched nor the validation performed

- PR number: 3146
- Source review ID: 6166314293
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#pullrequestreview-6166314293
- Concern: The open-pull-request skill asks the description to list the files touched and the validation performed; the description had neither.
- Solution: Rewrote the PR description: files touched, validation performed, the scope change (the PR now also amends an ADR) and the decisions taken. Stated in a PR conversation response.
- Current-tree verification: Read `.claude/skills/open-pull-request/SKILL.md` and the PR description before the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3146#issuecomment-7386584781
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#issuecomment-7386584781

### F8 - The amended rule 3 leaves open whether the rejection metric counts for a closed-source client

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012729
- Concern: Rule 3 still names the rejection metric of rule 5 as evidence, while the new sentence says only open-source clients count; a reader cannot tell whether metric data naming a closed-source family justifies a tolerance. The amendment also narrows the reason for rejecting "Strict by default with no exceptions", yet the entry says Alternatives Considered are unchanged.
- Solution: Rule 3 now says rejections the metric attributes to a closed-source client family are reported but do not justify a tolerance; only open-source families do. The amendment entry records that this narrows the reason under "Strict by default with no exceptions" (a closed-source client that cannot be fixed may now be locked out) and that the alternative's text is not edited. This applies the maintainer's position that only open-source implementations are considered.
- Current-tree verification: Read rule 3, rule 5 and the "Strict by default with no exceptions" alternative in `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`.
- Resolution reference: docs(adrs): say how the rejection metric is read for closed-source clients
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789108100

### F9 - The pull request title does not name the ADR change it now carries

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012742
- Concern: The title names only the spec, while the PR now changes rule 3 of a repository ADR and the merge tool copies the title into the merge subject; the maintainer's request for the amendment is not stated in a PR comment.
- Solution: Retitled the PR to `docs: draft the num_want parity spec and amend rule 3 of the inbound tolerance ADR`. The maintainer was told that the scope confirmation the reviewer asks for is his to post.
- Current-tree verification: Read the PR title before and after the edit through the REST API.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3146#issuecomment-7387450704
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789108695

### F10 - The parity path skips the HTTP parser

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012774
- Concern: `http-core`'s `handle_announce` takes an already parsed `Announce` with `numwant: Option<u32>`, so HTTP `-1` and `-2` are refused earlier in `http-protocol`; the parity row lists them as UDP-only although rule 7 asks to go up to the refusal point.
- Solution: D5, the parity row and AC6 now parse the HTTP query text with the public `Query` (`FromStr`) and `Announce` (`TryFrom<Query>`) of `http-protocol` before `http-core`'s `handle_announce`, and the table asserts the D4 difference for `-1` and the shared refusal of `-2` and `i32::MIN`. Only values HTTP cannot carry at all (`1.1`, `a`, above `u32::MAX`) stay listed with a reason.
- Current-tree verification: Read `packages/http-protocol/src/v1/query.rs` (`impl FromStr for Query`, line 108) and `packages/http-protocol/src/v1/requests/announce.rs` (`impl TryFrom<Query> for Announce`, line 366; `extract_numwant` parses `u32`).
- Resolution reference: docs(issues): answer the second review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789109232

### F11 - The processing log cites two branch commit ids

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012782
- Concern: The open-pull-request commit-id check prints two branch commit ids cited in this record's Processing Log; consolidated comment 7386584781 cites one of them too.
- Solution: Replaced both ids in the two earlier log entries with the commit subjects (an in-place edit, logged below as a correction), and edited comment 7386584781 to name the head by its last commit subject.
- Current-tree verification: The commit-id check of `.claude/skills/open-pull-request/SKILL.md`, run over `torrust/develop...HEAD` after the edits were committed, printed nothing.
- Resolution reference: docs(pr-reviews): record review round 2 of PR 3146
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789109813

### F12 - T1 and T4 still describe D4 and D5 as open

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012795
- Concern: T1 is `IN_PROGRESS` and waits for D4 and D5, T4 says "(D4 recommended)", and the Acceptance Criteria say they are written for the recommended decisions.
- Solution: T1 is `DONE`, T4 describes the decided D4, and the Acceptance Criteria say they follow the decisions as taken on 2026-12-03.
- Current-tree verification: Read the T1 and T4 rows and the Acceptance Criteria introduction of `docs/issues/drafts/num-want-parity/ISSUE.md`.
- Resolution reference: docs(issues): answer the second review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789110339

### F13 - M1's steps differ from the run recorded for it

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012805
- Concern: M1 says three peers then a fourth, while V1 seeded four leechers, then a fifth UDP peer and a sixth HTTP peer.
- Solution: M1 now describes the V1 steps.
- Current-tree verification: Compared the M1 row with V1 in `manual-verification-evidence.md`.
- Resolution reference: docs(issues): answer the second review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789110996

### F14 - "four widely used clients" names three

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012824
- Concern: The evidence finding says four clients but names libtorrent, Transmission and aria2.
- Solution: Now says three.
- Current-tree verification: Read the finding line of `evidence/client-and-tracker-behavior.md`.
- Resolution reference: docs(issues): answer the second review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789111486

### F15 - `git diff --check` reports a blank line at the end of the UDP capture

- PR number: 3146
- Source review ID: 6175373824
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789012836
- Concern: `reproduction-udp.txt` ends with a blank line.
- Solution: Removed the trailing blank line.
- Current-tree verification: `git diff --check` on the working tree printed nothing before the commit.
- Resolution reference: docs(issues): answer the second review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789111940

### F16 - The JavaScript tracker keeps a negative HTTP numwant

- PR number: 3146
- Source review ID: 6175706453
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789270797
- Concern: The evidence and the D4 context said bittorrent-tracker reads HTTP `numwant=-1` as its default; `Number("-1")` is truthy, so `-1` survives `Math.min` and the swarm returns no peers.
- Solution: The evidence table row, the HTTP summary and the D4 context now say a negative is kept and returns no peers, and only `0` and a non-number select the default.
- Current-tree verification: In the clone at `4ad7c6da7de982b6b92261cc92778d12edb078ff`, `lib/server/parse-http.js` lines 31-34 and `lib/server/swarm.js` line 152 (`peers.length < numwant`) confirm it.
- Resolution reference: docs(issues): correct the JavaScript tracker's negative numwant reading
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789346176

### F17 - The ADR's Consequences still say a rejected client waits for evidence

- PR number: 3146
- Source review ID: 6176162452
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789634717
- Concern: After the amendment no evidence about a closed-source client counts, but Consequences still says a rejection lasts until evidence is shown; the amendment entry also cited a rule ("an amendment keeps Alternatives Considered unchanged") that no file in the tree states.
- Solution: Added a Negative consequence: a closed-source client with a malformed value stays rejected until its vendor fixes it. The amendment entry now names that line and presents leaving the alternative's text unedited as this amendment's own choice.
- Current-tree verification: The ADR's Consequences section has the new line, and the 2026-12-03 amendment entry no longer cites a rule.
- Resolution reference: docs: answer the fourth review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789704983

### F18 - The swarm.js line is cited without a permalink

- PR number: 3146
- Source review ID: 6176162452
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789634728
- Concern: `lib/server/swarm.js` line 152 was the only source in the HTTP summary without a link.
- Solution: Linked it at the same pinned commit as the table row (`4ad7c6da7de982b6b92261cc92778d12edb078ff`).
- Current-tree verification: Line 152 at that commit in the local clone is `while ((peerId = ite()) && peers.length < numwant) {`.
- Resolution reference: docs: answer the fourth review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789705446

### F19 - The notes on the first review sit in the round 2 paragraph

- PR number: 3146
- Source review ID: 6176162452
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789634741
- Concern: Notes about review 6166314293 (the rest of its body, the `claude` review, the CodeRabbit limit comment) followed the round 2 paragraph, which then said twice that the rest of a body is a summary.
- Solution: Moved those three sentences back to the paragraph for review 6166314293; the round 2 paragraph keeps only its own notes.
- Current-tree verification: The Findings section of this record shows each note under the review it is about.
- Resolution reference: docs: answer the fourth review of the num_want parity spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3146#discussion_r4789705984

## Processing Log

- 2026-12-03 17:25 UTC - Started audit for review 6166314293 (da2ce7, submitted 2026-12-03 08:43 UTC on the head whose last commit was `docs(issues): draft the specification for num_want parity across UDP and HTTP`). Verified the six inline findings and the body finding against the current tree; fixed F1, F2, F4, F5 and F6 in the spec and ran the F3 reproduction.
- 2026-12-03 17:29 UTC - Pushed the fixes and this record (head commit `docs(pr-reviews): record review round 1 of PR 3146`), replied on the six threads, rewrote the PR description (F7) and posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3146#issuecomment-7386584781; recorded the reply URLs.
- 2026-12-03 17:56 UTC - Correction (F11): the two entries above were edited in place to replace two branch commit ids with commit subjects; nothing else in them changed.
- 2026-12-03 17:56 UTC - Started round 2 for review 6175373824 (da2ce7, submitted 2026-12-03 17:52 UTC). Fixed F8 to F15; retitled the PR (F9) and edited comment 7386584781 (F11).
- 2026-12-03 18:00 UTC - Pushed round 2 (head commit `docs(pr-reviews): record review round 2 of PR 3146`), replied on the eight threads and posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3146#issuecomment-7387450704; recorded the reply URLs.
- 2026-12-03 18:13 UTC - Started round 3 for review 6175706453 (coderabbitai[bot], submitted 2026-12-03 18:11 UTC). Verified F16 against the bittorrent-tracker clone and fixed it in the evidence file and the spec.
- 2026-12-03 18:17 UTC - Pushed round 3 (head commit `docs(pr-reviews): record review round 3 of PR 3146`), replied on the F16 thread and resolved it; recorded the reply URL.
- 2026-12-03 18:42 UTC - Started round 4 for reviews 6175837889 (coderabbitai[bot], no finding) and 6176162452 (da2ce7, submitted 2026-12-03 18:41 UTC, APPROVED with an ACK on the head whose last commit is `docs(pr-reviews): record the reply URL of review round 3 of PR 3146`). Fixed F17 to F19. Correction (F19): the Findings summary paragraphs were edited in place to move three notes back to the paragraph of review 6166314293; nothing else in them changed.
- 2026-12-03 18:47 UTC - Pushed round 4 (head commit `docs(pr-reviews): record review round 4 of PR 3146`), replied on the three threads and resolved them; recorded the reply URLs.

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
