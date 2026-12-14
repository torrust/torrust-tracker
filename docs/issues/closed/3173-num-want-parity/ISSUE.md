---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3173
spec-path: docs/issues/closed/3173-num-want-parity/ISSUE.md
branch: "3173-num-want-parity"
related-pr: 3223
last-updated-utc: "2026-12-14 11:43"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - packages/tracker-core/src/announce_handler.rs
    - packages/udp-core/src/services/announce.rs
    - packages/http-core/src/services/announce.rs
    - packages/http-protocol/src/v1/requests/announce.rs
---

<!-- skill-link: create-issue -->

# Issue #3173 - Make announce `num_want` / `numwant` mean the same over UDP and HTTP

## Goal

An announce that asks for a given number of peers gets the same answer over UDP and HTTP, and a
malformed `num_want` is refused like any other malformed inbound value, as the
[inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
requires.

## Background

The ADR of issue #2842 lists every inbound leniency it found. Its task T4 asked for one follow-up
issue per leniency; this one covers the announce peer-count field (`num_want` on UDP, `numwant` on
HTTP). Sibling inventory rows (announce `port = 0`, the HTTP `ip` parameter, the scrape info-hash
cap, the cross-cutting rejection counter) have their own issues and are out of scope here.

The finding was reported by another session and verified against `torrust/develop`
(`7db78c6a5`) on 2026-12-02. It is accurate; the code is:

| Where | Behavior |
| ----- | -------- |
| UDP wire type `NumberOfPeers(I32)` (`packages/udp-protocol/src/common.rs`) | Any `i32` parses. |
| UDP service (`packages/udp-core/src/services/announce.rs`, `PeersWanted::from_client_request(i32::from(request.peers_wanted.0))`) | Calls the domain constructor with the raw wire value. |
| Domain (`packages/tracker-core/src/announce_handler.rs`, `PeersWanted::from_client_request`) | `value <= 0` becomes `AsManyAsPossible`, so `0`, `-1`, `-2` and `i32::MIN` all mean "as many as possible". A positive value becomes `Only`, capped later at `max_peers_per_announce`. |
| HTTP parser (`packages/http-protocol/src/v1/requests/announce.rs`, `extract_numwant`) | Parses `u32` only. `-1`, `1.1` and `a` are rejected with `invalid param value`. |
| HTTP service (`packages/http-core/src/services/announce.rs`, `AnnounceService::peers_wanted`) | Absent becomes `AsManyAsPossible`; `numwant = 0` becomes `PeersWanted::only(0)`, which yields **zero peers**. |

Consequences:

1. **Zero means different things.** `numwant=0` over HTTP returns no peers; `num_want = 0` over UDP
   returns up to 74. Real clients send `0` on a `stopped` announce, because the client
   leaves the swarm and does not need a list: libtorrent, Transmission and aria2 do (source lines in
   [the evidence](evidence/client-and-tracker-behavior.md)). A UDP tracker that answers with a full peer list there does
   needless work and sends needless bytes.
2. **UDP accepts negative values that mean nothing.** BEP 15's packet table gives `num_want` only as
   `-1 // default`. `-2` and `i32::MIN` have no meaning in any BEP, yet are silently treated as "default". Under ADR
   rule 1 a value the specification does not allow is rejected, not normalized.
3. **The tests pin the disagreement without naming it.** `announce_handler.rs` has
   `it_should_convert_the_peers_wanted_number_from_i32_via_from_client_request`, which asserts that
   `0` and `-1` both give the maximum, and `it_should_return_zero_when_wanting_only_zero`, which
   asserts that `only(0)` gives zero. Both are right in isolation and nothing connects them. The
   HTTP integration test `should_fail_when_the_numwant_param_is_invalid` covers `-1`, `1.1` and `a`;
   no test covers `numwant=0` end to end, and no UDP test covers a value below `-1`.
4. **The domain constructor is the wrong place for the rule.** ADR rule 6 says a value the
   specification allows but the domain does not is refused at the first project-owned type, and
   the domain carries no special cases for malformed input. `from_client_request(i32)` puts wire
   knowledge (`-1` is the default) and the tolerance (`<= 0`) inside `tracker-core`.
5. **Stale documentation.** `packages/udp-server/src/lib.rs` still says `num_want` "is being
   ignored by the tracker" (issue #262), and `packages/axum-http-server/src/lib.rs` documents `numwant` as
   "**Not implemented**" with a default of `50`. Issue #569 is closed and both services honor the value.

Prior art in the repository: issue #2838 / #2850 (negative `left`) applies the same design,
refusing in a fallible conversion in `udp-core`.

Recorded decisions and evidence this issue reverses (kept visible on purpose):

- **DEC-10** in [`docs/issues/open/1669-overhaul-packages/DECISIONS.md`](../../open/1669-overhaul-packages/DECISIONS.md)
  adopted `PeersWanted::from_client_request(i32)` in place of the `From<i32/u32>` impls, to make the point where the cap
  is injected explicit. D3 removes that function; the cap injection DEC-10 chose (`PeersWanted::limit` at call time) is
  kept. DEC-10 gets a note when D3 lands (T5).
- The manual evidence of issue #2246
  ([`docs/issues/closed/2246-2243-review-domain-numeric-conversions/manual-verification-evidence.md`](../../closed/2246-2243-review-domain-numeric-conversions/manual-verification-evidence.md),
  V1) records a UDP `num_want = 0` returning as many peers as possible as the *expected* result. D1 reverses that
  expectation; the #2246 record stays as history of what was expected then.

## What the BEPs say

Checked against the `bittorrent/bittorrent.org` repository at commit `7b7b41f46d57ff1d1cb1e24ed6e9bacfbf958c06`:

- [BEP 15](https://github.com/bittorrent/bittorrent.org/blob/7b7b41f46d57ff1d1cb1e24ed6e9bacfbf958c06/beps/bep_0015.rst#L178)
  (`beps/bep_0015.rst`, line 178): the announce packet lists offset 92, `32-bit integer`, `num_want`, `-1 // default`.
  Nothing else is said about the field: no meaning for `0` and no other negative value.
- BEP 3 (`beps/bep_0003.html`): the tracker request parameters do not include `numwant`; only `ip` and `event` are
  described as optional. This matches the tree's HTTP documentation (`packages/axum-http-server/src/lib.rs`, the NOTICE
  under the parameter table).
- BEP 8 (`beps/bep_0008.rst`) uses `numwant` only as a variable name in sample code (`min(numwant, MAX_PEERS)`); it does
  not define the parameter.

So `numwant` over HTTP is a de facto parameter, and `0` is defined by no BEP on either protocol.

## Decisions to make

The maintainer decides these one at a time. Each decision records its context, every alternative with its pros and
cons, the recommendation and the outcome. The evidence behind them is in
[`evidence/client-and-tracker-behavior.md`](evidence/client-and-tracker-behavior.md).

### D1. What does zero mean?

**Status: decided (maintainer, 2026-12-03 16:46 UTC): option A.**

Context: no BEP defines `0`. BEP 15 lists `num_want` only as `-1 // default`, and BEP 3 does not mention `numwant` at all
(it names only `ip` and `event` as optional announce parameters); see [What the BEPs say](#what-the-beps-say). The decision
therefore rests on what clients mean and on the current HTTP behavior, not on a BEP. Over HTTP `numwant=0` returns no peers; over UDP `num_want = 0` returns up to
74. Example: a client sends `0` on a `stopped` announce because it needs no list. HTTP answers with an empty list; UDP builds
and sends a full list nobody reads. libtorrent, Transmission and aria2 send `0` on purpose to mean "no peers"; no source read
sends `0` to mean "default".

| Option | Behavior | Pros | Cons |
| ------ | -------- | ---- | ---- |
| **A (chosen)** | Zero means zero peers on both protocols. The announce is still processed (the peer is registered, or removed on `stopped`) and the response holds an empty peer list plus the swarm counts | Keeps the working HTTP behavior; literal meaning of "peers wanted"; a `stopped` announce stops building a useless list; no domain special case; needs no tolerance | Visible UDP behavior change; a client that sends `0` and relies on peers over UDP would break (none known); neither BEP backs it explicitly |
| B | Zero means "default" on both protocols | UDP unchanged; most tolerant for a client that sends `0` by mistake | Changes working HTTP behavior; a `stopped` announce keeps getting a useless list; a client can no longer ask for an empty list; it is a tolerance, so the ADR needs evidence and a register row, and there is none |
| C | Leave the disagreement | No work | Contradicts ADR rule 7 (the protocols agree on the verdict for a value both can express) |

Recommendation was A: it is the only option that needs no tolerance and it matches the clients' intent.

### D2. What happens to a value below `-1` over UDP?

**Status: decided (maintainer, 2026-12-03 16:56 UTC): option A.**

Context: `num_want` is a signed 32-bit integer on the wire. BEP 15 defines one negative value, `-1`, meaning "use the
default". Today every value `<= 0` becomes "as many as possible", so `-2` and `i32::MIN` silently behave like `-1`. HTTP cannot
express the case: it parses `u32`, so every negative is rejected. Example: `num_want = i32::MIN` registers the peer and returns
up to 74 peers today. No client sends a value below `-1`, and no tracker gives it a meaning (the ones that read the field as
unsigned cap it to the maximum by accident).

| Option | Behavior | Pros | Cons |
| ------ | -------- | ---- | ---- |
| **A (chosen)** | Reject with a BEP 15 error packet (no source path in the text, as in #2915); the peer is not registered. `-1` stays the default | Follows ADR rules 1 and 3 (strict by default, tolerance needs evidence); the domain never sees a meaningless value; UDP and HTTP both refuse negatives other than the default sentinel; a buggy client gets an error instead of a silent default | A client that sends a garbage negative loses its announce (none known, no packet captures); stricter than every tracker read; one error packet per bad request (bans stay with the ban service) |
| B | Keep normalizing to the default | Zero breakage risk; same as aquatic and the unsigned-reading trackers | A tolerance without evidence (ADR rule 3); needs an ADR register row and a code comment linking the ADR; the silent normalization and the domain special case stay |
| C | `-1` is the default, any other negative means zero peers | No rejection | Invents a meaning nobody asked for; `0` and `-2` would collide silently |

Recommendation was A: it is the ADR's default rule and nothing in the evidence argues for B. A rejection can be relaxed
later with evidence; the cross-cutting rejection counter (sibling issue) will measure real traffic.

### D3. Where does the UDP conversion live, and what does the domain look like?

**Status: decided (maintainer, 2026-12-03 17:00 UTC): option A.**

Context: `udp-core` calls `PeersWanted::from_client_request(i32::from(request.peers_wanted.0))`
(`packages/udp-core/src/services/announce.rs`), and that `tracker-core` function holds the rule (`<= 0` means "as many as
possible"). Wire knowledge (`-1` is the BEP 15 default) and the tolerance sit inside the domain. HTTP builds `PeersWanted` in
`http-core` from a typed `u32`. The repository already has the precedent: for negative byte counts (#2850), `udp-core`
refuses in a fallible `peer_builder::from_request`, which returns `FromRequestError::NegativeNumberOfBytes`, and the domain
never sees the bad value. ADR rules 6, 8 and 9 say the same: refuse at the first project-owned type; the domain carries no
special cases for malformed input.

Sketch of the chosen shape:

```rust
// udp-core
fn peers_wanted(wire: NumberOfPeers) -> Result<PeersWanted, FromRequestError> {
    match i32::from(wire.0) {
        -1 => Ok(PeersWanted::AsManyAsPossible),
        n if n >= 0 => Ok(PeersWanted::only(n.unsigned_abs())),
        n => Err(FromRequestError::PeersWantedBelowDefault { value: n }), // wrapped by UdpAnnounceError::InvalidAnnounceRequest
    }
}
```

| Option | Behavior | Pros | Cons |
| ------ | -------- | ---- | ---- |
| **A (chosen)** | Fallible conversion in `udp-core`; `PeersWanted::from_client_request` is removed from `tracker-core` | Same pattern as the byte-count fix; the domain accepts only values it can represent; the wire rule stays with the wire protocol; the error type names the field; HTTP and UDP both build `PeersWanted` from already valid values | Bigger diff (new error variant, call site, rewriting the `from_client_request` tests whose expectations change); removing a public `tracker-core` function breaks any outside caller (none found in this workspace), so the PR description flags it |
| B | Keep `from_client_request` and add the check inside it | Smallest diff | Wire knowledge stays in `tracker-core`; the function must return `Result` anyway (so it breaks the API too) with an error that cannot name the protocol; contradicts the byte-count precedent and ADR rule 6 |
| C | A new validated newtype in `primitives` (for example `PeersWantedWire`) | Strongest guarantee (ADR rule 9) | Over-engineered: `PeersWanted` is already valid by construction once the bad value is refused; adds a type with one use |

Recommendation was A.

### D4. HTTP `numwant=-1`

**Status: decided (maintainer, 2026-12-03 17:13 UTC): option A.** The maintainer weighs what open-source clients send over what other
trackers accept, and the most used clients over rare ones (see the evidence file). None of libtorrent, Transmission, aria2 or
rtorrent sends HTTP `-1`; closed-source clients are out of scope.

Context: BEP 15 `-1` is a sentinel for "not specified". Over HTTP the parameter is simply omitted. No BEP defines `numwant`
for HTTP (BEP 3 does not mention it); it is a de facto parameter that clients send as a count. After D1 to D3 the domain value is the same for both protocols (default, or a count), so the verdicts agree on
every value except the literal HTTP `-1`. Today HTTP rejects it (`u32` parse). Other trackers differ: chihaya and aquatic
reject it, opentracker maps it to the default, and the JavaScript tracker keeps the negative, so it returns no peers (only
`0` and a non-number select its default there).

| Option | Behavior | Pros | Cons |
| ------ | -------- | ---- | ---- |
| **A (chosen)** | Keep rejecting it | No tolerance without evidence (ADR rule 3); matches chihaya and aquatic; unchanged behavior | UDP accepts `-1` and HTTP refuses the same number; a client that sends HTTP `-1` would be refused; none is known (rtorrent defaults to `-1` but omits it over HTTP, see the evidence) |
| B | Accept it as "default" on HTTP | Same literal verdict on both protocols; tolerant for a client that copies the UDP convention | A tolerance: needs a named client or metric data, an ADR register row and a code comment; widens the parser beyond BEP 3 |

### D5. Where does the parity test live?

**Status: decided (maintainer, 2026-12-03 17:13 UTC): option A, and more than one place where each layer can test something different.**
The root `tests/` crate holds the cross-protocol check. Each layer keeps its own table-driven test over the same value table
(see Regression Test Strategy), because each layer proves a different thing; the layer tests and the root test link to each
other.

How the root test observes the verdict: `http-core`'s `AnnounceService::peers_wanted` is private, so the root test does not
compare `PeersWanted` values. For each value it builds the request from the wire value on both sides (the `i32` field over UDP, the query text over HTTP) and goes up to the point where
the request is accepted or refused (ADR rule 7). Over HTTP that point is the parser for a negative value, so the test parses the
query text with the public `Query` (`FromStr`) and `Announce` (`TryFrom<Query>`) of `http-protocol`, then calls the public
`handle_announce` of `http-core`. Over UDP it calls the public `handle_announce` of `udp-core` with the request. Both run against
the same swarm, and the test compares what comes back: the number of peers in the `AnnounceData`, or the refusal. That covers
parsing, the wire-to-domain conversion and the accept-or-refuse point without widening any visibility. The table asserts the
D4 difference (UDP `-1` accepted as the default, HTTP `-1` refused by the parser) and the shared refusal of `-2` and
`i32::MIN`, instead of listing them as one-protocol rows. The `PeersWanted` value itself
is compared in the per-layer unit tests, where it is visible.

Context: ADR rule 7 asks for a test that sends the same values through both protocols up to the point where the request is
accepted or refused, including the wire-to-domain conversion. `tracker-core` cannot see the protocol packages, so the test
sits in a crate that depends on both `udp-core` and `http-core`.

| Option | Pros | Cons |
| ------ | ---- | ---- |
| **A (chosen)** Root `tests/` crate | Already assembles both protocol cores; matches the testing guide's use of root tests for behavior across services | Further from the code than a package test; slower to compile |
| B A new dev-dependency in `udp-core` on `http-core` (or the reverse) | Closer to the code | Adds a dependency edge between two sibling delivery cores |
| C Two package tests that share one value table (a constant or a small test-support crate) | No new edge; each layer keeps its own test | The table has to live somewhere shared; the two tests can drift unless they are semantically linked |

## Scope

### In Scope

- Make zero mean zero peers over UDP (D1) and refuse UDP values below `-1` (D2), per the
  maintainer's answers.
- Move the UDP wire-to-domain conversion to `udp-core` as a fallible conversion and drop
  `PeersWanted::from_client_request` (D3).
- Tests for every edge case at every layer that handles the value (wire, application, domain, delivery integration, parity), each
  layer proving its own responsibility and naming its counterpart in the neighboring layer (see Regression Test Strategy).
- Fix the stale `num_want` notice in `packages/udp-server/src/lib.rs`, the `numwant` row of the parameter table in
  `packages/axum-http-server/src/lib.rs` ("Not implemented", default `50`), and the doc comments on `PeersWanted` and
  `AnnouncePolicy::max_peers_per_announce`.
- Add a note to DEC-10 in `docs/issues/open/1669-overhaul-packages/DECISIONS.md` that D3 removed
  `PeersWanted::from_client_request`.
- Update the `num_want` row of the ADR inventory (a record of the result, not a rule change), and
  add a register row only if D2 or D4 ends in a tolerance.
- Gather evidence on real clients (T1).
- Amend rule 3 of the inbound tolerance ADR so that evidence is weighed by what open-source clients send, the most used
  ones counting more, and another tracker's tolerance is not evidence by itself. The maintainer asked for this during the
  decisions; it lands in the spec PR as its own commit and is logged in the ADR's `Amendments` section.

### Out of Scope

- Announce `port = 0`, the HTTP `ip` parameter, the scrape info-hash cap and the cross-cutting
  rejection counter: separate issues from the same inventory. If an issue number exists when this
  spec is merged, link it under References; this spec adds the `num_want` event only to the counter
  once it exists, and does not build it.
- The tracker-side cap `max_peers_per_announce` and its default of 74: a policy, not a malformed
  value. A request above the cap is still capped, never rejected.
- Any change to the byte-count fields (`left`, `downloaded`, `uploaded`): issue #2850.
- Banning clients that send a rejected value (the UDP ban service keeps its own rules).

## Architectural Decisions

- Related ADRs: [inbound tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
  (rules 1, 3, 6, 7, 8, 9),
  [keep protocol and domain types decoupled](../../../adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md),
  [tell clients what they can act on](../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)
  (a malformed client value is a bad request, so the refusal of D2 uses the bad-request class).
- ADRs to create: None. The inbound tolerance ADR is amended in place (rule 3, how evidence is weighed): the core
  decision stands and a clause is refined. D2 and D4 ended in rejections, so no tolerance row is added.

## Design and Ownership Review

Not applicable. The work involves no child processes, asynchronous readiness or reusable test
fixtures; it moves one pure conversion and adds tests.

## Bug-Fix Process

Classification: **bug**. The two protocols give different answers to the same announce (zero
peers versus up to 74), and UDP treats a meaningless value as valid. Follow
[fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. Analysis: the table in Background.
2. Reproduce on a real tracker: **done while drafting, outcome Reproduced** (2026-12-03, see
   [`manual-verification-evidence.md`](manual-verification-evidence.md), V1). Over UDP `num_want = 0`, `-1`, `-2` and
   `i32::MIN` each returned all four other peers; over HTTP `numwant=0` returned none and `numwant=-1` was refused.
3. Regression-test boundary: see the next section.
4. Red tests before the fix (T2), then the fix (T3), then green tests and the like-for-like recheck (T6).

## Regression Test Strategy

### Principle: test at the innermost layer that owns the rule, and test each layer's own responsibility

The [testing strategy](../../../testing.md) says to test as close to the code as possible. The rule here is stricter about
edge cases: **a behavior is proved in the innermost layer that can express it, and every outer layer that handles the same
value also gets its own test for its own responsibility.** A test in an outer layer never replaces a test in an inner one.

This matters because the layers deliberately disagree on one thing: the wire layer follows BEP 15 and accepts any `i32`, while
the application layer refuses what the domain cannot represent (ADR rule 6). Each of those two facts is a requirement of its own
layer, so each gets a test, and the pair is linked so a reader of one finds the other.

**Semantic link between layers.** When a value is accepted in one layer and refused or changed in the next, the test in each
layer names its counterpart in a doc comment, following the existing `Refer to the ... counterpart at ...` convention (for
example in `rest-api-protocol`). The comment says what the counterpart proves and why this layer does not.

### Test plan by layer

The value table used by every row is `i32::MIN`, `-2`, `-1`, `0`, `1`, `74`, `75` (above the default cap), `i32::MAX`. HTTP
rows use the same numbers in text form (`-2`, `-1`, `0`, ...), plus `1.1`, `a` and `4294967296` (above `u32::MAX`).

| Layer (package) | What this layer owns | Tests | Counterpart link |
| --------------- | -------------------- | ----- | ---------------- |
| Wire, UDP (`udp-protocol`) | Parses the packet; follows BEP 15, so it does not narrow the type | `parse_bytes` accepts every value of the table, including `i32::MIN` and `-1`, and returns it unchanged | Points to the `udp-core` conversion test: "negative values are refused there, not here" |
| Wire, HTTP (`http-protocol`) | Parses the query string; `u32` only | `0` and positives parse; absent is `None`; `-1`, `1.1`, `a` and overflow are `InvalidParam`; the message holds no source path | Points to the `udp-core` test: "UDP carries the sign on the wire; HTTP cannot" |
| Application, UDP (`udp-core`) | Wire-to-domain conversion (D3): the primary regression tests | Unit table: `-1` gives `AsManyAsPossible`; `0` gives `Only(0)`; positives give `Only(n)`; `-2` and `i32::MIN` give the error. The announce service refuses before the handler registers the peer | Points to the `udp-protocol` test (accepted there) and the domain test (domain never receives a negative) |
| Application, HTTP (`http-core`) | `numwant` to `PeersWanted` | `None` gives `AsManyAsPossible`; `Some(0)` gives `Only(0)`; `Some(n)` gives `Only(n)` | Points to the `udp-core` table: same expected `PeersWanted` for the same count |
| Domain (`tracker-core`) | What each `PeersWanted` means | `Only(0)` limits to `0` peers and the announce still registers the peer and returns the swarm counts; `AsManyAsPossible` limits to the cap; `Only(n)` above the cap is capped, never refused. No negative case exists: the type cannot hold one, and that is the point | Points to the `udp-core` test: "the refusal of negatives lives there" |
| Delivery integration (`udp-server`, `axum-http-server`) | The observable wire behavior | UDP: `num_want = 0` returns an empty peer list with correct counts; `-2` returns an error packet whose text holds no source path and the peer is not registered. HTTP: `numwant=0` returns an empty list with correct `complete` and `incomplete` | Each names its sibling in the other protocol |
| Parity, root `tests/` crate (D5) | Rule 7: both protocols give the same verdict in one place | The same value table through the UDP path and the HTTP path up to the accept-or-refuse point, parsing the HTTP query text with `http-protocol`'s public `Query` and `Announce` before `http-core`'s `handle_announce`, calling `udp-core`'s `handle_announce` for UDP, against the same swarm, and comparing the number of peers in the returned `AnnounceData`, or the refusal (the `PeersWanted` value is compared in the layer unit tests, because `http-core`'s `peers_wanted` is private). The table asserts the D4 difference (UDP `-1` accepted, HTTP `-1` refused) and the shared refusal of `-2` and `i32::MIN`; only the rows one wire format cannot carry at all (HTTP `1.1`, `a`, above `u32::MAX`) are listed with the intended verdict and the reason | Names every layer test above, and each layer test names this one |

### Record of the test plan (T2)

For every row of the layer table: what was done, and the run before the fix. The failing output is in
[`evidence/red-tests-before-the-fix.txt`](evidence/red-tests-before-the-fix.txt). The conversion unit table in
`udp-core` arrived with the fix, so its red run is a mutate-then-restore run (the old mapping put back inside
`peers_wanted`), recorded in
[`evidence/mutation-run-peers-wanted.txt`](evidence/mutation-run-peers-wanted.txt).

| Layer | Test | Before the fix |
| ----- | ---- | -------------- |
| Wire, UDP | `it_should_parse_every_value_of_the_peers_wanted_field_unchanged` (`udp-protocol`), added; the quickcheck round-trip already covered any `i32` | Passes: the wire layer is right, and the test pins it |
| Wire, HTTP | `it_should_parse_zero_and_a_count_as_the_numwant_param`, `it_should_leave_the_numwant_param_empty_when_the_query_does_not_have_it` and `it_should_fail_if_the_numwant_param_is_not_an_unsigned_32_bit_integer` (`http-protocol`), added | Passes: the parser already refuses `-1`, `-2`, `i32::MIN`, `1.1`, `a` and `4294967296` with a message that holds no source path |
| Application, UDP | `it_should_return_no_peers_but_the_swarm_counts_when_the_client_wants_zero_peers`, `it_should_return_the_number_of_peers_the_client_wants_capped_by_the_swarm`, `it_should_reject_a_number_of_peers_wanted_below_the_default_sentinel_and_not_register_the_peer` and `..._before_revealing_whether_the_torrent_is_whitelisted` (`udp-core` announce service), added. The unit table of the conversion function is added with T3, because the function does not exist yet | **Red** for four of them: `0` returns the other peers, `-2` and `i32::MIN` are accepted and register the peer, and a listed tracker answers "not whitelisted" before it looks at the value. The cap and default cases pass |
| Application, HTTP | `it_should_translate_numwant_into_the_number_of_peers_wanted` gets the cases `0`, `1` and `u32::MAX` (`http-core`) | Passes: no production change on HTTP (T4) |
| Domain | `it_should_return_no_peers_but_register_the_peer_and_count_the_swarm_when_zero_peers_are_wanted` and `it_should_remove_the_peer_and_return_no_peers_when_a_stopped_announce_wants_zero_peers` (`tracker-core`), added. The `from_client_request` test is rewritten with T3, because it tests the removed function | Pass: the domain already treats `Only(0)` as zero peers |
| Delivery, UDP | `it_should_return_no_peers_but_the_swarm_counts_when_the_client_wants_zero_peers`, `it_should_return_the_other_peers_when_the_client_wants_the_default_number_of_peers` and `it_should_reject_a_number_of_peers_wanted_below_the_default_sentinel_with_a_message_that_names_the_field_and_holds_no_source_path` (`udp-server` contract tests, real sockets), added | **Red** for zero and for the values below `-1`; the default passes |
| Delivery, HTTP | `should_return_no_peers_but_the_swarm_counts_when_numwant_is_zero` added; `should_fail_when_the_numwant_param_is_invalid` gets `-2`, `-2147483648` and `4294967296` (`axum-http-server`) | Pass |
| Parity | `tests/num_want_parity.rs`: the value table through both protocols, the absent-versus-default row, and the rows only HTTP can carry (`1.1`, `a`, `4294967296`) with the reason | **Red**: UDP accepts `i32::MIN` and `-2` and answers `0` with 74 peers; every other row agrees |

Not added, with the reason: a `udp-server` handler-level test (the contract tests and the service tests already cover the
same behavior at both sides of it), and a domain test with a negative value (the type cannot hold one). The UDP refusal contract test checks the error text; that the refused peer is not registered is proved by the `udp-core` service test (`it_should_reject_a_number_of_peers_wanted_below_the_default_sentinel_before_registering_the_peer`) and by V2, not by that test.

### Boundary choice, as the bug-fix process requires

The smallest deterministic maintained test that fails for the defect and passes for the fix is the `udp-core` unit table: it
fails today (`-2` is accepted, `0` maps to the maximum) and passes after the change. The domain, wire, integration and
parity tests exist because each protects a different responsibility, not because the unit test is weak. T2 records, for
every row above, whether the test is added, already exists, or is not needed, and why.

### Edge cases the plan must not forget

- `i32::MIN` and `i32::MAX` (sign and overflow boundaries); `-1` (the sentinel) next to `-2` (the first refused value);
  `0` (zero peers) next to `1`.
- A value above `max_peers_per_announce` that the wire can carry (any positive `i32` over UDP, any `u32` over HTTP): capped, never refused. A value the wire type cannot hold is refused by the parser (HTTP above `u32::MAX`).
- A `stopped` announce with `0`: the peer is removed and the response is empty, over both protocols.
- The error text for a refused value holds no source path.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Gather client evidence and confirm D1 to D5 | Done in `evidence/client-and-tracker-behavior.md` (open-source clients and trackers, with file and line; rtorrent's wire values read in `rakshasa/libtorrent`; closed-source clients out of scope by maintainer decision). The maintainer decided D1 to D5 on 2026-12-03 (see Decisions). |
| T2 | DONE | Add the red tests, one set per layer | Follow the layer table in Regression Test Strategy: wire, application, domain, delivery integration and parity, each with its own tests and a counterpart comment naming the test in the neighboring layer. For every row record whether the test is added, already exists or is not needed, and why. The tests that can fail on today's code are shown failing for the right reason; record the output. |
| T3 | DONE | UDP fallible conversion | Implement D1 to D3 in `udp-core`; remove `PeersWanted::from_client_request`. The refusal is a new `FromRequestError` variant carried by the existing `UdpAnnounceError::InvalidAnnounceRequest`, **not** a new `UdpAnnounceError` variant: `UdpAnnounceError` is `#[non_exhaustive]` and `udp-server` maps unknown variants to an internal failure (`packages/udp-server/src/error.rs`, `_ => internal_failure(..)`; `packages/udp-server/src/event.rs`, `unknown => Self::InternalServer(..)`), while `InvalidAnnounceRequest` already maps to the bad-request text and event, as for the negative byte counts. The text names the field and the value and holds no source path. |
| T4 | DONE | HTTP verification | No HTTP production change (D4 keeps rejecting `numwant=-1`). Confirm the `numwant=0` behavior and the refusals of `-1` and `-2` with the new tests. |
| T5 | DONE | Documentation | Fix the `udp-server` notice, the `numwant` row in the `axum-http-server` crate docs, and the `PeersWanted` and `AnnouncePolicy` doc comments; add the DEC-10 note; update the ADR inventory row. No register row: D2 and D4 chose rejection. |
| T6 | DONE | Verification and close-out | Green tests, like-for-like recheck of the reproduction, `linter all`, acceptance review, completion review. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The client evidence document and the recorded decisions | Commit after the maintainer approves the decisions. |
| T2 | The red tests | Commit after the failing run is recorded. |
| T3 | The fallible conversion, the removed constructor and the error variant | Commit after the focused tests pass. |
| T4 | HTTP test changes, if any | Commit after the focused tests pass. |
| T5 | Documentation and ADR inventory row | Commit after `linter markdown` and `linter cspell`. |
| T6 | Verification evidence and completion records | Keep separate when it helps review. |

Use the `write-unit-test` skill for T2 and record the design review it requires. Sign every
commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/num-want-parity/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5) - Verified the reported finding against `torrust/develop` at `7db78c6a5`; drafted this spec - `packages/tracker-core/src/announce_handler.rs`, `packages/http-core/src/services/announce.rs`
- 2026-12-03 16:46 UTC - Claude Code (Sonnet 5.5) - Read other clients and trackers at pinned commits and recorded the result with file and line; maintainer decided D1 (option A) - `evidence/client-and-tracker-behavior.md`
- 2026-12-03 16:56 UTC - Claude Code (Sonnet 5.5) - Maintainer decided D2 (option A, reject below `-1` over UDP) - `evidence/client-and-tracker-behavior.md`
- 2026-12-03 17:00 UTC - Claude Code (Sonnet 5.5) - Maintainer decided D3 (option A, fallible conversion in `udp-core`); recorded every alternative with pros and cons for D1 to D5; added the layered test strategy with semantic links between layers - `ISSUE.md`
- 2026-12-03 17:04 UTC - Claude Code (Sonnet 5.5) - Read rtorrent's tracker code in `rakshasa/libtorrent` (omits HTTP `numwant` when negative) and opentracker's history for its negative-as-default line (no recorded reason) - `evidence/client-and-tracker-behavior.md`
- 2026-12-03 17:13 UTC - Claude Code (Sonnet 5.5) - Maintainer decided D4 (option A, keep rejecting HTTP `numwant=-1`) and D5 (option A, root `tests/` crate plus table-driven tests in each layer); closed-source clients are out of scope; the maintainer asked to amend the inbound tolerance ADR to weigh evidence by client popularity, open source only - `ISSUE.md`
- 2026-12-03 17:54 UTC - Claude Code (Opus 5.5) - Answered review rounds 1 and 2 of PR #3146 (da2ce7): BEP statements, error class, parity path through the HTTP parser, reproduction (Reproduced), stale HTTP docs, DEC-10 and #2246 citations, T1 done - `manual-verification-evidence.md`, `docs/pr-reviews/pr-3146-review/PR-REVIEW.md`
- 2026-12-03 21:43 UTC - Claude Code (Opus 5.5) - Spec-only PR #3146 merged (maintainer and da2ce7 ACK); created issue #3173 and moved this spec to `docs/issues/open/3173-num-want-parity/` - `ISSUE.md`
- 2026-12-11 13:06 UTC - Claude Code (Sonnet 5.5) - Implementation started on branch `3173-num-want-parity`: T2 done, the red tests for every layer and the red runs recorded - `evidence/red-tests-before-the-fix.txt`, `tests/num_want_parity.rs`
- 2026-12-11 13:10 UTC - Claude Code (Sonnet 5.5) - T3 done: `udp-core` converts `num_want` in `peer_builder::peers_wanted` (`-1` is the default, `0` is zero peers, below `-1` is refused with `FromRequestError::PeersWantedBelowDefault`) before the whitelist check; `PeersWanted::from_client_request` is removed; the red tests are green - `packages/udp-core/src/peer_builder.rs`, `packages/udp-core/src/services/announce.rs`, `packages/tracker-core/src/announce_handler.rs`
- 2026-12-11 13:12 UTC - Claude Code (Sonnet 5.5) - T4 done (no HTTP production change; the new HTTP tests pass: `numwant=0` gives no peers, every negative value is refused). T5 done: the `udp-server` notice, the `axum-http-server` `numwant` row, the `PeersWanted` and `AnnouncePolicy` doc comments, the DEC-10 note, the ADR inventory row and its Amendments entry - `packages/udp-server/src/lib.rs`, `packages/axum-http-server/src/lib.rs`, `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- 2026-12-11 13:18 UTC - Claude Code (Sonnet 5.5) - T6 manual recheck done: V2 (UDP and HTTP like-for-like, Fixed) and V3 (aria2 `stopped` with `numwant=0`, Verified) recorded in `manual-verification-evidence.md`; evidence files in `evidence/recheck-*.txt`
- 2026-12-11 13:20 UTC - Claude Code (Sonnet 5.5) - T6 done: completion review recorded (no retrospective needed); the acceptance criteria stay unticked for the task reviewer
- 2026-12-11 13:34 UTC - Claude Code (Sonnet 5.5) - Review of PR 3223: M3 reopened as BLOCKED, because it names a real client over UDP and aria2 (HTTP only) and `tracker_client` do not satisfy it; T6 is back to IN_PROGRESS until that run exists. The curl lines of the recheck evidence were quoted.
- 2026-12-11 14:27 UTC - Claude Code (Sonnet 5.5) - Review of PR 3223 (da2ce7): the description of PR 3223 now says `Related to #3173` instead of `Closes #3173` and states that M3 is blocked, so merging it does not close the issue while M3 is open. The close-up pull request closes the issue once M3 has run or the maintainer accepts the gap in writing. This is the author's conservative choice, pending the maintainer's decision.
- 2026-12-11 16:38 UTC - Claude Code (Sonnet 5.5) - Maintainer decision on M3, given in chat in this implementation session on 2026-12-11: M3 does not need a real UDP client, because it mixes a smoke test with a survey of what clients send, which are different goals; the fix is verified by the value-table tests and by V2, and the real-client observation (aria2 sends `numwant=0` on `stopped`) is client-inventory evidence. M3 is reworded and marked DONE, T6 is DONE, and PR 3223 says `Closes #3173` again. This supersedes the two progress-log entries above that kept M3 BLOCKED and the pull request at `Related to #3173`; they stay as the history. No real UDP client run exists.
- 2026-12-14 10:19 UTC - Claude Code (Sonnet 5.5) - Close-up after the merge of PR 3223 (`d5d037a98`, issue closed): independent task review round 1 run by a fresh Opus 5.5 agent with the `task-reviewer` role (`agent-replies/task-reviewer-pr3223-r1.json`): AC1 to AC9 pass; the verdict was `REVIEW_FAILED` on one blocking item only, the completion review ("no retrospective needed"). Fixed here: `implementation-retrospective.md` added and the completion review points to it; the "for the task reviewer to confirm" markers now cite the review.
- 2026-12-14 10:19 UTC - Claude Code (Sonnet 5.5) - On the review's remark that the M3 decision has no forge source (also finding F19 of the audit of PR 3223): the record of the decision is the entry above, in this spec in git; per repository policy 9 (Git is the source of truth, GitHub a mirror) no GitHub comment is required to make it valid, and none was written. This entry, not a comment, is what a later reader checks.
- 2026-12-14 10:19 UTC - Claude Code (Sonnet 5.5) - Status after the review: not fixed here and left to the maintainer's decision, the review's code-level minor findings: three wrong counterpart references in code comments (the axum zero-peers test, the `tracker-core` comment, the header of `tests/num_want_parity.rs`; the `http-core` comment points to a test that does not assert `PeersWanted`), the parity test counting any refusal as `Refused` (it should match `PeersWantedBelowDefault` over UDP and `InvalidParam` for `numwant` over HTTP), and the UDP refusal contract test checking only the error text (non-registration is proved in the `udp-core` service test and in V2).
- 2026-12-14 10:19 UTC - Claude Code (Sonnet 5.5) - The spec folder was moved from `docs/issues/open/` to `docs/issues/closed/` (issue #3173 closed by the merge of PR 3223); `status`, `spec-path`, `related-pr` and `last-updated-utc` updated, and the live references in the specs of #3163 and #3205 now point here.
- 2026-12-14 10:26 UTC - Claude Code (Sonnet 5.5) - Catch-up entry for the review rounds, which the log did not follow: PR 3223 went through six review rounds (19 findings, F1 to F19, in the audit `docs/pr-reviews/pr-3223-review/PR-REVIEW.md`); da2ce7 approved head `ffb9b117a` (review 6303976802, with one Nit about the commit `8dbb326b1` carrying two independent fixes, which the history keeps), the maintainer and da2ce7 each posted `ACK ffb9b117a`, and the pull request merged on 2026-12-11 at 21:12 UTC as `d5d037a98`. The box "Spec progress is up to date before each commit" stays unticked: that commit changed the evidence file and neither file's `last-updated-utc` moved, and the log had no entry for round 6, so the claim cannot be shown.
- 2026-12-14 10:26 UTC - Claude Code (Sonnet 5.5) - Independent task review round 2 (`agent-replies/task-reviewer-pr3223-r2.json`), run on the close-up tree before it was committed: it found `linter all` failing on a spelling in the retrospective and two progress-log entries with an unfilled time placeholder, both mine and fixed here, and asked for two statements of the retrospective to be reworded, also done. The code-level minor findings stay open as listed in the entry above.
- 2026-12-14 11:43 UTC - Claude Code (Sonnet 5.5) - On the maintainer's word ("Same PR is fine"), the code-level minor findings of the task review are fixed in the close-up pull request, in two commits: `docs(num-want): point the counterpart comments at the tests that exist (#3173)` (the axum zero-peers comment, the `tracker-core` comment and the `http-core` comment) and `test(num-want): count only the num_want refusals as refused in the parity test (#3173)` (the parity test now counts as refused only `PeersWantedBelowDefault` over UDP and an `InvalidParam` for `numwant` over HTTP, and its header names `peer_builder.rs`). The remark on the UDP refusal contract test is answered by the note in the test plan: non-registration is proved by the `udp-core` service test and by V2. This supersedes the entry above that left them open; it stays as history.

## Acceptance Criteria

Written for the decisions D1 to D5 as the maintainer took them on 2026-12-03.

- [x] AC1: A UDP announce with `num_want = 0` returns an empty peer list and the correct swarm counts; an HTTP announce with `numwant=0` does the same.
- [x] AC2: A UDP announce with `num_want = -1` returns the default number of peers, equal to an HTTP announce without `numwant`.
- [x] AC3: A UDP announce with `num_want` below `-1` (including `i32::MIN`) gets a BEP 15 error packet with the bad-request text (`Invalid announce request: ...`) that names the field and the value and holds no source path; the request is recorded as a bad request, not an internal failure, and the peer is not registered.
- [x] AC4: A positive `num_want` or `numwant` above `max_peers_per_announce`, up to what the wire type holds (`i32::MAX` over UDP, `u32::MAX` over HTTP), is capped, never rejected, on both protocols.
- [x] AC5: `PeersWanted::from_client_request` no longer exists; the UDP conversion is fallible and lives in `udp-core`.
- [x] AC6: A parity test sends one value table through both protocols up to the accept-or-refuse point from the wire value (HTTP from the query text through the public `http-protocol` parser; UDP from an `AnnounceRequest` built from the `i32`, whose byte parsing the `udp-protocol` tests pin; then each service's public `handle_announce`) against the same swarm and compares the number of peers returned, or the refusal, asserting the D4 difference for `-1` and the shared refusal of `-2`; the cases only one protocol can express are listed with the reason.
- [x] AC7: The `udp-server` notice about `num_want` being ignored is gone, the `axum-http-server` crate docs no longer say `numwant` is not implemented or default to `50`, the `PeersWanted` doc comments match the behavior, and DEC-10 notes the removal of `from_client_request`.
- [x] AC8: The ADR inventory row for `num_want` records the result; a register row exists if and only if a tolerance was chosen.
- [x] AC9: Every row of the layer table in Regression Test Strategy has its test or a recorded reason for none, the edge-case list is covered, and each test whose value is accepted in one layer and refused in the next names its counterpart in a doc comment.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-udp-core`, `-p torrust-tracker-http-core`, `-p torrust-tracker-core`
  and the integration tests of `torrust-udp-tracker-server` and `torrust-axum-http-tracker-server`
  (confirm the package names with `cargo metadata --no-deps` when implementing)
- The parity test, wherever D5 puts it
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Reproduce the zero disagreement before the fix | Run the tracker (`run-tracker-locally`); announce four leechers over UDP to one torrent; announce a fifth peer over UDP with `num_want = 0`, then a sixth peer over HTTP with `numwant=0` (the V1 steps) | Before: UDP lists peers, HTTP lists none. After: both list none | DONE (before: Reproduced; after: Fixed) | `manual-verification-evidence.md` sections V1 and V2 |
| M2 | Default and negative values over UDP | Same swarm; UDP announces with `num_want` of `-1`, `-2` and `i32::MIN` | `-1` lists peers; `-2` and `i32::MIN` get an error packet | DONE (before: `-2` and `i32::MIN` accepted; after: error packet) | `manual-verification-evidence.md` sections V1 and V2 |
| M3 | Behaviour on `stopped` and zero peers (smoke test, not a client survey) | Over UDP: `tracker_client` announces `started` and then `stopped` with `--peers-wanted=0` against the local tracker (V2). Over HTTP: a real client, aria2, starts and quits against it (V3) | The `stopped` announce succeeds, the peer is removed, the response holds no peers | DONE. The UDP half ran with `tracker_client`, not a real client; the original wording asked for a real UDP client such as Transmission or qBittorrent, which was not run. The maintainer decided on 2026-12-11 that it is not needed: the fix is checked by value-table tests and V2, and what real clients send is client-inventory evidence for the ADR, a different goal | `manual-verification-evidence.md` sections V2 and V3 |

Notes: manual verification is mandatory and is a real use of the tracker, not a rerun of the
automated tests. Record the toolchain or runtime for every command result. Create
`manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`. Run the
final recheck after the last production change, including changes made to answer review findings.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | DONE | `it_should_return_no_peers_but_the_swarm_counts_when_the_client_wants_zero_peers` (udp-core, udp-server), `should_return_no_peers_but_the_swarm_counts_when_numwant_is_zero` (axum-http-server), `tests/num_want_parity.rs`; V2 (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC2 | DONE | `it_should_return_the_number_of_peers_the_client_wants_capped_by_the_swarm`, `an_absent_numwant_over_http_gives_the_same_answer_as_the_default_num_want_over_udp`; V2 (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC3 | DONE | `it_should_reject_a_number_of_peers_wanted_below_the_default_sentinel_*` (udp-core), the udp-server contract test and the `error.rs` text test; V2 (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC4 | DONE | `tests/num_want_parity.rs` (80 other peers, the limit 74, so `75` and `i32::MAX` return 74 over UDP and HTTP); the udp-core service test caps by the swarm only (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC5 | DONE | `peer_builder::peers_wanted` in `packages/udp-core/src/peer_builder.rs`; `from_client_request` removed (`grep` finds none) (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC6 | DONE | `tests/num_want_parity.rs` (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC7 | DONE | commit "docs(announce): fix the stale num_want and numwant documentation (#3173)" (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC8 | DONE | same commit: ADR inventory row and Amendments entry; no register row (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |
| AC9 | DONE | red-test record `evidence/red-tests-before-the-fix.txt`, the record of the test plan in this spec, counterpart comments in each layer's tests (confirmed by the independent task review, `agent-replies/task-reviewer-pr3223-r1.json`) |

## Risks and Trade-offs

- **UDP zero becomes visible behavior change.** A client that sends `0` and relies on getting a
  list gets none. Mitigation: T1 found no such client among the open-source clients read, and the
  ones read send `0` to mean "no peers"; HTTP already behaves this way. No BEP defines `0`, so the BEPs neither support nor
  forbid it. If T1 finds one, D1 flips to the alternative or a tolerance is
  registered with its evidence.
- **Rejecting `< -1` could lock out a client we do not know.** Mitigation: the rejection is a
  normal error packet naming the field; the cross-cutting rejection counter (sibling issue) will
  measure it; a tolerance row can be added later with evidence.
- **Source reading, not captures.** The client evidence comes from reading source at pinned commits, not from packet
  captures; a client's behavior can depend on its configuration. The qBittorrent and Deluge repositories were not
  read.
- **Test placement.** The parity test needs a crate that sees both protocol cores. The root crate already depends on
  both, so D5 adds no dependency edge, and it uses only public APIs (`handle_announce`), so no visibility is widened.
- **The cap is not malformed input.** Treating "above the cap" as an error would break every
  client that asks for 200. The spec keeps capping.

## Open Questions for the Maintainer

1. D1: decided, zero peers on both protocols.
2. D2: decided, reject below `-1` on UDP.
3. D3: decided, fallible conversion in `udp-core`, domain constructor removed.
4. D4: decided, keep rejecting HTTP `numwant=-1`.
5. D5: decided, root `tests/` crate plus table-driven tests in each layer.
6. Is this a standalone issue, or should it be linked to a parent EPIC? None is established in
   this spec; the maintainer links sub-issues.

## Implementation Completion Review

- Retrospective: [`implementation-retrospective.md`](implementation-retrospective.md). The first rationale, "Not needed", written on 2026-12-11 at 13:20 UTC before the review rounds, is withdrawn: the independent task review (`agent-replies/task-reviewer-pr3223-r1.json`, finding "completion review") showed that M3 changed shape, that five of my own records over-claimed, and that the review ran six rounds, past the five-round limit. The retrospective records those, their causes and what to change; the progress log below says when it was added.
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`
  in this directory; otherwise record in the progress log why none was needed.

## References

- Related issues: #2842 (the ADR and its task T4), #2838 and #2850 (negative byte counts, same
  design), #569 (closed: `num_want` was ignored), #2915 (failure reasons hold no source path)
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- Evidence: [`evidence/client-and-tracker-behavior.md`](evidence/client-and-tracker-behavior.md)
- Specifications: [BEP 15](https://www.bittorrent.org/beps/bep_0015.html) (`num_want`, only `-1 // default`),
  [BEP 3](https://www.bittorrent.org/beps/bep_0003.html) (does not define `numwant`). `numwant` for HTTP has no BEP; it is
  a de facto parameter, see [What the BEPs say](#what-the-beps-say).
