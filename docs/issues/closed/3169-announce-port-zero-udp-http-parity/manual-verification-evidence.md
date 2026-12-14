---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3169-announce-port-zero-udp-http-parity/ISSUE.md
last-updated-utc: "2026-12-11 22:22"
---

<!-- cspell:ignore peerslee sqqqi fromhex -->

# Manual Verification Evidence

## Purpose

Record the real-artifact reproduction made while drafting the specification, as the `fix-bug`
skill asks, and the recheck after the fix ([Recheck After the Fix](#recheck-after-the-fix-t5)).

**Outcome: Reproduced.** The wrong outcome itself was observed: an HTTP announce with `port=0` is
accepted and the peer is handed to another peer as `127.0.0.1` port `0`, while a UDP announce with
`port = 0` is refused.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-03, 13:31
- Artifact under test: `torrust-tracker` built from `develop` at `939c3dd79` (the spec branch adds
  only documentation), `cargo build --bin torrust-tracker`, stable Rust toolchain `rustc 1.100.0`,
  `dev` profile.
- Operating system / environment: Linux 7.0.0-44-generic, local machine.
- Prerequisites and setup performed: the tracker started with the configuration below, passed in
  the `TORRUST_TRACKER_CONFIG_TOML` environment variable. Non-default ports avoid other trackers on
  the machine. The UDP packet is built with Python's standard library (`struct`, `socket`) because
  `torrust-tracker-client` refuses `--port 0` itself (`parse_non_zero_port` in
  `console/tracker-client/src/console/clients/unified/udp.rs`).

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"

[core]
listed = false
private = false

[core.database]
driver = "sqlite3"
path = "./.tmp/port-zero-repro/sqlite3.db"

[[udp_trackers]]
bind_address = "127.0.0.1:26969"

[[http_trackers]]
bind_address = "127.0.0.1:27070"

[health_check_api]
bind_address = "127.0.0.1:21313"
```

```bash
mkdir -p .tmp/port-zero-repro
TORRUST_TRACKER_CONFIG_TOML="$(cat tracker.toml)" ./target/debug/torrust-tracker > .tmp/port-zero-repro/tracker.log 2>&1 &
```

The steps below ran one at a time, each after the previous one returned.

## Verification Processes

### V1 - HTTP accepts `port=0` and hands the peer out as `ip:0` (scenario M1)

- Goal: show that the HTTP tracker stores a peer announced with `port=0` and returns it to other
  peers.
- Initial state: tracker just started, no torrents.
- Status: `DONE`

#### Steps Performed

1. Started 13:31:31.789, ended 13:31:31.800. First peer announces with `port=0`:

   ```bash
   curl -s -i "http://127.0.0.1:27070/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB00000000000000001&port=0&uploaded=0&downloaded=0&left=0&event=started&compact=0"
   ```

2. Started 13:31:35.429, ended 13:31:35.436. Second peer, another peer id, announces with
   `port=6881` and `compact=0` so the peer list is a readable dictionary list:

   ```bash
   curl -s "http://127.0.0.1:27070/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB00000000000000002&port=6881&uploaded=0&downloaded=0&left=100&event=started&compact=0"
   ```

#### Observed Result

Step 1, accepted (`200 OK`, one seeder, no failure reason):

```text
HTTP/1.1 200 OK
content-type: application/octet-stream
content-length: 75

d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 2, the first peer is returned with port `0`:

```text
d8:completei1e10:incompletei1e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB000000000000000014:porti0eeee
```

#### Conclusion

Reproduced. The HTTP tracker accepts `port=0` and gives other peers the address `127.0.0.1:0`,
which no one can connect to.

### V2 - UDP refuses `port = 0` (scenario M2)

- Goal: show the UDP verdict for the same value, and where it is refused.
- Initial state: same tracker process, after V1.
- Status: `DONE`

#### Steps Performed

1. Started 13:31:41.825, ended 13:31:41.839. One raw 98-byte BEP 15 announce with `port = 0`, a
   made-up connection id and no connect request first:

   ```bash
   python3 -I -c '
   import socket,struct
   pkt=struct.pack(">qii20s20sqqqiIIiH",0x0102030405060708,1,0x1234,bytes.fromhex("3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0"),b"-qB00000000000000003",0,0,0,2,0,0,-1,0)
   s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM);s.settimeout(3)
   s.sendto(pkt,("127.0.0.1",26969));d,_=s.recvfrom(2048)
   a,t=struct.unpack(">ii",d[:8]);print("len",len(pkt),"action",a,"transaction_id",hex(t),"message",d[8:].decode())'
   ```

#### Observed Result

```text
len 98 action 3 transaction_id 0x1234 message Invalid request: Port can't be 0
```

Tracker log line (shortened):

```text
{"level":"ERROR","target":"UDP TRACKER","message":"response error","error":"error parsing request: SendableRequestParseError { message: \"Port can't be 0\", reply_message: \"Port can't be 0\", opt_connection_id: Some(ConnectionId(I64(72623859790382856))), opt_transaction_id: Some(TransactionId(I32(4660))) }", ...}
```

#### Conclusion

The UDP tracker refuses `port = 0` with an error packet (action `3`) whose text is
`Invalid request: Port can't be 0`. The connection id was never issued by the tracker, so the
refusal happens in the wire parser, before the connection id is checked.

## Regression Tests

The `fix-bug` skill asks for the red output of every maintained regression test before the fix
and its green output after it. Code states on the implementation branch are named by commit
subject, because a rebase rewrites the ids.

### T1 - Parity test, red on `develop`

- Date and time (UTC): 2026-12-11 13:01.
- Test: `tests/protocol/announce_port_parity.rs`, Cargo target `protocol-announce-port-parity`.
  It starts one HTTP and one UDP tracker on OS-assigned ports and sends an announce with port `0`,
  `1` and `65535` over each protocol. It expects port `0` refused and the other two accepted on
  both protocols.
- Code under test: `develop` at `f7a20180c` plus the test only (no production change).
- Toolchain: `rustc 1.100.1`, `test` profile.
- Boundary: a running tracker is the smallest boundary that covers both the wire parser and the
  conversion into the domain peer on both protocols, which ADR rule 7 asks for. `deny.toml` lets
  only the root crate and the client library depend on both protocol crates, so the test is a
  root integration test. The unit tests at each conversion follow in T2 and T3.

Command and output (shortened to the failure):

```text
$ cargo test --test protocol-announce-port-parity
running 1 test
test it_should_give_the_same_announce_port_verdict_on_both_protocols ... FAILED

thread 'it_should_give_the_same_announce_port_verdict_on_both_protocols' panicked at tests/protocol/announce_port_parity.rs:137:5:
HTTP announce with port 0: expected Refused, got accepted

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

The HTTP tracker accepts port `0`, as V1 showed by hand. The first failing assertion stops the
scenario, so the run does not show the UDP verdict for port `0`; V2 shows that UDP refuses it.

#### Design review

Prose-first Arrange-Act-Assert comparison, written as temporary prose and then removed once the
code said the same:

- Arrange: start a tracker with one HTTP and one UDP listener and find their addresses. The code
  does this in the runner and groups the two addresses in `Trackers`.
- Act: send the same announce, differing only in the port, to each tracker. The scenario does it in
  two calls, `http_announce_verdict` and `udp_announce_verdict`, whose names are the two actions.
- Assert: each verdict is the one the ADR asks for. The first draft passed the expectation as a
  bare `true` or `false`, which said nothing at the call site; it is now `ExpectedVerdict::Refused`
  or `ExpectedVerdict::Accepted`, specified apart from the tracker's answer.

The one causal difference is the port: the info-hash, the peer id and the other announce fields
are constants or fixed values inside the two helpers, which own only the protocol mechanics
(connect handshake, bencode parsing). The helpers are named by the action they perform, at the
same level as the scenario, and have one consumer, so they live in the test binary (rule B of the
test support ADR). No pattern of `docs/testing/refactoring-patterns/` applied beyond this.

### T2 - UDP refuses port 0 at the conversion, not in the parser

- Tests:
  - `udp-core`, `peer_builder::tests::it_should_reject_port_zero`: `from_request` with port `0`
    returns `FromRequestError::ZeroPort`.
  - `udp-core`, `peer_builder::tests::it_should_keep_a_non_zero_port` (ports `1` and `65535`):
    the peer keeps the announced port.
  - `udp-protocol`, `request::tests::it_should_accept_an_announce_request_with_port_zero`:
    `Request::parse_bytes` keeps an announce with port `0`.
  - The round-trip property `it_should_preserve_announce_request_when_encoded_and_parsed` now
    generates any 16-bit port, `0` included, instead of only non-zero ports.
- Code under test for the red runs: the branch after the T1 commit, with the new
  `FromRequestError::ZeroPort` variant added but not yet returned, and the parser check still in
  place.

Red runs before the fix (shortened):

```text
$ cargo test -p torrust-tracker-udp-protocol --lib it_should_accept_an_announce_request_with_port_zero
thread 'request::tests::it_should_accept_an_announce_request_with_port_zero' panicked at packages/udp-protocol/src/request.rs:362:56:
called `Result::unwrap()` on an `Err` value: Sendable { connection_id: ConnectionId(I64(1)), transaction_id: TransactionId(I32(2)), err: "Port can't be 0" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12 filtered out

$ cargo test -p torrust-tracker-udp-core --lib peer_builder
thread 'peer_builder::tests::it_should_reject_port_zero' panicked at packages/udp-core/src/peer_builder.rs:243:9:
  left: Ok(Peer { ..., peer_addr: 203.0.113.10:0, ... })
 right: Err(ZeroPort)
test result: FAILED. 17 passed; 1 failed; 0 ignored; 0 measured; 99 filtered out
```

Fix: `from_request` returns `FromRequestError::ZeroPort` when the port is `0`, and the `port == 0`
branch is removed from `Request::parse_bytes`. The error reaches the client through the existing
`UdpAnnounceError::InvalidAnnounceRequest` mapping, so its text is
``Invalid announce request: `port` must not be 0``.

Green run after the fix:

```text
$ cargo test -p torrust-tracker-udp-protocol -p torrust-tracker-udp-core
test result: ok. 117 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 3 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

`cargo test -p torrust-tracker-udp-server` also passes. No other code or document quotes the old
`Port can't be 0` text outside the issue records. The parity test still fails, now only for HTTP
port `0`, which T3 fixes.

#### Design review

- `it_should_reject_port_zero`: Arrange takes the shared valid `announce_request()` and changes only
  the port to `0`; Act is the production `from_request`; Assert compares with the literal
  `Err(FromRequestError::ZeroPort)`. The port is the one causal difference.
- `it_should_keep_a_non_zero_port`: the same shape for the two edge values, asserting the port of
  the built peer against the case value.
- `it_should_accept_an_announce_request_with_port_zero`: the request is written out field by field
  so the port `0` is visible next to the other values, encoded with the production `write_bytes`,
  and parsed with the production `parse_bytes`; the expected value is the request itself. The
  module's quickcheck generator is not reused because it draws random values, and the test needs one
  fixed request.
- No helper was added; the existing `announce_request()` fixture already owns only incidental
  mechanics.

### T3 - HTTP refuses port 0 at the conversion

- Tests in `http-core`, `services::announce::tests`:
  - `it_should_reject_port_zero`: `peer_from_request` with port `0` returns
    `HttpAnnounceError::PortZero`.
  - `it_should_keep_a_non_zero_port_in_the_announcement` (ports `1` and `65535`): the announcement
    keeps the announced port.
  - `it_should_report_port_zero_with_a_failure_reason_that_names_the_port`: the error becomes the
    `failure reason` `The announce port must not be 0`.
- Code under test for the red run: the branch after the T2 commit, with `peer_from_request` made
  fallible and the new `HttpAnnounceError::PortZero` variant added, but no check yet.

Red run before the fix (shortened):

```text
$ cargo test -p torrust-tracker-http-core --lib services::announce
thread 'services::announce::tests::it_should_reject_port_zero' panicked at packages/http-core/src/services/announce.rs:1387:9:
expected the port-zero error, got: Ok(Peer { ..., peer_addr: 127.0.0.1:0, ... })
test result: FAILED. 53 passed; 1 failed; 0 ignored; 0 measured; 150 filtered out
```

Fix: `peer_from_request` returns `HttpAnnounceError::PortZero` when the port is `0`, and
`handle_announce` propagates it with `?`. The error maps to a bencoded `failure reason` through the
existing `From<HttpAnnounceError> for HttpProtocolErrorResponse`, next to the client-facing `ip`
errors. The check runs after authentication, authorization and peer IP selection, as the UDP check
runs after authentication.

Green runs after the fix (2026-12-11 13:13 UTC):

```text
$ cargo test -p torrust-tracker-http-core
test result: ok. 204 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ cargo test -p torrust-tracker-axum-http-server
(no failing test)

$ cargo test --test protocol-announce-port-parity
test it_should_give_the_same_announce_port_verdict_on_both_protocols ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The parity test from T1 now passes: port `0` is refused and ports `1` and `65535` are accepted on
both protocols.

#### Design review

- `it_should_reject_port_zero` and `it_should_keep_a_non_zero_port_in_the_announcement` take the
  module's `sample_announce_request()` and change only `port`, so the port is the one causal
  difference; Act is the production `peer_from_request`. `HttpAnnounceError` has no `PartialEq`
  (it holds source errors), so the rejection test asserts with `matches!` and prints the result on
  failure.
- `it_should_report_port_zero_with_a_failure_reason_that_names_the_port` follows the existing
  `it_should_report_a_rejected_peer_ip_with_its_failure_reason`, with the expected text as a
  literal. It is a separate test because that one is about the `ip` parameter.
- The existing conversion tests now call `.unwrap()` on the result; their contracts did not change.

## Recheck After the Fix (T5)

**Outcome: Fixed.** The same requests as V1 and V2, sent to a tracker built with the fix, are
refused on both protocols, and the port-0 peer is no longer handed out.

- Date and time (UTC): 2026-12-11, 17:25
- Artifact under test: `torrust-tracker` built from the branch
  `3169-announce-port-zero-udp-http-parity` after the commit "docs(adrs): record that both
  protocols refuse announce port 0", `cargo build --bin torrust-tracker`, stable Rust toolchain
  `rustc 1.100.1`, `dev` profile.
- Operating system / environment: Linux 7.0.0-44-generic, local machine.
- Setup: the same configuration and start command as in
  [Environment and Prerequisites](#environment-and-prerequisites), with a new empty database. The
  steps ran one at a time, each after the previous one returned.

### V1 recheck - HTTP refuses `port=0` (scenario M1)

1. Started 17:25:38.619, ended 17:25:38.626. The V1 step 1 request (`port=0`). Refused with a
   failure reason that names the port:

   ```text
   HTTP/1.1 200 OK
   content-type: text/plain; charset=utf-8
   content-length: 53

   d14:failure reason31:The announce port must not be 0e
   ```

2. Started 17:25:38.628, ended 17:25:38.634. The V1 step 2 request (second peer, `port=6881`). The
   peer list is empty: the first peer was not stored.

   ```text
   d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
   ```

### V2 recheck - UDP refuses `port = 0` at the conversion (scenario M2)

1. Started 17:25:38.636, ended 17:25:38.658. The V2 packet unchanged (made-up connection id, no
   connect request). It is now refused for the connection id, because the port check moved after
   authentication, as the specification accepts:

   ```text
   len 98 action 3 transaction_id 0x1234 message Invalid or expired connection id: send a new connect request
   ```

2. Started 17:25:38.660, ended 17:25:38.674. A connect request first, then the same announce with
   the returned connection id, once with `port = 0` and once with `port = 6881` as a control:

   ```bash
   python3 -I -c '
   import socket,struct
   s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM);s.settimeout(3)
   s.sendto(struct.pack(">qii",0x41727101980,0,0x1111),("127.0.0.1",26969));d,_=s.recvfrom(2048)
   a,t,cid=struct.unpack(">iiq",d[:16]);print("connect action",a,"transaction_id",hex(t))
   for port in (0,6881):
       pkt=struct.pack(">qii20s20sqqqiIIiH",cid,1,0x1234,bytes.fromhex("3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0"),b"-qB00000000000000003",0,0,0,2,0,0,-1,port)
       s.sendto(pkt,("127.0.0.1",26969));d,_=s.recvfrom(2048)
       a,t=struct.unpack(">ii",d[:8])
       print("port",port,"len",len(pkt),"action",a,"transaction_id",hex(t),("message "+d[8:].decode()) if a==3 else "announce response, %d bytes"%len(d))'
   ```

   ```text
   connect action 0 transaction_id 0x1111
   port 0 len 98 action 3 transaction_id 0x1234 message Invalid announce request: `port` must not be 0
   port 6881 len 98 action 1 transaction_id 0x1234 announce response, 20 bytes
   ```

   Tracker log line (shortened):

   ```text
   {"level":"ERROR","target":"UDP TRACKER","message":"response error","error":"tracker announce error: Invalid announce request: `port` must not be 0", ...}
   ```

### Conclusion

Both protocols refuse an announce with port `0` and name the port in the error. On UDP the refusal
now comes from the conversion into a peer (`tracker announce error`), not from the wire parser
(`error parsing request` in V2). A non-zero port is still accepted.
