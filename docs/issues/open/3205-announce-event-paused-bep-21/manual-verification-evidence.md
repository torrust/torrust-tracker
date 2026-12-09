---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md
last-updated-utc: "2026-12-09 19:13"
---

<!-- cspell:ignore peerslee sqqqi fromhex recvfrom sendto settimeout -->

# Manual Verification Evidence

## Purpose

Record the real-artifact reproduction made while drafting the specification, as the `fix-bug`
skill asks. The recheck on the final build is added to this file during implementation.

**Outcome: Reproduced.** The refusals themselves were observed on a locally run tracker: an HTTP
announce with `event=paused` gets a `failure reason`, and a UDP announce with event `4` gets an
error packet. A UDP announce with event `5`, a value no document defines, gets the same error
packet, so the tracker does not tell the two apart.

What was **not** observed: a real client sending these values. The requests below are hand-built.
What clients send is read from their source in [external-evidence.md](external-evidence.md).

## Environment and Prerequisites

- Date and time (UTC): 2026-12-09, 13:43
- Artifact under test: `torrust-tracker` built from `develop` at `09eaff452` (the spec branch adds
  only documentation), `cargo build --bin torrust-tracker`, stable Rust toolchain `rustc 1.100.0`,
  `dev` profile.
- Operating system / environment: Linux 7.0.0-44-generic, local machine, Python 3.14.4, curl.
- Prerequisites and setup performed: the tracker started with the configuration below, passed in
  the `TORRUST_TRACKER_CONFIG_TOML` environment variable. Non-default ports avoid other trackers on
  the machine. The UDP packets are built with Python's standard library (`struct`, `socket`)
  because `torrust-tracker-client` takes the event as its own enum and cannot send `4` or `5`.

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
path = "./.tmp/event-paused-repro/sqlite3.db"

[[udp_trackers]]
bind_address = "127.0.0.1:36969"

[[http_trackers]]
bind_address = "127.0.0.1:37070"

[health_check_api]
bind_address = "127.0.0.1:31313"
```

```bash
mkdir -p .tmp/event-paused-repro
TORRUST_TRACKER_CONFIG_TOML="$(cat tracker.toml)" ./target/debug/torrust-tracker > .tmp/event-paused-repro/tracker.log 2>&1 &
```

The UDP probe, saved as `udp_announce.py` outside the repository and not kept. It makes a real
connect request first, so the announce carries a connection id the tracker issued:

```python
import socket, struct, sys
event = int(sys.argv[1]); left = int(sys.argv[2]); peer = sys.argv[3].encode()
addr = ("127.0.0.1", 36969)
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3)
s.sendto(struct.pack(">qii", 0x41727101980, 0, 0x1111), addr)
d, _ = s.recvfrom(2048)
_, _, conn = struct.unpack(">iiq", d[:16])
ih = bytes.fromhex("3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0")
pkt = struct.pack(">qii20s20sqqqiIIiH", conn, 1, 0x1234, ih, peer, 0, left, 0, event, 0, 0, -1, 6882)
s.sendto(pkt, addr); d, _ = s.recvfrom(2048)
a, t = struct.unpack(">ii", d[:8])
if a == 3:
    print("event", event, "-> action", a, "transaction_id", hex(t), "message", d[8:].decode())
else:
    i, le, se = struct.unpack(">iii", d[8:20])
    print("event", event, "-> action", a, "transaction_id", hex(t), "interval", i, "leechers", le, "seeders", se, "peers", (len(d) - 20) // 6)
```

The steps below ran one at a time, each after the previous one returned.

## Verification Processes

### V1 - HTTP refuses `event=paused` (scenario M1)

- Goal: show the reply a BEP 21 partial seed gets over HTTP, next to the reply to the same
  request with `event=started` and with no event.
- Initial state: tracker just started, no torrents.
- Status: `DONE`

#### Steps Performed

1. Started 13:43:33.445, ended 13:43:33.451. Announce with `event=paused`:

   ```bash
   curl -s -i "http://127.0.0.1:37070/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB00000000000000001&port=6881&uploaded=0&downloaded=0&left=100&compact=0&event=paused"
   ```

2. Started 13:43:33.451, ended 13:43:33.457. The same request with `event=started`.
3. Started 13:43:33.457, ended 13:43:33.463. The same request with no `event` key (without `-i`).

#### Observed Result

Step 1, refused. The HTTP status is `200`, as for every bencoded tracker failure:

```text
HTTP/1.1 200 OK
content-type: text/plain; charset=utf-8
vary: accept-encoding
x-request-id: dc32a4a6-bbc7-49a8-953d-cb86e01a3d74
content-length: 84
date: Wed, 09 Dec 2026 13:43:33 GMT

d14:failure reason62:Invalid announce request: invalid param value paused for evente
```

Step 2, accepted:

```text
HTTP/1.1 200 OK
content-type: application/octet-stream
vary: accept-encoding
x-request-id: ae1cee8e-cb3f-4c16-b1df-39d509a63197
content-length: 75
date: Wed, 09 Dec 2026 13:43:33 GMT

d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
```

Step 3, accepted:

```text
d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
```

The tracker log has the request line of step 1 and no error line for it:

```text
{"timestamp":"2026-12-09T13:43:33.449458Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"request","server_socket_addr":"127.0.0.1:37070","service_binding":"http://127.0.0.1:37070/","method":"GET","uri":"/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB00000000000000001&port=6881&uploaded=0&downloaded=0&left=100&compact=0&event=paused","request_id":"dc32a4a6-bbc7-49a8-953d-cb86e01a3d74"}
```

#### Conclusion

Reproduced. An HTTP announce with `event=paused` is refused with
`Invalid announce request: invalid param value paused for event`. The peer is not stored and gets
no peer list.

### V2 - UDP refuses event `4`, and event `5` the same way (scenario M2)

- Goal: show the reply to a UDP announce with event `4` (the number libtorrent writes for
  `paused`), next to event `0` (accepted) and event `5` (a number no document defines).
- Initial state: the same tracker process, ten seconds after V1. The swarm held the HTTP peer of
  V1 and one more peer from a first run of the probe that was discarded: that run packed `left`
  and `uploaded` in the wrong order, so its event `0` announce stored a seeder. Its replies to
  events `4` and `5` were the same as below. The script above is the corrected one.
- Status: `DONE`

#### Steps Performed

1. Started 13:43:43.247, ended 13:43:43.259. Event `0`:

   ```bash
   python3 -I udp_announce.py 0 100 -qB00000000000000003
   ```

2. Started 13:43:43.259, ended 13:43:43.272. Event `4`:

   ```bash
   python3 -I udp_announce.py 4 100 -qB00000000000000003
   ```

3. Started 13:43:43.272, ended 13:43:43.287. Event `5`:

   ```bash
   python3 -I udp_announce.py 5 100 -qB00000000000000003
   ```

#### Observed Result

```text
event 0 -> action 1 transaction_id 0x1234 interval 120 leechers 1 seeders 1 peers 1
event 4 -> action 3 transaction_id 0x1234 message Invalid request: Invalid announce event
event 5 -> action 3 transaction_id 0x1234 message Invalid request: Invalid announce event
```

Tracker log lines for steps 2 and 3 of the first run (the ones of the second run differ only in
ids and time):

```text
{"timestamp":"2026-12-09T13:43:33.483678Z","level":"ERROR","kind":"log","target":"UDP TRACKER","message":"response error","error":"error parsing request: SendableRequestParseError { message: \"Invalid announce event\", reply_message: \"Invalid announce event\", opt_connection_id: Some(ConnectionId(I64(671555523689585053))), opt_transaction_id: Some(TransactionId(I32(4660))) }","client_socket_addr":"127.0.0.1:43748","server_socket_addr":"127.0.0.1:36969","service_binding":"udp://127.0.0.1:36969","request_id":"72acac10-287a-4926-926f-60b64024c5b5","transaction_id":"4660"}
{"timestamp":"2026-12-09T13:43:33.495984Z","level":"ERROR","kind":"log","target":"UDP TRACKER","message":"response error","error":"error parsing request: SendableRequestParseError { message: \"Invalid announce event\", reply_message: \"Invalid announce event\", opt_connection_id: Some(ConnectionId(I64(-9067135517641273784))), opt_transaction_id: Some(TransactionId(I32(4660))) }","client_socket_addr":"127.0.0.1:38014","server_socket_addr":"127.0.0.1:36969","service_binding":"udp://127.0.0.1:36969","request_id":"2445f0b6-7730-4bf8-8cfc-8b79c5afbd90","transaction_id":"4660"}
```

#### Conclusion

Reproduced. The UDP tracker refuses event `4` with an error packet (action `3`) whose text is
`Invalid request: Invalid announce event`, logged at `ERROR`. Event `5` gets the same reply: the
check is the range `0..=3` in the wire parser and knows nothing about BEP 21. The log line names
no event number, so the tracker's own logs cannot say which number a refused client sent.

### V3 - A real client with deselected files (scenario M3)

- Goal: capture the announce a libtorrent-based client and Transmission send for a torrent that
  is finished with some files deselected.
- Status: `TODO`. Not run while drafting: no BitTorrent client is installed on the machine
  except aria2, and installing one needs the maintainer's permission. The specification lists it
  as an open question.
