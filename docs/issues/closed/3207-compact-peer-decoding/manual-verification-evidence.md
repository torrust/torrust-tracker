---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3207-compact-peer-decoding/ISSUE.md
last-updated-utc: "2026-12-11 20:37"
---

# Manual Verification Evidence

Reproduction of F2 and F3 before the fix (V1), the red runs (V2), the green run and the final
like-for-like recheck after the last production change (V3), and the CLI scenario (V4).

## Environment and Prerequisites

- Date and time (UTC): 2026-12-08 19:02
- Artifact under test: `torrust/develop` at `eb9439295`, package `torrust-tracker-http-protocol`
  (the `develop` tip of 2026-12-08; no PR-branch code).
- Operating system / environment: Linux, stable Rust `rustc 1.100.0 (0ef1bc386 2026-11-09)`,
  `cargo test` default `test` profile.
- Setup: the throwaway integration test below was saved as
  `packages/http-protocol/tests/probe_tmp.rs`, run, and removed. It is not committed.

## V1 - Reproduction (before the fix)

Outcome: **Reproduced** (the panic and the data loss were both observed).

The wrong outcome is internal to a library (no CLI or server surface exposes it), so a temporary
test at the public API is the real artifact. Its code, verbatim:

```rust
use torrust_tracker_http_protocol::v1::responses::announce::{CompactPeer, DeserializedCompact, DeserializedCompactParsed};

#[test]
fn f2_lengths() {
    for len in [0usize, 5, 6, 7, 17, 18, 19] {
        let bytes = vec![1u8; len];
        let r = std::panic::catch_unwind(|| CompactPeer::new_from_bytes(&bytes));
        println!("F2 len={len}: {:?}", r.map_err(|_| "PANIC"));
    }
}

#[test]
fn f3_peers6_and_remainder() {
    // 1 IPv4 peer (6 bytes) + 1 IPv6 peer (18 bytes) in peers6; plus 3 stray bytes after the IPv4 peer.
    let mut peers = vec![127, 0, 0, 1, 0x1f, 0x90];
    peers.extend_from_slice(&[9, 9, 9]);
    let mut peers6 = vec![0u8; 15];
    peers6.push(1); // ::1
    peers6.extend_from_slice(&[0x1f, 0x91]);
    let raw = DeserializedCompact { complete: 1, incomplete: 0, interval: 120, min_interval: 120, peers, peers6 };
    println!("F3 raw peers6 len = {}", raw.peers6.len());
    let parsed = DeserializedCompactParsed::from(raw);
    println!("F3 parsed = {parsed:?}");
}
```

Command: `cargo test -p torrust-tracker-http-protocol --test probe_tmp -- --nocapture --test-threads=1`

Output (relevant lines):

```text
thread 'f2_lengths' panicked at packages/http-protocol/src/v1/responses/announce/encoding.rs:248:36:
index out of bounds: the len is 0 but the index is 0
F2 len=0: Err("PANIC")

thread 'f2_lengths' panicked at packages/http-protocol/src/v1/responses/announce/encoding.rs:249:54:
index out of bounds: the len is 5 but the index is 5
F2 len=5: Err("PANIC")
F2 len=6: Ok(V4(CompactPeerData { ip: 1.1.1.1, port: 257 }))
F2 len=7: Ok(V4(CompactPeerData { ip: 1.1.1.1, port: 257 }))
F2 len=17: Ok(V4(CompactPeerData { ip: 1.1.1.1, port: 257 }))
F2 len=18: Ok(V6(CompactPeerData { ip: 101:101:101:101:101:101:101:101, port: 257 }))
F2 len=19: Ok(V4(CompactPeerData { ip: 1.1.1.1, port: 257 }))
F3 raw peers6 len = 18
F3 parsed = DeserializedCompactParsed { complete: 1, incomplete: 0, interval: 120, min_interval: 120,
  peers: CompactPeerList { peers: [V4(CompactPeerData { ip: 127.0.0.1, port: 8080 })] } }
```

Reading: F2 panics at lengths 0 and 5 and returns a value for 7, 17 and 19 (read as IPv4, extra
bytes ignored). F3: the input holds one IPv4 peer, 3 stray bytes after it and one IPv6 peer in
`peers6`; the parsed result holds only the IPv4 peer. The IPv6 peer and the stray bytes are gone
with no error.

## V2: red runs

### V2a: before the fix (2026-12-11 17:32 UTC)

State: `develop` at `84799a430` plus the test below, run before any production change, on stable
`rustc 1.100.1`. The test is not committed while it fails (no commit holds a failing test); it
enters the tree with the fix in the `TryFrom` commit.

```rust
#[test]
fn it_should_decode_both_ipv4_and_ipv6_compact_peers() {
    let mut peers6 = Ipv6Addr::LOCALHOST.octets().to_vec();
    peers6.extend_from_slice(&8081u16.to_be_bytes());

    let compact = DeserializedCompact {
        complete: 1, incomplete: 1, interval: 120, min_interval: 60,
        peers: vec![127, 0, 0, 1, 0x1F, 0x90],
        peers6,
    };

    let parsed = DeserializedCompactParsed::from(compact);

    assert_eq!(parsed.peers, CompactPeerList::new(vec![
        CompactPeer::V4(CompactPeerData { ip: Ipv4Addr::LOCALHOST, port: 8080 }),
        CompactPeer::V6(CompactPeerData { ip: Ipv6Addr::LOCALHOST, port: 8081 }),
    ]));
}
```

Command: `cargo test -p torrust-tracker-http-protocol --lib it_should_decode_both`

```text
test v1::responses::announce::deserialization::tests::it_should_decode_both_ipv4_and_ipv6_compact_peers ... FAILED
assertion `left == right` failed
  left: CompactPeerList { peers: [V4(CompactPeerData { ip: 127.0.0.1, port: 8080 })] }
 right: CompactPeerList { peers: [V4(CompactPeerData { ip: 127.0.0.1, port: 8080 }), V6(CompactPeerData { ip: ::1, port: 8081 })] }
test result: FAILED. 0 passed; 1 failed
```

Outcome: red. The IPv6 peer in `peers6` is dropped, which is F3.

### V2b: red under two mutations (2026-12-11 17:45 UTC)

State: the commit `fix(http-protocol): [#3207] decode peers6 and reject a partial compact entry`, on stable `rustc 1.100.1`. Each mutation edits `deserialization.rs` in the working tree
only; the file was restored with `git checkout` after each run, nothing staged.

Command for both: `cargo test -p torrust-tracker-http-protocol --lib deserialization`

| Mutation | Result | Tests seen red |
| -------- | ------ | -------------- |
| `peers6` decoding removed (`.chain(v6_entries[..0]...)`) | 4 passed, 3 failed | `it_should_decode_both_ipv4_and_ipv6_compact_peers`, `it_should_decode_an_ipv6_only_response`, `it_should_list_ipv4_peers_before_ipv6_peers_in_wire_order` |
| remainder check of `peers` removed (`if !v4_rest.is_empty()` block) | 5 passed, 2 failed | `it_should_reject_a_trailing_partial_ipv4_entry`, `it_should_reject_a_string_shorter_than_one_entry` |

A third run (2026-12-11 18:42 UTC), same command and state, removed the remainder check of `peers6`
(the `if !v6_rest.is_empty()` block):

| Mutation | Result | Tests seen red |
| -------- | ------ | -------------- |
| remainder check of `peers6` removed | 7 passed, 1 failed | `it_should_reject_a_trailing_partial_ipv6_entry` |

Outcome: red under all three mutations, so the IPv6 and partial-entry tests pin the behavior.

## V3: green run and final recheck (2026-12-11 17:46 UTC)

State: the commit `feat(tracker-client): [#3207] print decoded peers for a compact HTTP announce response`
(the last production change), stable `rustc 1.100.1`.

- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-axum-http-server -p torrust-tracker-client`:
  every test result `ok`, 0 failed (107 unit tests in `http-protocol`, 72 in the client lib).
- `cargo machete`: no finding in the changed packages (`http-protocol`, `axum-http-server`, `tracker-client`); the findings it prints are in other crates and were there before. `cargo clippy --workspace --all-targets`: clean. `linter all` ran in the pre-commit hook of every commit.

Recheck of V1 through the new API, with a throwaway integration test (removed afterwards), run with
`cargo test -p torrust-tracker-http-protocol --test probe_3207 -- --nocapture`. Its code:

```rust
use torrust_tracker_http_protocol::v1::responses::announce::deserialization::{DeserializedCompact, DeserializedCompactParsed};

fn compact(peers: Vec<u8>, peers6: Vec<u8>) -> DeserializedCompact {
    DeserializedCompact { complete: 1, incomplete: 1, interval: 120, min_interval: 60, peers, peers6 }
}

#[test]
fn probe() {
    let mut v6 = std::net::Ipv6Addr::LOCALHOST.octets().to_vec();
    v6.extend_from_slice(&8081u16.to_be_bytes());
    println!("input1 (valid v4 + v6): {:?}", DeserializedCompactParsed::try_from(compact(vec![127, 0, 0, 1, 0x1F, 0x90], v6.clone())));
    println!("input2 (v4 + 3 stray bytes, v6): {:?}", DeserializedCompactParsed::try_from(compact(vec![127, 0, 0, 1, 0x1F, 0x90, 1, 2, 3], v6)));
}
```

Output:

```text
input1 (valid v4 + v6): Ok(DeserializedCompactParsed { complete: 1, incomplete: 1, interval: 120, min_interval: 60, peers: CompactPeerList { peers: [V4(CompactPeerData { ip: 127.0.0.1, port: 8080 }), V6(CompactPeerData { ip: ::1, port: 8081 })] } })
input2 (v4 + 3 stray bytes, v6): Err(PartialEntry { field: "peers", length: 9, entry_size: 6 })
```

Reading: F3 is fixed (IPv4 then IPv6 peer decoded; the partial entry is a typed error, not dropped). F2 is
fixed at compile time: `from_ipv4_bytes(&[u8; 6])` and `from_ipv6_bytes(&[u8; 18])` accept no other
length, so the probe of V1 (lengths 0, 5, 7, 17, 19) no longer compiles.

## V4: CLI scenario M3 (2026-12-11 17:46 UTC)

State: the same commit as V3. A local tracker (`torrust-tracker`, one HTTP tracker on
`127.0.0.1:7070`, config in `.tmp/`) and the commands of M3 with stdout redirected.

```text
$ tracker_client http announce http://127.0.0.1:7070 9c38422213e30bff212b30c360d26f9a02136422 --port 8081 > .tmp/announce-first.json
{"complete":1,"incomplete":0,"interval":120,"min interval":120,"peers":[]}
$ tracker_client http announce http://127.0.0.1:7070 9c38422213e30bff212b30c360d26f9a02136422 --compact 1 > .tmp/announce-compact.json
{"complete":2,"incomplete":0,"interval":120,"min interval":120,"peers":["127.0.0.1:8081"]}
$ tracker_client http announce ... --compact 0 --port 8082 > .tmp/announce-normal.json
{"complete":3,"incomplete":0,"interval":120,"min interval":120,"peers":[{"ip":"127.0.0.1","peer id":[...],"port":8081},{"ip":"127.0.0.1","peer id":[...],"port":17548}]}
```

Outcome: passed. The compact response prints the decoded peer as an `ip:port` string and has no
`peers6` key; the non-compact output keeps its previous shape. The partial-entry path (stderr record,
exit 1) is covered by the unit test `it_should_fail_on_a_compact_response_with_a_partial_peer_entry` and
`announce_command`'s `bail!`; the tracker never sends such a response, so it was not run live.

### Review round 1 follow-up (2026-12-11 18:43 UTC)

After the review of PR #3238, tests were added: a response without the `peers6` key (`from_bytes`),
IPv6 wire order, a real encoder round trip, and two command-level tests of `tracker_client` against a
fake tracker (the decoded peers; a partial entry gives empty stdout, exit `1` and two stderr records).
`cargo test -p torrust-tracker-http-protocol -p torrust-tracker-client` passes (108 unit tests in
`http-protocol`, 12 in `output_contract`).
