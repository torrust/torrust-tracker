---
doc-type: evidence
github-issue: 3095
---

# Manual Verification Evidence - Issue #3095

## V1 - Reproduction on `torrust/develop` (`7db78c6a5`), 2026-12-02 18:04 UTC

Toolchain: stable Rust, the repository's default. A temporary test module appended to
`packages/tracker-core/src/authentication/key/peer_key.rs`, run with
`cargo test -p torrust-tracker-core --lib tmp_repro_3095 -- --nocapture`, then reverted with
`git checkout` (nothing of it is committed):

```rust
let key = PeerKey { key: Key::random(), valid_until: Some(Duration::from_secs(8_210_266_876_800)) };
key.expiry_time();                       // 8210266876800 = MAX_KEY_EXPIRY + 1 second
key.to_string();                         // Display calls expiry_time()
serde_json::from_str::<PeerKey>(r#"{"key":"short","valid_until":{"secs":8210266876800,"nanos":0}}"#);
```

Output:

```text
deserialized: Some(8210266876800s)
test ...::deserialize_skips_every_check ... ok
thread '...::display_above_the_maximum_panics' panicked at torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
thread '...::expiry_time_above_the_maximum_panics' panicked at torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
test result: FAILED. 1 passed; 2 failed
```

Result: **Reproduced.** A struct literal builds a `PeerKey` above `MAX_KEY_EXPIRY`; `expiry_time()` and
`Display` panic. The derived `Deserialize` accepts both an invalid key (`"short"`) and the late expiry.

## V2 - Where a `PeerKey` is built on `develop`

`grep -rnE "PeerKey \{" packages console src tests`, production code only:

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

## V3 - A stored row above the maximum aborts startup

`load_keys` collects `peer_key_from_row` over every row, so one row that returns an error fails the whole load.
`src/app.rs:378` maps that error to `Error::InitialPersistenceLoad`, so the tracker does not start, and the REST
`reload_keys` call fails. This is already the behavior for a negative `valid_until`. It is what a validating loader
would do to a row above the maximum, which makes the loading decision (Q3 of the spec) a startup question, not only
a data one. Read from the code, not run.
