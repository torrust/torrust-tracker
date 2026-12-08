---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3095-peerkey-expiry-by-construction/ISSUE.md
last-updated-utc: "2026-12-08 18:01"
---

# Manual Verification Evidence - Issue #3095

## Purpose

Evidence for the reproduction of the defect and for the analysis the specification rests on. The after-fix
scenarios (M2 and M3 of the specification, sections V4 and V5) are filled in during implementation.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-02 18:04 (V1 run); V2 and V3 read from the code the same day.
- Artifact under test: `torrust/develop` at `7db78c6a5` (a commit on `develop`).
- Operating system / environment: Ubuntu 26.04.1 LTS, Linux 7.0.0-44-generic.
- Toolchain: stable Rust, the repository default: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`.
- Prerequisites and setup performed: a clean worktree of `develop`; the temporary test module below, appended to
  `packages/tracker-core/src/authentication/key/peer_key.rs`, then removed with `git checkout` (nothing of it is committed).

## V1 - Reproduction: the panic and the unvalidated `Deserialize`

- Goal: show that a `PeerKey` above `MAX_KEY_EXPIRY` can be built, and that it panics when its expiry is read.
- Initial state: `develop`, no stored data involved.
- Status: `DONE`

Why a unit test and not a run of the real tracker: the defect needs a `PeerKey` built by a struct literal or by
`Deserialize`, and no running tracker builds one that way. A stored row above the maximum (a path a real tracker has)
does not panic today, so it cannot reproduce the panic; it is the subject of M2 and M3.

### Steps Performed

1. Appended the module shown after this list verbatim to `peer_key.rs`.
2. Ran `cargo test -p torrust-tracker-core --lib tmp_repro_3095 -- --nocapture`.
3. Removed the module with `git checkout packages/tracker-core/src/authentication/key/peer_key.rs`.

```rust
#[cfg(test)]
mod tmp_repro_3095 {
    use super::*;
    #[test]
    fn expiry_time_above_the_maximum_panics() {
        let key = PeerKey { key: Key::random(), valid_until: Some(Duration::from_secs(8_210_266_876_800)) };
        let _ = key.expiry_time();
    }
    #[test]
    fn display_above_the_maximum_panics() {
        let key = PeerKey { key: Key::random(), valid_until: Some(Duration::from_secs(8_210_266_876_800)) };
        drop(key.to_string());
    }
    #[test]
    fn deserialize_skips_every_check() {
        let json = r#"{"key":"short","valid_until":{"secs":8210266876800,"nanos":0}}"#;
        let key: PeerKey = serde_json::from_str(json).unwrap();
        println!("deserialized: {:?}", key.valid_until);
    }
}
```

`8210266876800` is `MAX_KEY_EXPIRY` plus one second. A first attempt used `let _ = key.to_string();` and was
refused by the workspace lint `let-underscore-drop`; the block above is the version that ran.

### Observed Result

```text
deserialized: Some(8210266876800s)
test authentication::key::peer_key::tmp_repro_3095::deserialize_skips_every_check ... ok

thread '...::display_above_the_maximum_panics' panicked at torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
thread '...::expiry_time_above_the_maximum_panics' panicked at torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
test ...::expiry_time_above_the_maximum_panics ... FAILED
test ...::display_above_the_maximum_panics ... FAILED
test result: FAILED. 1 passed; 2 failed
```

### Conclusion

**Reproduced.** A struct literal builds a `PeerKey` above `MAX_KEY_EXPIRY`; `expiry_time()` and `Display` panic. The
derived `Deserialize` accepts both an invalid key (`"short"`) and the late expiry.

## V2 - Where a `PeerKey` is built on `develop`

Read from the code with `grep -rnE "PeerKey \{" packages console src tests`, production code only:

| Site                                              | Source of the expiry                             | Checked against the maximum today |
| ------------------------------------------------- | ------------------------------------------------ | --------------------------------- |
| `key::generate_key`                               | `key::expiry_from_now`                           | Yes (#3055)                       |
| `KeysHandler::add_expiring_peer_key`              | its caller's `expiry_from_now`                   | Yes (#3055), by the caller        |
| `databases::driver::peer_key_from_row` (SQLite, PostgreSQL, MySQL `load_keys` and `get_key_from_keys`) | the stored `valid_until`, via `parse_valid_until` (rejects only negative values) | **No** |

Outside `torrust-tracker-core`, only the REST adapter (`peer_key_to_auth_key`) and one contract test
(`stored_auth_keys`) use `PeerKey`, and they read it; none builds one. Other `PeerKey` names in the
workspace are the unrelated UDP protocol type (`PeerKey::new(0)` in `udp-*`).
No code in the workspace deserializes a `PeerKey` (the `Deserialize` derive is unused; see finding F3 of
`docs/issues/closed/2902-1347-add-tests-tracker-core/`).

## V3 - A stored row above the maximum would abort the startup of a private tracker (proposed, not today)

Read from the code, not run. Today the loader accepts a positive expiry above the maximum, so such a row does not abort the startup; this section describes what the validating loader of Q3 does. `load_keys` collects `peer_key_from_row` over every row, so one row that returns an
error fails the whole load. `load_peer_keys` in `src/app.rs` skips the key load when `core.private` is false, so
only a **private** tracker reaches line 378, which maps the error to `Error::InitialPersistenceLoad` (the tracker
does not start). The REST `reload_keys` has no such condition and fails on any tracker. This is already the behavior
for a negative `valid_until`. A validating loader would do the same to a row above the maximum; the decision is Q3 of
the specification. M2 and M3 run it on a real tracker.

## V4 - Before the change, a stored row above the maximum on a private tracker

Status: `TODO` (M2).

## V5 - After the change, the same steps

Status: `TODO` (M3).
