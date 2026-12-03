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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3146-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3146-f2 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3146-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3146-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3146-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3146-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3146-f7 | da2ce7 | Minor (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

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

## Processing Log

- 2026-12-03 17:25 UTC - Started audit for review 6166314293 (da2ce7, submitted 2026-12-03 08:43 UTC on `305adc6289cc0deef3520ddb96bb155192400b03`). Verified the six inline findings and the body finding against the current tree; fixed F1, F2, F4, F5 and F6 in the spec and ran the F3 reproduction.
- 2026-12-03 17:29 UTC - Pushed the fixes and this record (head `fe520683454832bf7e99a5713c99fb05a5f25893`), replied on the six threads, rewrote the PR description (F7) and posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3146#issuecomment-7386584781; recorded the reply URLs.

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
