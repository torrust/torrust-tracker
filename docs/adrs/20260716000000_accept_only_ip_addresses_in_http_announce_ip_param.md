---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/axum-http-server/src/lib.rs
    - docs/issues/open/1985-rename-peer-addr-to-ip-in-http-announce-request/ISSUE.md
---

# Accept only IP addresses (not DNS names) in the HTTP announce `ip` GET parameter

> Amended: see [Amendments](#amendments).

- **Date**: 2026-07-16
- **Issue**: [#1985](https://github.com/torrust/torrust-tracker/issues/1985)
- **Spec**: `docs/issues/open/1985-rename-peer-addr-to-ip-in-http-announce-request/ISSUE.md`

## Context

[BEP 3](https://www.bittorrent.org/beps/bep_0003.html) defines the `ip` announce parameter as:

> An optional parameter giving the IP (or dns name) which this peer is at. Generally used
> for the origin if it's on the same machine as the tracker.

When this ADR was written, the implementation parsed the `ip` GET parameter by calling
`IpAddr::from_str`. Any value that was not a valid IP address (including DNS names) was silently
dropped: the field was set to `None` and the tracker fell back to using the connection IP. The
tracker rejects such values today; see [Amendments](#amendments).

A policy decision is needed: should the tracker support DNS names, resolve them, or explicitly
restrict the parameter to IP addresses only?

## Decision

**Accept only IP addresses in the HTTP announce `ip` GET parameter.**

Non-IP values (including DNS names) are rejected with a client-visible failure reason, and an empty
`ip=` is rejected too. When the `ip` parameter is absent, the tracker uses the resolved client
address: the connection IP, or the right-most `X-Forwarded-For` address behind a reverse proxy;
when that resolved address is a loopback address and the listener sets `network.external_ip`,
`network.external_ip` replaces it. A valid IPv4 or IPv6
literal is used only when the HTTP tracker sets `use_ip_from_query_string = true`, and is rejected
(`PeerIpOverrideDisabled`) when it is off. Today, when a request repeats the `ip` parameter, only its
first value is read and validated as above; later values are not decoded or validated, and the query
parser only requires every parameter to be a name and a value separated by exactly one `=`. Issue [#3234](https://github.com/torrust/torrust-tracker/issues/3234) decided to reject a repeated scalar announce parameter, `ip`
included. The restriction is documented in the module doc-comments.

The rule that a malformed value is rejected unless recorded evidence shows that real clients need a
tolerance is the
[ADR on rejecting malformed inbound protocol values](20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md).
The `ip` field has no tolerance left, the empty value included.

## Considered Alternatives

| Approach                           | What                                                                                       | Pros                                                                             | Cons                                                                                                                                               |
| ---------------------------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| **A — IP only (this decision)**    | Accept only valid `IpAddr` values; silently ignore non-IP values; document the restriction | Simple, predictable, no latency, no DoS risk, consistent with all major trackers | Deviates from the literal BEP 3 spec text                                                                                                          |
| **B — Resolve DNS names**          | Accept DNS names and resolve them to IPs at announce time                                  | Closer to BEP 3 literal wording                                                  | Latency per announce, DoS amplification risk (attacker-controlled DNS lookups), complexity, no known client sends hostnames                        |
| **C — Accept and store hostnames** | Parse and store hostnames as strings alongside IPs                                         | Closest to BEP 3 literal wording                                                 | Incompatible with the `IpAddr`-based peer list model; no client or tracker implements this; no BEP defines how hostnames are returned in responses |

## Evidence from major trackers

- **opentracker**: accepts only IP addresses in `ip`. Has a separate compile-time feature flag
  (`WANT_IP_FROM_QUERY_STRING`) to optionally use the `ip` value for the peer's address; the type
  accepted is always an IP address.
- **chihaya**: accepts only IP addresses in `ip`.
- **No known tracker** supports DNS name resolution in the announce `ip` parameter.

## Consequences

- **Positive**: No latency impact on announce handling.
- **Positive**: No DNS-based DoS attack surface.
- **Positive**: Consistent with opentracker, chihaya, and all other known tracker implementations.
- **Positive**: The `IpAddr`-based peer list model is preserved without changes.
- **Negative**: Deviates from the literal BEP 3 spec text ("or dns name"). Mitigated by clear
  documentation and the fact that no known client sends a hostname in this field.

Commit `3820989e6` (2026-08-19) returned an explicit failure for non-IP values (for example DNS
names) instead of silently ignoring them, and the amendment of #3175 records it here. Clients MUST NOT
send hostnames in the `ip` field when communicating with Torrust Tracker.

## Decision history

The question "what does the tracker do with an `ip` value it cannot use?" has been answered several
times. Each row is one answer, why it was given and why it replaced the one before. The table is
append-only.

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
  evidence, and a new row is added to this history.
- Evidence that real clients send a valid literal to a tracker with the option off: a separate
  issue decides whether to ignore it instead of rejecting it.
- Evidence from another client family (for example Transmission) that it sends an empty `ip=`:
  the first point applies.

## Amendments

- 2026-12-11, [issue #3175](https://github.com/torrust/torrust-tracker/issues/3175): the Context, the
  Decision and the Consequences no longer say that a non-IP `ip` value is silently ignored; they say it
  is rejected with a client-visible failure reason, an empty `ip=` included, and they state what an
  absent `ip` uses, when a valid literal is accepted and that today only the first of repeated `ip` values
  is read (issue [#3234](https://github.com/torrust/torrust-tracker/issues/3234) decided to reject a repeated scalar parameter, `ip` included). The failure mode of a non-IP value changed
  (commit `3820989e6` of 2026-08-19 made the code reject, the empty value followed in #3175); the
  decision to accept only IP addresses and never resolve DNS names is unchanged. See the
  [decision history](#decision-history).
