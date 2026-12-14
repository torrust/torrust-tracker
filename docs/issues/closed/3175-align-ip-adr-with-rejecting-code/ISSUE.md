---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3175
spec-path: docs/issues/closed/3175-align-ip-adr-with-rejecting-code/ISSUE.md
branch: "3175-align-ip-adr-with-rejecting-code-spec"
related-pr: 3248
last-updated-utc: "2026-12-14 16:18"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
    - fix-bug
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-adr/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/index.md
    - packages/axum-http-server/src/lib.rs
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-core/src/services/announce.rs
    - packages/http-protocol/src/v1/services/peer_ip_resolver.rs
    - packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs
    - docs/issues/closed/3175-align-ip-adr-with-rejecting-code/manual-verification-evidence.md
    - packages/configuration/docs/migrate-v2-to-v3.md
    - docs/issues/closed/1987-add-config-option-to-use-ip-from-announce-query-string/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3175 - Align the HTTP announce `ip` ADR with the code and reject an empty `ip=`

## Goal

The ADR for the HTTP announce `ip` parameter and the code say opposite things about a non-IP value.
Make them agree, reject an empty `ip=` like every other malformed value (the one case the code
still tolerates, without evidence), and pin the agreed behavior with tests.

## Background

This is a finding from the inventory of inbound leniencies in the ADR of #2842
(`20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`). Its
task T4 asked for one follow-up issue per leniency; this is the one for the `ip` parameter. The
verification below was done on `torrust/develop` at the time of writing.

### What the ADR says

`20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md` (issue #1985, merged
2026-07-16) decides, in its Decision section:

> Non-IP values (including DNS names) are silently ignored; the tracker falls back to the
> connection IP.

Its last paragraph leaves the door open: "A future issue may choose to return an explicit parse
error for non-IP values (e.g. DNS names) instead of silently ignoring them. Clients MUST NOT send
hostnames in the `ip` field when communicating with Torrust Tracker."

### What the code does

Commit `3820989e6` (`feat(http): validate announce query IP overrides`, 2026-08-19, the work of
the `use_ip_from_query_string` option) took that door. The ADR was not updated.

| Request `ip` value                    | Parsed as                         | Result today                                              |
| ------------------------------------- | --------------------------------- | --------------------------------------------------------- |
| absent                                | `PeerIp::Absent`                  | resolved client address (see below)                       |
| `ip=` (empty)                         | `PeerIp::Empty`                   | resolved client address (see below); the only non-literal form that is not rejected |
| IPv4 or IPv6 literal                  | `PeerIp::Literal`                 | used if `use_ip_from_query_string` is on; `PeerIpOverrideDisabled` error if off |
| DNS name (`localhost`, `example.com`) | `PeerIp::DnsName`                 | rejected, `PeerIpDnsNameUnsupported`, with any policy     |
| other non-empty (`999.999.999.999`)   | `PeerIp::Invalid`                 | rejected, `PeerIpInvalid`, with any policy                |
| bad percent encoding (`%ZZ`)          | `ParseAnnounceQueryError`         | rejected before the service is reached                    |

The **resolved client address** of the absent and empty rows is not always the IP of the TCP
connection. `select_peer_ip_with_policy` starts from the client address the HTTP server resolved,
and `external_ip_for_loopback_connection` may replace it:

1. Without a reverse proxy (`network.on_reverse_proxy = false`), it is the IP of the connection.
2. Behind a reverse proxy (`network.on_reverse_proxy = true`), it is the right-most address of the
   `X-Forwarded-For` header (`ClientIpSources` in
   `packages/http-protocol/src/v1/services/peer_ip_resolver.rs`).
3. If the address from step 1 or 2 is a loopback address and `network.external_ip` is set, the
   tracker uses `network.external_ip` instead.

This is the order of the code: `resolve_remote_client_addr` in
`packages/http-protocol/src/v1/services/peer_ip_resolver.rs` takes the right-most
`X-Forwarded-For` address when the reverse proxy mode is on, and
`external_ip_for_loopback_connection` replaces only an address that is itself a loopback address.
The precedence list of step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` gives another
order: `network.external_ip` for a loopback connection (its step 2) before the right-most
`X-Forwarded-For` address (its step 3). With a reverse proxy on the same host it suggests that
`external_ip` wins, while the code keeps the forwarded address. That list is a further stale
statement (Scope, T4). The loopback replacement applies only to the absent and empty rows; a
literal accepted under `use_ip_from_query_string` is used as sent.

Evidence:

- Classification: `PeerIp::from_raw` and `is_dns_name` in
  `packages/http-protocol/src/v1/requests/announce.rs`.
- Policy: `AnnounceService::select_peer_ip_with_policy` in
  `packages/http-core/src/services/announce.rs` (the two `Err` arms); failure-reason texts
  "DNS names are not supported for the announce ip parameter" and "The announce ip parameter must
  be an IPv4 or IPv6 literal".
- Unit tests: `it_should_reject_a_dns_name_peer_ip_under_any_override_policy` and
  `it_should_reject_an_invalid_peer_ip_under_any_override_policy` (same file).
- Contract test:
  `it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters` in
  `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs`.
- The ADR of #2842 already records the gap in its inventory table: "The difference between that
  ADR and the code needs its own follow-up; no metric".

So the finding is confirmed, with two details the original report did not have: an empty `ip=` is
still tolerated (and falls back to the resolved client address), and a valid literal is itself rejected when
`use_ip_from_query_string` is off. The old ADR is silent on the second one because the option did
not exist when it was written.

### The empty `ip=` is the only empty optional parameter that is accepted

Read from `packages/http-protocol/src/v1/requests/announce.rs` on 2026-12-03 (the other parameters
were not sent to a running tracker; `compact` was not read):

| Optional parameter               | Empty value (`param=`)                                                         |
| -------------------------------- | ------------------------------------------------------------------------------ |
| `ip`                             | accepted (`PeerIp::Empty`), handled as absent                                  |
| `numwant`                        | rejected: `u32::from_str("")` fails, `InvalidParam`                            |
| `downloaded`, `uploaded`, `left` | rejected: `u64::from_str("")` fails, `InvalidParam`                            |
| `event`                          | rejected: only `started`, `stopped`, `completed` and the word `empty` parse    |

The spec of #1987 gives the reason for accepting `ip=`: it "deliberately supports clients that
automatically emit all known query parameter names while omitting values that are not relevant".
It names no client. Read literally, it describes a client that sends every known parameter name,
with an empty value where it has none to give. On a regular announce (no `started`, `stopped` or
`completed` event) such a client has no event to give, so it sends `event=`, which is rejected (the
table above): it already fails today on every regular announce. The reading does not show that it
sends `numwant=`: a client usually has a value for `numwant`. A client that sends an empty `ip=`
and no empty `event=` is possible, and none is known; the libtorrent source below sends neither.
BEP 3 does not define an empty `ip`.

### Evidence from one client family: libtorrent

Gathered on 2026-12-03 by the agent session that owns PR #3142, by reading libtorrent's source on
branch `RC_2_0` (<https://github.com/arvidn/libtorrent/tree/RC_2_0>, the engine of qBittorrent),
files `src/http_tracker_connection.cpp` and `include/libtorrent/settings_pack.hpp`:

- The HTTP announce adds `&ip=` only when `anonymous_mode` is off and the `announce_ip` setting is
  not empty (plus an I2P branch that sends the I2P endpoint). It never sends an empty `ip=`.
- It omits `event` for a regular announce; it never sends `event=`.
- The documentation comment of `announce_ip` says the setting is only for a seed on the same host
  as the tracker: "Do not set this option unless you also control the tracker".

Limits: one client family and one branch, read from source, not captured from a running client.
Transmission and other clients were not checked.

### The rule that applies

The ADR of #2842 says to reject a malformed inbound value unless real clients need the tolerance.
The code already follows it. The old ADR's own evidence points the same way: opentracker and
chihaya accept only IP literals, and "no known client sends a hostname in this field", so there is
no known client to protect with a silent fallback.

## Decision

| Option                                                         | Effect                                                                                                         |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| **A. Amend the old ADR to match the code (chosen)**            | Non-IP, non-empty values are rejected with a distinct failure reason. No code change for them (the empty `ip=` is decided below). ADR, tests and docs agree. |
| B. Restore the tolerance                                       | Ignore non-IP values again. Needs evidence of a real client that sends a hostname or garbage in `ip`; a code change, and the #2842 rule would need an exception. |

The maintainer, `josecelano`, chose **A** on 2026-12-03. He gave this decision, like the others
in this section, outside GitHub, in the agent session that owns PR #3142; they are recorded in
[PR comment 7385042131](https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7385042131). No client evidence for B is
known, and B would reverse a behavior that has been in `develop` since 2026-08-19. For the values
the code already rejects, Option A needs no code change.

### The empty `ip=` is rejected too (one code change)

In review round 1 the empty `ip=` fallback was kept. Later on 2026-12-03 the maintainer reversed
that (given outside GitHub in the same session, recorded in PR comment 7385042131, item 5), after the comparison in Background showed that `ip` is the only optional parameter whose
empty value is accepted: **an empty `ip=` is rejected**. His reasons:

- Be coherent with the rule of the #2842 ADR: a tolerance needs recorded evidence, and a decision
  is not made on an impression of what BitTorrent clients do.
- The tolerance comes back only when it is shown that real clients send an empty `ip` (alone, or
  together with the other empty parameters). It is then added as a row of the register of
  tolerances, with that evidence.
- The E2E tests run a real qBittorrent client against the tracker in CI
  (`qbittorrent_e2e_runner`: in the `Test (Docker)` job of `.github/workflows/container.yaml` for a
  pull request into `develop`, and in the `docker-e2e` job of `.github/workflows/testing.yaml`
  where `container.yaml` does not run). They fail if the change breaks
  what that client sends.

The reason #1987 gives for the tolerance names no client (Background). Read literally, it
describes a client that sends every known parameter name with an empty value where it has none,
and such a client sends `event=` on a regular announce, which is rejected: it already fails on
every regular announce. It does not cover a client that sends an empty `ip=` and no empty
`event=`: such a client is possible, and none is known.

The agreed behavior:

- An absent `ip` uses the resolved client address (the three cases in Background). Absent is the
  only way to send no peer IP.
- An empty `ip=`, a DNS name, another value that is not an IP literal, and malformed percent
  encoding are rejected, each with a client-visible failure reason, under any policy.
- A valid IPv4 or IPv6 literal is used when `use_ip_from_query_string` is on and rejected
  (`PeerIpOverrideDisabled`) when it is off. Rejecting it with the option off was a deliberate
  decision of #1987 and stays.

Proposed shape of the code change (the implementer may refine it; a different client-visible text
needs the maintainer): the parser keeps classifying `ip=` as `PeerIp::Empty`, and
`select_peer_ip_with_policy` returns `HttpAnnounceError::PeerIpInvalid` for it, so the client
reads "The announce ip parameter must be an IPv4 or IPv6 literal". No new error variant.

With this, the `ip` field has no tolerance left: nothing is added to the register of tolerances
of the #2842 ADR, and its inventory row for `ip` says so (T2). This reverses one line of the
contract of #1987 ("Empty (`ip=`): Accept; treat as absent"); the archived spec of #1987 stays as
history.

### Confirmed against the released `v3.0.0`

The released `v3.0.0` reads no `ip` parameter (Risks), so its clients that send `ip` succeed
there and are refused after this issue. Asked whether that changes the decisions (open question 7),
the maintainer answered on 2026-12-03, outside GitHub, in the session that owns PR #3142
(recorded in [PR comment 7387631554](https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7387631554), items a and b): **both decisions stand**. An empty `ip=` is rejected, and a valid literal is rejected when
`use_ip_from_query_string` is off. The libtorrent evidence in Background is consistent with that:
it never sends an empty `ip=`, and outside its I2P branch it sends `ip=` only when its user sets
`announce_ip`, which its documentation reserves for a seed on the tracker's own host.

The change against `v3.0.0` is recorded only in step 10 of the migration guide (Scope, T4); no
separate release-notes entry is written (open question 8).

### In-place amendment or a new ADR

The argument against editing in place: two ADRs considered editing the original in place and
rejected it, because an ADR records a decision at a date; the original got a short pointer to the
new ADR instead (`20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`
and `20261124120307_let_programs_follow_the_protocol_of_the_host_that_calls_them.md`, section
Considered Alternatives). The precedents of in-place notes are weaker than they look: the errors
ADR got a dated note that points to a new ADR ("Amended on 2026-11-25 by" a link), and the secrecy
ADR's in-place amendment (2026-11-24, issue #2999) only added to its decision. Here the failure
mode of the decision changes, from ignoring a non-IP value to rejecting it.

The maintainer's choice (2026-12-03, for this issue; given outside GitHub in the session that owns
PR #3142, recorded in PR comment 7385042131, item 2): **patch the old ADR in place**. Why it fits
here: the core decision of the old ADR (accept only IP literals, never resolve DNS names) stands;
only the failure mode for a non-IP value changed, and the old ADR's closing paragraph already
anticipated that change ("A future issue may choose to return an explicit parse error"). Its
Alternatives and Evidence stay valid.

Dependency: the spec "Record how the repository maintains ADRs (amend in place or supersede)", in
[PR #3165](https://github.com/torrust/torrust-tracker/pull/3165) (open, not merged on 2026-12-03),
plans one root ADR that decides when an ADR is patched in place and when it is superseded. It will
require a patch log inside each patched ADR (what was patched, when, why).
PR #3165 merged on 2026-12-09, and the ADR it planned, `20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`, merged into `develop` with
[PR #3228](https://github.com/torrust/torrust-tracker/pull/3228) on 2026-12-11. This issue's amendment follows that ADR, so the amendment carries a
patch-log entry, in the form that ADR sets. This spec does not define the form; see T2.

## Decision History

The question "what does the tracker do with an `ip` value it cannot use?" has been answered
several times. This table is the record of each answer, why it was given, and why it changed, so
that the next person who asks finds the reasons and not only the last result. T2 copies it into
the amended ADR, where it stays after this spec is archived.

| When (UTC)  | Where                                              | Decision                                                                                             | Why                                                                                                                                             | Why it replaced the one before                                                                                         |
| ----------- | -------------------------------------------------- | ---------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| 2024-10-02  | Release `v3.0.0` (tag `v3.0.0`, "release: version v3.0.0") | No `ip` handling. The HTTP announce parser (`src/servers/http/v1/requests/announce.rs` at the tag) reads `info_hash`, `peer_id`, `port`, `downloaded`, `uploaded`, `left`, `event`, `compact` and `numwant`, and no `ip`: an `ip` value of any form, empty or not, is not read and does not fail the announce. | No reason is recorded. | The released behavior, and the one clients of `v3.0.0` see today. On `develop`, the parser first read a peer-address parameter, `peer_addr`, in commit `a3172b12f` (2026-07-14; its message says invalid values are ignored); #1985 renamed it `ip` in commit `3de7341d6` (2026-07-16). Until `3820989e6` (2026-08-19) the announce service built the peer from the resolved client address only. |
| 2026-07-16  | The `ip` ADR (#1985)                               | Accept only IP literals, never resolve DNS. A non-IP value is silently ignored; the connection IP is used. | No latency or DNS-based DoS; opentracker and chihaya do the same; "no known client sends a hostname". Ignoring was what the parser already did. | First decision. Its closing paragraph left open a later explicit error for non-IP values.                              |
| 2026-08-18  | Spec of #1987 (`use_ip_from_query_string`), commit `3820989e6` of 2026-08-19 | A DNS name or another non-empty invalid value is rejected. A valid literal is rejected when the option is off. An absent or empty `ip` is accepted and uses the normal address. | "A client must receive a protocol failure rather than a successful announce that silently registers a different peer address." The empty value was accepted to support "clients that automatically emit all known query parameter names"; no client was named. | The new option made the `ip` value matter, so ignoring it could register an address the client did not ask for. The ADR was not updated: this is the origin of the conflict. |
| 2026-11-14  | The #2842 ADR, merged into `develop` with PR #2851 (merge commit `2e64dff3a`) | General rule: reject a malformed inbound value unless recorded evidence shows real clients need the tolerance. Its inventory records the `ip` conflict as needing a follow-up and calls the field "Not a leniency on HTTP today". | UDP and HTTP disagreed by accident; a tolerance without evidence cannot be reviewed later.                                                      | It did not change the `ip` behavior. It gave the rule the later rows are judged by.                                    |
| 2026-12-03  | The maintainer, outside GitHub, in the agent session that owns PR #3142, during its review round 1; recorded by that session in PR comment 7385042131 (item 4), posted by the bot account and confirmed by the maintainer's `ACK` comment 7404365671 on head `7288cc260` of PR #3142, which cites it, and his merge of PR #3142 on 2026-12-04 | Amend the ADR to match the code (Option A). Keep rejecting a valid literal when the option is off. Keep accepting an empty `ip=`, with no register row. | The code already follows the #2842 rule and no client is known to need the old fallback. The literal: a deliberate decision of #1987, a valid literal is not malformed, and no evidence of affected clients. The empty value: seen as the same as an absent optional parameter, so not a tolerance. | It replaced nothing in the code: it chose which of the two records (ADR or code) is right.                             |
| 2026-12-03  | The maintainer, outside GitHub, in the agent session that owns PR #3142, after the `ACK` comments 7383261175 and 7383669330 on it; recorded by that session in PR comment 7385042131 (item 5), posted by the bot account and confirmed by the maintainer's `ACK` comment 7404365671 on head `7288cc260` of PR #3142, which cites it, and his merge of PR #3142 on 2026-12-04 | Reject an empty `ip=` too.                                                                           | Reading the parser showed that `ip` is the only optional parameter whose empty value is accepted, so "empty means absent" is not a rule of the tracker but an exception for one field. The reason given in #1987 names no client; read literally, it describes a client that sends every known parameter name with an empty value where it has none, and such a client sends `event=` on a regular announce, which is rejected, so it already fails on every regular announce. A client that sends an empty `ip=` and no empty `event=` is possible, and none is known. The #2842 rule asks for evidence, not for an impression of what clients do. | The round 1 answer rested on an assumption (empty is handled as absent everywhere) that the code does not support.     |
| 2026-12-03  | The maintainer, outside GitHub, in the agent session that owns PR #3142, answering open question 7; recorded by that session in PR comment 7387631554 (items a and b), posted by the bot account and confirmed by the maintainer's `ACK` comment 7404365671 on head `7288cc260` of PR #3142, which cites it, and his merge of PR #3142 on 2026-12-04 | Decisions confirmed against `v3.0.0`: an empty `ip=` is rejected, and a valid literal is rejected when `use_ip_from_query_string` is off, although `v3.0.0` reads no `ip`, so an announce carrying either succeeds there. | The libtorrent source (branch `RC_2_0`, the engine of qBittorrent) never sends an empty `ip=`, and outside its I2P branch sends `ip=` only when its user sets `announce_ip`, which its documentation reserves for a seed on the tracker's own host. One client family, read from source, not captured; others not checked. | It changed no behavior: it confirmed the two earlier rows against the released version. |

What would change the decision again, and where to record it:

- Evidence that a real client sends an empty `ip=` (a named client and version, a capture, or the
  rejection counter of the #2842 ADR): it triggers a decision under rule 3 of the #2842 ADR, which
  counts only open-source clients and weighs them by how widely they are used. Only if that
  decision restores the tolerance is it added as a row of the register of tolerances, with that
  evidence, and a new row is added to the history in the ADR.
- Evidence that real clients send a valid literal to a tracker with the option off: open
  question 5.
- Evidence from another client family (for example Transmission) that it sends an empty `ip=`:
  the first point applies.

## Scope

### In Scope

- Amend `20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md` in place: a dated
  amendment note (issue number of this issue), the Decision and Consequences text corrected to
  "rejected with a client-visible failure reason, an empty `ip=` included; an absent `ip` uses
  the resolved client address" (with its three cases), the interplay with
  `use_ip_from_query_string` stated, and a link to the #2842 ADR as the rule.
- Copy the Decision History table of this spec into the amended ADR (as, or next to, the patch
  log that the ADR on patching ADRs defines), so each change of the `ip` behavior keeps its
  date, its source, its reason and the reason it replaced the earlier one.
- Reject an empty `ip=` in the code (T6): `select_peer_ip_with_policy` in
  `packages/http-core/src/services/announce.rs`, its unit tests (the `empty` cases that today
  expect the fallback), the HTTP contract tests, and the doc-comments that describe `PeerIp::Empty`
  and `use_ip_from_query_string` ("a non-empty BEP 3 `ip` query parameter" in
  `packages/configuration/src/v3_0_0/http_tracker.rs`).
- Update step 10 of `packages/configuration/docs/migrate-v2-to-v3.md`, which says "absent or empty
  `ip` parameters use the normal address-resolution path" and "An absent or empty `ip` preserves
  steps 2–4", and whose precedence list puts `network.external_ip` for a loopback connection
  before the right-most `X-Forwarded-For` address, the reverse of the code (see the resolved client
  address in Background). Step 10 also states the change against the released `v3.0.0`, which
  reads no `ip` parameter (see Risks); it is the only place this issue records that change (no
  separate release-notes entry, open question 8).
- Fix `Context`, which says non-IP values are "silently dropped", by stating it in the past tense
  as the pre-amendment behavior.
- Row A of Considered Alternatives keeps its original text as the record of the 2026-07-16
  choice, and gets a short addition after "silently ignore non-IP values": "(amended: rejected
  since `3820989e6`; see the amendment note)". Superseded: the merged ADR on amending ADRs
  (`20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`) says the Alternatives
  Considered never change, so row A keeps its original text with no marker, and the Amendments
  entry records the change. The closing paragraph ("A future issue may choose
  to return an explicit parse error ...") is rewritten in the past tense: commit `3820989e6` made
  that choice and the amendment records it. Its last sentence ("Clients MUST NOT send hostnames
  in the `ip` field ...") stays.
- Fix the stale statements of the current behavior outside the ADR:
  - the crate docs of `packages/axum-http-server/src/lib.rs`, which say the `ip` parameter "is
    ignored by the tracker";
  - the row of the `ip` ADR in `docs/adrs/index.md`, which says "DNS names are silently
    ignored" (moved to T2: the row summarizes the ADR, so it changes in the amendment commit);
  - any other doc-comment or user-facing doc (configuration docs for `use_ip_from_query_string`,
    HTTP tracker docs) that a search for both `silently` and `ignored` finds about the `ip`
    parameter.
- The archived specs of #1985 and #1987 stay unchanged: they record the old behavior as history.
- Check that the tests pin every row of the agreed behavior, including an empty `ip=` rejected
  under both policies and a literal with the option off; add or change what is missing.
- Update the inventory row in the #2842 ADR that says the difference needs a follow-up, to point at
  this issue's outcome and to say that the `ip` field has no tolerance left, the empty value
  included (a one-row change, in the amendment commit).

### Out of Scope

- The sibling leniencies of the #2842 inventory: announce `port=0`, `num_want`, the scrape
  info-hash cap and the cross-cutting rejection counter (each has its own issue).
- Resolving DNS names (Option B of the old ADR) or any change to the peer list model.
- Changing the behavior of `use_ip_from_query_string` or the reverse-proxy handling
  (`X-Forwarded-For`); issue #163 reviews the proxy side.
- The empty values of the other optional parameters: they are already rejected.
- Whether `event=` with no value should be accepted. BEP 3 says an `event` may be `empty`, "which
  is the same as not being present"; the code accepts the word `empty` and rejects no value. It
  gets a separate issue, whose spec is drafted in [PR #3167](https://github.com/torrust/torrust-tracker/pull/3167) (open question 6).
- Ignoring instead of rejecting a valid literal with `use_ip_from_query_string` off. That would be
  a code change; open question 5 says when it is considered, in a separate issue.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md`
  (amended here); `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
  (the rule).
- ADRs to create: None. The old ADR is amended in place.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

There are two defects: a stale decision record, and one behavior of the tracker (an empty `ip=`
is tolerated without evidence, against the #2842 rule). Per the
[fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill: the hypothesis for the first (code
changed in `3820989e6`, ADR not) is confirmed above by reading the code and the tests; the second
is confirmed by the same run, which recorded the empty `ip=` as accepted under both policies.

Reproduction outcome: **Reproduced** (2026-12-03, before review). A tracker built from this
branch's base, with one HTTP tracker on the default policy and one with
`use_ip_from_query_string = true`, rejected `ip=localhost` with "DNS names are not supported for
the announce ip parameter" under both policies, and `ip=example.com`, sent only to the default
policy, with the same reason, where the ADR says a non-IP value is silently ignored. Every other row of the Background table was observed as well. Commands,
configuration and responses: `manual-verification-evidence.md`, V1.

The production fix is T6 (reject an empty `ip=`): first change the `empty` unit-test cases to
expect the rejection and see them fail (red), then change `select_peer_ip_with_policy` (green).
The rest of Option A needs no production fix. M1 is the final recheck after the change and the
amendment; V1 is its baseline, taken before the change.

## Regression Test Strategy

The causal seam is `AnnounceService::select_peer_ip_with_policy`. Its unit tests already reject
`DnsName` and `Invalid` under both policies, and two `rstest` groups have an `empty` case next to
the `absent` one that expects the fallback. T6 moves the `empty` cases to a test that expects
`PeerIpInvalid` under both policies (the red/green test of the fix); the `absent` cases stay. The
contract test `it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters` gets
an empty `ip=` row, so the wire is covered. The parser tests that expect `PeerIp::Empty` for `ip=`
stay: the classification does not change. T3 checks the remaining rows.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                              | Notes / Expected Output                                                                  |
| --- | ------ | ------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| T1  | DONE   | Maintainer confirms the behavior                  | Option A confirmed on 2026-12-03; the empty `ip=` first kept, then rejected the same day. Given by the maintainer outside GitHub, in the session that owns PR #3142, and recorded in PR comment 7385042131; see Decision and the progress log. |
| T6  | DONE   | Reject an empty `ip=` (do this first, before T2)  | Red: the `empty` unit-test cases expect `PeerIpInvalid` under both policies and fail. Green: `select_peer_ip_with_policy` rejects `PeerIp::Empty`. The contract test has an empty `ip=` row. Doc-comments of `PeerIp::Empty` and of `use_ip_from_query_string` say the new behavior. Done as: the doc-comments of `use_ip_from_query_string` and of `PeerIpSelectionPolicy` (the service) say it; the doc-comment of `PeerIp::Empty` stays neutral, because the protocol crate holds no policy (it only classifies the raw value) and the behavior is documented at the service, and the `Announce` doc of the protocol crate says that the service decides what each raw state means. The qBittorrent E2E jobs are checked on the implementation PR (AC6), not at the commit that marks this task done. Follows the test-development loop below. |
| T2  | DONE   | Amend the old ADR and the #2842 inventory row     | Amendment note with a patch-log entry and the Decision History table, corrected Decision/Context/Consequences; the `ip` row of `docs/adrs/index.md` changed in the same commit (moved here from T4); links resolve; `linter all` passes. Follows the ADR on patching ADRs, `20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`, planned by the spec of [PR #3165](https://github.com/torrust/torrust-tracker/pull/3165) and merged with [PR #3228](https://github.com/torrust/torrust-tracker/pull/3228) on 2026-12-11 (see "In-place amendment or a new ADR"). Done in [PR #3248](https://github.com/torrust/torrust-tracker/pull/3248), which closes #3175. Left after it: the task reviewer's acceptance review (the acceptance criteria and the checkpoint "Evidence-based implementation completion review recorded", whose review the implementer recorded in the progress log) and the separate close-up PR that moves this spec to `docs/issues/closed/`. |
| T3  | DONE   | Pin every row of the agreed behavior with tests   | After T6, a test exists for each row: absent, empty, literal with the override on and off, DNS name, invalid, bad percent encoding. Each added test follows the test-development loop below; stop for maintainer review after the last increment, before final verification and commit. If every test exists, record that and add none. |
| T4  | DONE   | Fix stale wording in docs and comments            | `packages/axum-http-server/src/lib.rs` crate docs, the `ip` row of `docs/adrs/index.md` and step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` fixed (its empty-value wording, its precedence list, which must give the order of the code, and the change against the released `v3.0.0`); `grep -rniE "silently\|ignored\|absent or empty"` over `docs/`, `packages/` and `src/` finds no stale statement of the current `ip` behavior. Done for the crate docs and step 10. The `ip` row of `docs/adrs/index.md` moved to T2 (review of PR #3232): it summarizes the ADR, so it changes together with the amendment; until T2 the search still finds that row and the two ADRs, which T2 owns. |
| T5  | DONE   | Manual verification                          | M1a and M1b below recorded in `manual-verification-evidence.md` (the reproduction V1 is already there). R1 (2026-12-11, before the amendment) is the recheck of the code change. M1a and M1b are repeated as R2 after T2 lands, in the PR of T2; T5 is done when R2 is recorded. |

## Commit Points

| Task | Coherent change set                                  | Commit policy                                        |
| ---- | ---------------------------------------------------- | ---------------------------------------------------- |
| T6   | The red/green tests and the rejection of an empty `ip=`, with its doc-comments | Commit after focused validation and required review. |
| T2   | The ADR amendment and the one-line inventory update  | Commit after `linter all`.                           |
| T3   | The added tests, if any                              | Commit after focused validation and required review. |
| T4   | Doc and comment wording fixes                        | Commit after `linter all`.                           |

Test-development loop for T6 and T3: use the `write-unit-test` skill and add one test at a time, the
smallest behavior-focused increment. After each test passes focused validation, do the prose-first
Arrange-Act-Assert design review before the next test: write temporary prose for each section,
refactor until the code expresses it, remove the redundant prose, and confirm that the test exposes
the one causal initial-state difference (the `ip` value or the policy), that its fixture owns only
incidental mechanics, and that the production Act and the independently specified expected result
stay visible. Judge helpers by meaningful named actions and abstraction level, not caller count.
Record each review in the evidence of its task. After the last increment, stop for maintainer review before
final verification and commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3175-align-ip-adr-with-rejecting-code/ISSUE.md` (drafted in `docs/issues/drafts/` and moved here)
- [x] Spec reviewed and approved by user/maintainer (PR #3142, ACKs of the maintainer and da2ce7 at its last head)
- [x] GitHub issue created and issue number added to this spec (#3175)
- [x] Spec-only PR merged into `develop` before implementation (PR #3142, merged 2026-12-04)
- [x] Implementation completed (PR #3232, merge commit `41edc6d49`, and PR #3248, merge commit `b42c68f80`)
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks): the pre-commit and pre-push gates on every commit and push, and every CI check passing on the merged heads of PR #3232 and PR #3248
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:48 UTC - Claude Code (Claude Sonnet 5.5) - Verified the finding against `torrust/develop` and drafted this spec - see Background.
- 2026-12-03 14:30 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3142 (da2ce7, review 6166103041) and the maintainer's decisions: Option A confirmed with the empty `ip=` fallback kept (T1 done, open questions 1 to 3 answered, open question 5 added); the resolved client address described; the argument against an in-place amendment recorded next to the maintainer's choice and the patch-log dependency; stale-wording scope and AC2 narrowed; the reproduction run (outcome Reproduced) recorded in `manual-verification-evidence.md`; M1 split by configuration; package name and branch placeholder fixed. This PR keeps its branch `ip-param-adr-spec`.
- 2026-12-03 14:48 UTC - Claude Code (Claude Opus 5.5) - Review round 2 of PR #3142 (CodeRabbit, review 6172063583): the M1 notes and the evidence file state that V1 did not send an absent `ip` or `ip=%ZZ` with the override on, so M1b has no V1 baseline for them.
- 2026-12-03 14:48 UTC - Claude Code (Claude Opus 5.5) - Review round 2 of PR #3142 (CodeRabbit, review 6172063583): T3 and the Commit Points section require the progressive test-development loop of `create-issue` (prose-first Arrange-Act-Assert review per test, maintainer review stop after the last increment).
- 2026-12-03 15:00 UTC - Claude Code (Claude Opus 5.5) - Review round 3 of PR #3142 (CodeRabbit, review 6172294333): the Bug-Fix Process section and the V1 coverage note say that V1 sent `ip=example.com` only to the default policy; `ip=localhost` is the DNS name it rejected under both.
- 2026-12-03 16:02 UTC - Claude Code (Claude Fable 5.2) - Maintainer decision after the `ACK` comments 7383261175 and 7383669330 of PR #3142: an empty `ip=` is rejected (it was kept in round 1), because `ip` is the only optional parameter whose empty value is accepted and no client evidence supports it. The issue now has one code change (T6, AC5, AC6); title, Goal, Background, Decision, Scope, Bug-Fix Process, Regression Test Strategy, plan, criteria, M1 expectations, risks and open questions 3 and 6 updated. The other parameters' behavior was read from the parser, not run.
- 2026-12-03 16:05 UTC - Claude Code (Claude Fable 5.2) - Maintainer request: added the Decision History section (every answer to the `ip` question since 2026-07-16, with its reason and the reason it changed) and required T2 to copy it into the amended ADR (AC7), so the record outlives this spec.
- 2026-12-03 16:36 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3142 (da2ce7, reviews 6172904604 and 6173912888): the Decision section, the Decision History row of review round 1, T1 and open questions 1 to 3 say that the maintainer gave his decisions outside GitHub, in the session that owns the PR, on 2026-12-03, and link PR comment 7385042131, which records them.
- 2026-12-03 16:38 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3142 (da2ce7, review 6172904604): the dependency of T2 and of "In-place amendment or a new ADR" links PR #3165, the open spec for the ADR on amending and superseding ADRs.
- 2026-12-03 16:40 UTC - Claude Code (Claude Opus 5.5) - Maintainer answers (PR comment 7385042131, items 7 and 8): open question 4, the issue is standalone; open question 6, `event=` with no value gets a separate issue, whose spec a separate session is drafting (no issue or pull request reference yet).
- 2026-12-03 16:41 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3142 (da2ce7, review 6172904604): read `resolve_remote_client_addr`, `external_ip_for_loopback_connection` and step 10 of the v2-to-v3 migration guide; the guide's precedence list puts `network.external_ip` before the right-most `X-Forwarded-For` address, the reverse of the code. Background no longer says the guide describes the same order, and the Scope and T4 add the precedence list as a further stale statement.
- 2026-12-03 16:42 UTC - Claude Code (Claude Opus 5.5) - Open question 6 and the Out of Scope bullet on `event=` link PR #3167, the open spec PR for that issue (no GitHub issue yet).
- 2026-12-03 16:44 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3142 (da2ce7, review 6173912888): the Decision History row of the reversal and the progress-log entry of 16:02 cite the `ACK` comments 7383261175 and 7383669330 instead of a PR-branch commit id, which a rebase would invalidate; that entry was edited in place for this reason only.
- 2026-12-03 16:46 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3142 (da2ce7, review 6173912888): checked `git tag -l 'v3*'` (tag `v3.0.0`, 2024-10-02) and `git show v3.0.0:src/servers/http/v1/requests/announce.rs` (no `ip` parameter); the risk "3.0.0 is not released" is replaced by a risk for clients of `v3.0.0` that send `ip`; the Decision History starts with the release (and the first `peer_addr` parser commit on `develop`); Scope and T4 require step 10 of the migration guide to state the change; open questions 7 (does it change the decisions) and 8 (release notes) added. The decisions are unchanged.
- 2026-12-03 16:47 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3142 (da2ce7, review 6173912888): the Decision History row of the #2842 ADR names one event, its merge into `develop` with PR #2851 on 2026-11-14 (merge commit `2e64dff3a`, an ancestor of `torrust/develop`), instead of the date of the merge and the id of the ADR commit.
- 2026-12-03 17:56 UTC - Claude Code (Claude Opus 5.5) - Review round 5 of PR #3142 (CodeRabbit, review 6174510541): Background, the Decision section and the Decision History row of the reversal no longer conclude that a client sending an empty `ip=` also sends `numwant=` and `event=`; they say that the #1987 reason, read literally, describes clients that send every known parameter name with an empty value, which already fail on `numwant=` or `event=`, and that a client sending only an empty `ip=` is possible and none is known.
- 2026-12-03 17:58 UTC - Claude Code (Claude Opus 5.5) - Review round 5 of PR #3142 (CodeRabbit, review 6174510541): M1a and M1b require a fresh announce identity (or a cleared store) for each case and read the peers of each case's torrent, so that "no peer stored" for a rejected case is checked against a torrent no earlier accepted case touched. The notes and the V1 coverage paragraph of `manual-verification-evidence.md` say that V1 used its own info hash per announce but did not read the stored peers of the rejected ones. No new run was made.
- 2026-12-03 18:00 UTC - Claude Code (Claude Opus 5.5) - Maintainer answers given on 2026-12-03 outside GitHub, in the session that owns PR #3142: open question 7, both decisions stand against the released `v3.0.0` (new Decision subsection and Decision History row, risks, AC7); open question 8, no separate release-notes entry, step 10 of the migration guide is the only record of the change (Scope). Background records the libtorrent source evidence (branch `RC_2_0`) that session gathered, with its limits.
- 2026-12-03 18:01 UTC - Claude Code (Claude Opus 5.5) - Re-read of the whole spec after review round 5: the first risk pointed at "the next risk" for the release and sent hostname evidence to open question 5, which covers only a literal with the option off; both pointers fixed. The libtorrent statements say that, outside its I2P branch, it sends `ip=` only when `announce_ip` is set (not "a literal only").
- 2026-12-03 18:07 UTC - Claude Code (Claude Opus 5.5) - The answers to open questions 7 and 8 and the libtorrent evidence were recorded in PR comment 7387631554 (posted by the bot at 2026-12-03 18:06 UTC, after the push of review round 5); the Decision subsection, the Decision History row and open questions 7 and 8 point at it.
- 2026-12-03 21:27 UTC - Claude Code (Claude Opus 5.5) - Review round 6 of PR #3142 (da2ce7, review 6174874899): Background, the Decision section and the Decision History row of the reversal narrow the #1987 conclusion to `event=`. Read literally, the reason describes a client that sends `event=` on a regular announce, which the parser rejects; the reading does not show that it sends `numwant=`, for which a client usually has a value. The entry of 17:56 UTC above states the round 5 wording that this replaces.
- 2026-12-03 21:29 UTC - Claude Code (Claude Opus 5.5) - Review round 6 of PR #3142 (CodeRabbit, reviews 6175709078 and 6175793931; da2ce7, reviews 6174874899 and 6176039561): M1a and M1b give each case its own `info_hash` (as V1 did), or clear the store before each case; the round 5 alternative of a distinct `peer_id` and port (entry of 17:58 UTC above) is dropped, because on a shared `info_hash` the peer of an earlier accepted case stays in the torrent and "its torrent holds no peer" would fail for a correct rejection. No new run was made.
- 2026-12-04 07:20 UTC - Claude Code (Claude Sonnet 5.5) - PR #3142 was merged by the maintainer on 2026-12-04 at 07:17 UTC. The GitHub issue was created as #3175 (the bot token cannot set the issue Type field, so it is unset, as for the sibling issues of the same inventory). The spec moved from `docs/issues/drafts/` to `docs/issues/open/`, its frontmatter (`status`, `github-issue`, `spec-path`, `branch`), its title and its checkpoints now carry the issue number, and the evidence file points at the new path. Nothing else in the spec changed.
- 2026-12-11 13:30 UTC - Claude Code (Claude Sonnet 5.5) - Implementation started after the maintainer's go-ahead. T6 done (commit `fix(http-core): reject an empty ip parameter in the HTTP announce`: red test first, then `select_peer_ip_with_policy`; contract row for `ip=` under the default policy). T4 done (crate docs, ADR index row, step 10 of the migration guide with the precedence list in the order of the code and the change against `v3.0.0`). T5 done: R1 in `manual-verification-evidence.md`, run before T2 (the amendment changes no code). T3: every row has a unit test at `select_peer_ip_with_policy`; the wire had no case with `use_ip_from_query_string = true`, so one contract test was added for an empty `ip=` under it; the wire acceptance of a literal with the option on stays covered by the unit test and by M1b. The added contract test was committed before the maintainer's review; the maintainer reviewed it afterwards and accepted it, as recorded in PR comment https://github.com/torrust/torrust-tracker/pull/3232#issuecomment-7630522732. T2 waits for the ADR on amending ADRs.
- 2026-12-11 18:26 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3232 (da2ce7, review 6303953217, F5): the `Announce` doc of `packages/http-protocol/src/v1/requests/announce.rs` no longer says "without silently ignoring non-empty values"; it says the `ip` field keeps its raw state (absent, empty, literal, DNS name or invalid) for the service to decide and that no value is ignored silently. The T6 note says why the doc-comment of `PeerIp::Empty` stays neutral.
- 2026-12-11 18:28 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3232 (da2ce7, review 6303953217, F6): the crate notice of `packages/axum-http-server/src/lib.rs` for an absent `ip` also says that a loopback client address is replaced by the listener's `network.external_ip` when it is set (`external_ip_for_loopback_connection`), as step 10 of the migration guide does.
- 2026-12-11 18:28 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3232 (da2ce7, review 6303953217, F2): the `ip` row of `docs/adrs/index.md` is back to its text at the merge base, because it summarized a decision that the linked ADR does not contain until T2. The row moves from T4 to T2 (Scope, T2, T4), which amends the ADR and the row together; until then the T4 search still finds the row, the `ip` ADR and the inventory row of the #2842 ADR.
- 2026-12-11 18:31 UTC - Claude Code (Claude Opus 5.5) - Correction, review round 1 of PR #3232 (da2ce7, review 6303953217, F3): the entry of 2026-12-11 13:30 UTC first said that T3 waited for the maintainer's review (commit `test(axum-http-server): reject an empty ip with the override enabled`), and the commit `docs(issues): [#3175] mark T3 done after the maintainer's review of the added test` rewrote it in place to say the review was given "(2026-12-11, in the session)". The order was: the contract test was committed and R1 ran, then the maintainer reviewed the test and accepted it. That entry now says so and cites PR comment https://github.com/torrust/torrust-tracker/pull/3232#issuecomment-7630522732, the record of the review; it was edited in place for this citation only.
- 2026-12-11 18:31 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3232 (da2ce7, review 6303953217, F4): frontmatter `status: in-progress`. T6 no longer states that the qBittorrent E2E jobs pass, which its commit cannot show; AC6, the Verification Plan and the Decision bullet name the `Test (Docker)` job of `.github/workflows/container.yaml`, where these runs happen for a pull request into `develop` (checked: `grep -n qbittorrent .github/workflows/container.yaml` lists the three steps in that job, and the `if:` of the `docker-e2e` job of `testing.yaml` skips it for pull requests into `develop` or `main`).
- 2026-12-11 18:32 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3232 (da2ce7, review 6303953217, F1): `manual-verification-evidence.md` gets the section RT1 with the red run (only the production change of `select_peer_ip_with_policy` reverted, then restored with `git diff` empty) and the green run of the unit test and the `peer_ip` contract tests, each with its printed output and the toolchain, and the prose-first Arrange-Act-Assert review of the two added tests (no change needed). R1 now holds the raw output of its run of 13:16:09 UTC and says that it did not record its toolchain.
- 2026-12-11 18:50 UTC - Claude Code (Claude Opus 5.5) - Review round 2 of PR #3232 (CodeRabbit, review 6304500048, F7): T5 is IN_PROGRESS, not DONE, because the spec makes the run after the amendment the final recheck. R1 (2026-12-11, before T2) is the recheck of the code change; M1a and M1b are repeated as R2 after T2 lands, in the PR of T2 (the M1a and M1b rows say "R1 done, R2 after T2", and the R1 limit in the evidence file says R2 follows T2). R2 was not run. In the same change, the present-tense statements that PR #3165 is open or that the ADR on patching ADRs is still to come now say that PR #3165 merged on 2026-12-09 and the ADR `20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md` merged with PR #3228 on 2026-12-11, so T2 is unblocked and ships in its own PR, which closes #3175; earlier log entries stay as written.
- 2026-12-11 20:48 UTC - Claude Code (Claude Sonnet 5.5) - T2 done in the second implementation PR, after PR 3232 (the empty-`ip=` rejection, T6, T3, T4, T5 up to R1) merged on 2026-12-11 and the ADR on amending ADRs merged with PR 3228: the `ip` ADR has the banner, the corrected Context, Decision, Considered Alternatives row A and Consequences, the Decision history table (copied from this spec) and an Amendments entry; the inventory row of the #2842 ADR (and an entry in its Amendments), and the `ip` row of `docs/adrs/index.md` say the field has no tolerance left. R2 (M1a and M1b after the amendment) ran against a tracker built from the branch and matched R1; T5 is done. Acceptance criteria are left for the task reviewer.
- 2026-12-11 21:01 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3248 (CodeRabbit, review 6306443860, F3): row A of the Considered Alternatives of the `ip` ADR is back to its original text, without the "(amended: rejected since `3820989e6`; see the amendment note)" marker that the Scope section asked for. That instruction is superseded by the merged ADR on amending ADRs, which says the Alternatives Considered never change; the Amendments entry records the change. The Scope bullet and AC2 say so; the past-tense rewrite of the closing paragraph stays.
- 2026-12-11 21:02 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3248 (CodeRabbit, review 6306443860, F4 and F5): the T2 row says T2 is done in PR #3248, which closes #3175, and that the task reviewer's acceptance review and the separate close-up PR are left. The entry of 2026-12-11 18:50 UTC, which the T2 commit had edited to say the M1 rows read "R1 and R2 done", is back to its wording at that time ("R1 done, R2 after T2"); the current status is in the scenario table and the entry of 20:48 UTC. The same round states in the `ip` ADR that only the first of repeated `ip` values is read (F1) and that `network.external_ip` replaces a loopback resolved client address, not a loopback connection (F2).
- 2026-12-11 21:15 UTC - Claude Code (Claude Opus 5.5) - Review round 2 of PR #3248 (CodeRabbit, review 6306685120, F6): the `ip` notice of the `axum-http-server` crate docs and the `use_ip_from_query_string` part of step 10 of the migration guide say that only the first value of a repeated `ip` is read and validated, as the amended ADR does (with the override on, `ip=192.0.2.1&ip=` is accepted), and no longer say that an empty `ip=` is "always" rejected. The index row and the inventory row of the #2842 ADR, which say which values are rejected and not "always", stay unchanged. The Evidence cell of the M1a and M1b rows names R1 and R2.
- 2026-12-11 21:52 UTC - Claude Code (Claude Opus 5.5) - Review round 3 of PR #3248 (da2ce7, review 6307144534, F7 and F8): the `ip` ADR (Decision and this change's Amendments entry), the crate notice of `axum-http-server` and step 10 of the migration guide state first-value reading of a repeated `ip` as today's behavior, not as a decision: later values are not read, but the query as a whole must still be well formed, and issue #3234 decided to reject a repeated scalar announce parameter, `ip` included. The #3234 spec is unchanged.
- 2026-12-11 21:53 UTC - Claude Code (Claude Opus 5.5) - Implementation completion review (step 6 of `implement-task`; review round 3 of PR #3248, da2ce7, review 6307144534, F9). Compared with the spec, the work did what it planned: the empty `ip=` is rejected (T6), every row is pinned by tests (T3), the stale wording is fixed (T4), the ADR is amended (T2) and M1a and M1b ran before (R1) and after (R2) the amendment (T5). The deviations were each recorded here when made: the `ip` row of the ADR index moved from T4 to T2, T5 was split into R1 and R2, the doc-comment of `PeerIp::Empty` stayed neutral, and the amendment marker on row A of the Considered Alternatives was dropped. No assumption of the design was invalidated and no material design change was needed, so no `implementation-retrospective.md` is written. The one reusable observation is that this spec told T2 to put an amendment marker on row A, which the ADR on amending ADRs, merged later, forbids (the Alternatives Considered never change); the rule won. The lesson beyond this issue, that an amendment never edits the Alternatives, is already in that rule, so nothing else is changed. Review findings about repeated `ip` values are owned by issue #3234. The checkpoint "Evidence-based implementation completion review recorded" is left unticked for the task reviewer, because the issue template does not say the implementer ticks it.
- 2026-12-11 21:54 UTC - Claude Code (Claude Opus 5.5) - Review round 3 of PR #3248 (da2ce7, review 6307144534, F11): R2 in `manual-verification-evidence.md` names its code under test, the merge of PR #3232 into `develop`, and says the binary was built before the amendment commit and the rebase; `git diff` from that merge to the rebased branch shows only doc comments, tests, UDP code and the removal of a function only UDP called on the HTTP announce path. R2's raw output is unchanged.
- 2026-12-11 21:55 UTC - Claude Code (Claude Opus 5.5) - Review round 3 of PR #3248 (da2ce7, review 6307144534, F12): the Where cells of the three 2026-12-03 rows of the Decision History, here and in the `ip` ADR, say that the maintainer gave the decision outside GitHub in the agent session that owns PR #3142, that PR comments 7385042131 and 7387631554 are that session's records posted by the bot account, and that the maintainer's `ACK` comment 7404365671 on head `7288cc260` (whose spec cites both) and his merge of PR #3142 on 2026-12-04 confirm them. The `ACK` comments 7383261175 and 7383669330 came before both records, so they are not cited as confirmation. The two tables stay equal.
- 2026-12-11 22:12 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3248 (CodeRabbit, review 6307402018, F13 and F16): the `ip` ADR, the crate notice of `axum-http-server` and step 10 of the migration guide no longer say that the query as a whole must be well formed for a repeated `ip`. The query parser only requires every parameter to be a name and a value separated by exactly one `=` and decodes no value, so `ip=192.0.2.1&ip=%ZZ` passes it; they now say that later values are not decoded or validated. The entry of 21:52 UTC above states the round 3 wording that this replaces.
- 2026-12-11 22:13 UTC - Claude Code (Claude Opus 5.5) - Review round 4 of PR #3248 (CodeRabbit, review 6307402018, F14): the first bullet of "What would change the decision again", in the Decision History here and in the `ip` ADR, no longer says that evidence of a client that sends an empty `ip=` restores the tolerance; it triggers a decision under rule 3 of the #2842 ADR (open-source clients only, weighed by use), and only a decision to restore it adds the register row and the history row. The third bullet points to the first and needs no change.
- 2026-12-11 22:14 UTC - Claude Code (Claude Opus 5.5) - Correction to the entry above (F14): its commit changed only the bullet of the `ip` ADR; the same change to the first bullet here followed in the next commit. The two lists are not copies of each other (here the second bullet points to open question 5 and the first ends with "the history in the ADR"), so only the first bullet is changed in each.
- 2026-12-11 23:07 UTC - Claude Code (Claude Opus 5.5) - Review round 5 of PR #3248 (da2ce7, review 6308037439, F17): R2's "Code under test" line names the base its `git diff` was read against, the branch rebased onto `develop` at the merge of #3223 (`d5d037a98`), and says that a later rebase onto `develop` at the merge of #3236 (`6d001485d`) brought the refusal of port 0 in `peer_from_request` (and, from #3226, a `map_or_default` rewrite in `routes.rs`). The port-0 refusal runs after the `ip` selection and every R2 announce sends `port=17000`, so R2's result stands. The entry of 21:54 UTC above states the round 3 wording that this extends. R2's raw output is unchanged.
- 2026-12-14 10:50 UTC - Claude Code (Claude Opus 5.5) - PR #3248 merged on 2026-12-14 at 10:49 UTC (merge commit `b42c68f80`), which closed issue #3175 as completed; archived this spec to `docs/issues/closed/` with `status: done` and `related-pr: 3248`, repointed the live reference in the #3163 spec, and ticked the checkpoints that the record supports (implementation, automatic verification, spec progress, issue closed and spec moved). No task review (`review-task`) ran on this work, so the acceptance criteria, the acceptance-review and reviewer checkpoints and the completion-review checkpoint stay unticked for the task reviewer; the maintainer's ACKs and da2ce7's approvals of PR #3232 and PR #3248 are pull-request reviews, not that task review.
- 2026-12-14 16:18 UTC - Claude Code (Claude Opus 5.5) - Post-merge acceptance review, asked for by the maintainer because the task review did not run before PRs #3232 and #3248 were opened (the guard against that gap was reported to the coordinator of EPIC #2003). The task reviewer (round 1, subject `pr3248`, run as a general-purpose Opus agent following `.claude/agents/task-reviewer.md`, because that agent is not registered in this session) returned `REVIEW_PASSED` and ticked AC1 to AC7, the general criteria and the three review checkpoints - `agent-replies/task-reviewer-pr3248-r1.json`. AC6 rests on the CI runs, checked on GitHub with the bot account: `Test (Docker) (release)` passed its three qBittorrent E2E steps on the PR #3232 head (https://github.com/torrust/torrust-tracker/actions/runs/48853063058/job/150224694962) and on the PR #3248 head (https://github.com/torrust/torrust-tracker/actions/runs/49257209648/job/151542739667). One minor finding is left as it is: the Decision of the `ip` ADR does not name malformed percent encoding on its own; "non-IP values are rejected" covers it.

## Acceptance Criteria

- [x] AC1: The `ip` ADR states the agreed behavior of the Decision section: an empty `ip=`, a DNS
  name, another value that is not an IP literal, and malformed percent encoding are rejected, each
  with a client-visible failure reason; an absent `ip` uses the resolved client address (the
  connection IP, the right-most `X-Forwarded-For` address behind a reverse proxy, or
  `network.external_ip` for a loopback address when it is set); a valid literal is used with
  `use_ip_from_query_string` on and rejected (`PeerIpOverrideDisabled`) with it off. The amendment
  is dated and names this issue.
- [x] AC2: No ADR, doc or code comment states, as the current behavior, that a non-IP `ip` value
  is ignored or that an empty `ip=` is accepted. Historical statements stay: row A of the old ADR's Considered Alternatives (unchanged,
  with no amendment marker; see the Scope section), its closing paragraph rewritten in the past tense, and
  the archived specs of #1985 and #1987.
- [x] AC3: Tests pin every row of the agreed behavior in Decision.
- [x] AC4: The inventory row in the #2842 ADR no longer says the difference is unresolved, and says
  that the `ip` field has no tolerance left, the empty value included (no register row).
- [x] AC7: The amended ADR holds the decision history of the `ip` behavior: one entry per change
  (the release `v3.0.0` of 2024-10-02, 2026-07-16, 2026-08-18, 2026-12-03 three times), each with where it was decided, why, and why it
  replaced the earlier one, and it says what evidence would change the decision again.
- [x] AC5: An announce with an empty `ip=` gets a failure response with "The announce ip parameter
  must be an IPv4 or IPv6 literal" under both values of `use_ip_from_query_string`, and stores no
  peer.
- [x] AC6: The qBittorrent E2E steps of the `Test (Docker)` job in `.github/workflows/container.yaml`
  pass on the implementation PR (the `docker-e2e` job of `.github/workflows/testing.yaml` runs the
  same steps but its `if:` skips it for pull requests into `develop`).
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-core -p torrust-tracker-http-protocol` and the
  `torrust-tracker-axum-http-server` contract tests for the announce `ip` cases (package names as
  in each package's `Cargo.toml`)
- The qBittorrent E2E steps in CI (`qbittorrent_e2e_runner`, three database drivers) of the
  `Test (Docker)` job in `.github/workflows/container.yaml`, which runs for a pull request into
  `develop`

### Manual Verification Scenarios

| ID  | Scenario                                   | Human-oriented command/steps                                                                                                         | Expected Result                                                                           | Status | Evidence                                     |
| --- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1a | Announce with each kind of `ip` value, default configuration (`use_ip_from_query_string = false`) | Run the tracker (`run-tracker-locally` skill) and `curl` an announce with `ip` absent, `ip=` empty, `ip=localhost`, `ip=999.999.999.999`, `ip=%ZZ`, `ip=192.0.2.1`. Give each case its own `info_hash` (as V1 did), or clear the store before each case, so that no case reads a torrent that an earlier accepted case stored a peer in. A distinct `peer_id` and port on a shared `info_hash` is not enough: the peer of an earlier accepted case stays in that torrent. After each case, read the peers of its torrent with the REST API | Absent: accepted, peer stored with the resolved client address. Empty: "The announce ip parameter must be an IPv4 or IPv6 literal". `localhost`: "DNS names are not supported for the announce ip parameter". `999.999.999.999`: "The announce ip parameter must be an IPv4 or IPv6 literal". `%ZZ`: the malformed percent-encoding failure. `192.0.2.1`: "Client-supplied peer IPs are disabled". Every rejected case: its torrent holds no peer. | R1 and R2 done | `manual-verification-evidence.md`, R1, R2 |
| M1b | The same announces with `use_ip_from_query_string = true` | As M1a (its own `info_hash` per case, none shared with M1a, or a cleared store, and the peers of each case's torrent read after it), against an HTTP tracker with the option on | Absent, empty, `localhost`, `999.999.999.999` and `%ZZ`: as M1a (empty is rejected here too). `192.0.2.1`: accepted, peer stored as `192.0.2.1`. Every rejected case: its torrent holds no peer. | R1 and R2 done | `manual-verification-evidence.md`, R1, R2 |

Notes: the evidence file already holds the pre-review reproduction (V1), run against the unchanged
code, where the empty `ip=` was still accepted under both policies; that is the baseline the
empty row of M1a and M1b must differ from. V1 sent every M1a announce to the default configuration, but only the empty `ip=`,
`ip=localhost`, `ip=999.999.999.999` and `ip=192.0.2.1` to the override-enabled one: an absent
`ip` and `ip=%ZZ` were not reproduced with `use_ip_from_query_string = true`, so M1b has no V1
baseline for those two cases. M1a and M1b are run after the code change as R1 and again after the amendment (T2) as
R2, the final recheck, each in a new section of the same file; R1 is the first run of those two M1b cases. V1 used its own
info hash for each announce, but read the stored peers only after the accepted ones: it does not
show that a rejected announce stored no peer, so that check of M1a and M1b has no V1 baseline.

### Acceptance Verification

| AC ID | Status | Evidence           |
| ----- | ------ | ------------------ |
| AC1   | PASS   | `ip` ADR, Decision and Amendments (2026-12-11, issue #3175), PR #3248 (merge `b42c68f80`) |
| AC2   | PASS   | `grep -rniE "silently\|ignored\|absent or empty"` over `docs/`, `packages/`, `src/` (archived specs and PR reviews left out) finds only the historical Context, row A, the Decision history and the Amendments entry of the `ip` ADR, the #2842 ADR's Amendments entry, and the UDP `ip` field |
| AC3   | PASS   | `http-core`: `it_should_select_the_connection_address_for_an_absent_peer_ip`, `..._external_ip_for_an_absent_peer_ip`, `it_should_select_a_literal_peer_ip_when_the_policy_allows_the_override`, `it_should_reject_a_literal_peer_ip_when_the_policy_disables_the_override`, `it_should_reject_{a_dns_name,an_empty,an_invalid}_peer_ip_under_any_override_policy`; `http-protocol`: `it_should_reject_malformed_encoding_or_invalid_utf8_in_the_peer_ip_parameter`; contract: `it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters`, `it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled` |
| AC4   | PASS   | Inventory row and Amendments entry of the #2842 ADR, PR #3248 |
| AC5   | PASS   | `it_should_reject_an_empty_peer_ip_under_any_override_policy`, the two contract tests above; R1 and R2 case 2 (M1a and M1b: failure reason, `torrent not known`) |
| AC6   | PASS   | Caller-supplied (GitHub, bot account): `Test (Docker) (release)` success with the three qBittorrent steps on PR #3232 head `194702abc` (run 48853063058) and PR #3248 head `3c6218c90` (run 49257209648) |
| AC7   | PASS   | "Decision history" section of the `ip` ADR: seven rows (2024-10-02, 2026-07-16, 2026-08-18, 2026-11-14, 2026-12-03 three times) and "What would change the decision again" |

## Risks and Trade-offs

- A client that sends a hostname or a garbage `ip` and worked when the value was ignored now gets
  a failure reply. This has been the behavior of `develop` since 2026-08-19 (not of a release; see
  the risk on `v3.0.0` below) and the old ADR's evidence says no
  known client does it; no change here makes it worse. The maintainer chose Option A; client
  evidence that appears later is the evidence Option B needs, and is recorded as a new row of the
  Decision History. (Open question 5 covers only a valid literal with the option off.)
- A client that sends an empty `ip=` and works today gets a failure reply after T6. No such client
  is known. The only evidence collected is libtorrent's source (Background), which never sends an
  empty `ip=`; other clients were not checked: this is the cost of following the rule instead of
  an impression. Mitigations: the qBittorrent E2E jobs fail if that client depends on
  it; the rejection counter of the #2842 ADR (rule 5, its own issue) shows how many requests are
  rejected for the `ip` field; with a named client or that metric the tolerance is restored as a
  registered row.
- Behavior change for clients of the released `v3.0.0` (tag of 2024-10-02) that send `ip`. In that
  release the HTTP announce parser reads no `ip` parameter: any `ip` value, empty or not, was not
  read and did not fail the announce. After `3820989e6` (on `develop`, not released) and this
  issue, an empty or non-literal value is refused, and a valid literal is refused with the default
  configuration (`use_ip_from_query_string = false`). The implementation states this change against
  `v3.0.0` in step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` (Scope, T4). The maintainer
  confirmed both decisions against `v3.0.0` (open question 7). Outside its I2P branch, a libtorrent
  client sends `ip=` only when its user sets `announce_ip` (Background); with a literal there and
  the default configuration it now gets `PeerIpOverrideDisabled` (open question 5).
- Amending in place rewrites the decision text of an accepted ADR, which two later ADRs rejected
  for their own amendments. Mitigation: the maintainer chose it for this issue knowing that; the
  amendment is dated, names this issue, carries a patch-log entry, and keeps the original
  Alternatives and Evidence.

## Open Questions for the Maintainer

Questions 1 to 3 were answered by the maintainer, `josecelano`, outside GitHub, in the agent
session that owns PR #3142, on 2026-12-03; the answers are recorded in
[PR comment 7385042131](https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7385042131).
Questions 7 and 8 were answered the same way and day; the answers are recorded in
[PR comment 7387631554](https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7387631554).

1. Answered on 2026-12-03: Option A (amend the ADR to match the code); see Decision.
2. Answered on 2026-12-03: patch the old ADR in place, with the argument against it recorded in
   "In-place amendment or a new ADR".
3. Answered on 2026-12-03, in two steps: first "keep the empty `ip=` fallback"; then, after the
   comparison with the other optional parameters, **reject it** (the answer that stands); see
   Decision.
4. Answered on 2026-12-03 (PR comment 7385042131, item 7): the issue is standalone, not a
   sub-issue of an EPIC.
5. If real clients are shown to send a valid `ip` literal to a tracker with the default
   configuration (`use_ip_from_query_string = false`), they get `PeerIpOverrideDisabled` today.
   With that evidence, the maintainer decides in a separate issue whether to ignore the literal
   (fall back to the resolved client address) instead of rejecting it. Not part of this issue.
6. `event=` with no value is rejected, while BEP 3 says an `event` may be `empty`, "which is the
   same as not being present". Is the BEP's `empty` the word or the empty string, and do real
   clients send `event=`? Answered on 2026-12-03 (PR comment 7385042131, item 8): the maintainer
   wants a separate issue for it. Its spec is drafted in [PR #3167](https://github.com/torrust/torrust-tracker/pull/3167) (open, not merged on
   2026-12-03; no GitHub issue yet).
7. The released `v3.0.0` reads no `ip` parameter, so its clients that send `ip` succeed there
   and are refused after this issue (see Risks). Does that change the decisions to reject an empty
   `ip=` and to reject a valid literal with `use_ip_from_query_string` off? Answered on 2026-12-03,
   outside GitHub, in the session that owns PR #3142 (PR comment 7387631554, item a): no, both decisions stand; see "Confirmed
   against the released `v3.0.0`" and the Decision History.
8. The repository keeps no tracked release notes; a release is created on GitHub from its tag
   (`docs/release-process/tracker.md`, step 7). Should the release notes of the next release also
   state the change against `v3.0.0`, besides step 10 of the migration guide? Answered on
   2026-12-03, outside GitHub, in the session that owns PR #3142 (PR comment 7387631554, item c): no
   separate release-notes entry.
   The project does not record behavior changes between versions so far, and recording only this
   one makes no sense; after tracker version 4.0.0 is released, the project will start a
   `CHANGELOG.md` for each released artifact. Step 10 of the migration guide is the only place
   this issue records the change.

## Implementation Completion Review

- Retrospective: `Not needed` (see the progress-log entry of 2026-12-11 21:53 UTC)
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no
  material discovery.

## References

- Related issues: #1985 (the old ADR), #1987 (`use_ip_from_query_string`), #2842 (the rule), #163
  (peer IP behind a proxy)
- Related commit: `3820989e6`
- Related ADRs: `docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md`,
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`
- [BEP 3](https://www.bittorrent.org/beps/bep_0003.html)
