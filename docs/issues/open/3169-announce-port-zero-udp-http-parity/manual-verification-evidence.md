---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3169-announce-port-zero-udp-http-parity/ISSUE.md
last-updated-utc: "2026-12-11 13:01"
---

<!-- cspell:ignore peerslee sqqqi fromhex -->

# Manual Verification Evidence

## Purpose

Record the real-artifact reproduction made while drafting the specification, as the `fix-bug`
skill asks. The post-fix recheck is added to this file during implementation.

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
