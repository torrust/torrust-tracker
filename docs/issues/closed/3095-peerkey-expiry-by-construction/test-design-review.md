---
spec-path: docs/issues/closed/3095-peerkey-expiry-by-construction/test-design-review.md
last-updated-utc: "2026-12-09 18:06"
semantic-links:
  related-artifacts:
    - docs/issues/closed/3095-peerkey-expiry-by-construction/ISSUE.md
---

# Test Design Review

## T3 - `KeyExpiry` Constructor and Serde

### Arrange

Each test names the one expiry it builds: the epoch, an ordinary time, the maximum, one second after it,
`Duration::MAX`, or a value with a fraction of a second. The JSON payloads are literals, so the wire format is
visible in the test and not derived from the code under test.

### Act

`KeyExpiry::new`, `serde_json::to_string` or `serde_json::from_str`: one production call per test.

### Assert

The boundary is pinned on both sides (the maximum accepted, one second after it rejected). The message test names
the maximum and the rejected value. The serialization test pins `{"secs":100,"nanos":0}`, the shape an expiry always
had. The fraction tests pin the whole-second rule of Q4: a fraction is dropped, and a fraction after the last whole
second of the maximum does not make it too late.

### Review

Mutate-then-restore, both run on 2026-12-09:

- Removing the range check (`if false && ...`) fails 4 tests: both rejection cases, the message and the
  deserialization test.
- Keeping the fraction (`Duration::new(seconds, nanos)`) fails 2 tests: the two fraction tests.

No test restates the implementation. The rejection cases use `rstest` cases of one behavior; the unit tests of the
whole-second rule and of the display stay separate because each fails for a different reason.

## T2 - Loader and Store Regression Tests (Now Green)

### Arrange

The unit tests pass the stored value to `peer_key_from_row` and `parse_valid_until` directly: one second after the
maximum, `i64::MAX`, the maximum itself and a negative value. The SQLite tests insert the row with the SQL literal
`8210266876800` into a migrated store, the way a hand-edited database would hold it. The PostgreSQL and MySQL driver
tests insert the same row with raw SQL through their own pools, because the stores cannot write it.

### Act

One production call per test: the loader function, or `load_keys` and `get_key_from_keys` on the store.

### Assert

`Error::MalformedDatabaseRecord` for the given driver; the message names the maximum (`8210266876799`) and, in the
driver tests, the stored value. The unit test checks that the message does not contain the key; the shared driver
test goes further and checks the message and the `Debug` output of the error with `assert_holds_no_secret`. The maximum itself still loads, so the boundary is pinned on both
sides. The property test draws the stored value from about -8.6e12 to 8.6e12 seconds, so the negative, the in-range
and the after-the-maximum case all come up.

### Review

The tests were red on `develop` `e15b11cd0` for the one reason the defect has (the loader returned `Ok`), see the
evidence section T2. They are green after T4, and removing the range check in `KeyExpiry::new` fails them again.
Deviation from the sketch of the strategy table: the shared driver check is a function the PostgreSQL and MySQL tests
call after their raw `INSERT`, because the placeholder syntax and the pool differ per driver; SQLite uses its fixture.

## T4 - `PeerKey` With a Bounded Expiry

### Arrange

Test literals use two small helpers in the crate's test support: `key_expiry(seconds)` and `key_expiry_at(duration)`.
They replace `Some(Duration::...)` where the test only needs a valid expiry, and they panic with a message if a test
asks for one after the maximum, so a test cannot build the invalid state by accident.

### Act

`serde_json::to_string` and `from_str` for `PeerKey`; `to_string` for the display; `verify_key_expiration`,
`generate_key` and the handler calls for the whole-second rule.

### Assert

The serialized form of a `PeerKey` is pinned as a literal (`{"key":..,"valid_until":{"secs":100,"nanos":0}}`), a
payload one second after the maximum fails to deserialize, and a key at the maximum formats without panicking. The four
tests that Q4 names state the new rule: the fraction is dropped (`it_should_ignore_the_fraction_of_a_second_which_no_store_keeps`
and the `with_nanoseconds` case), a key expires only strictly after its whole-second expiry
(`it_should_expire_a_key_only_strictly_after_its_expiry_time`, now with `999.999999999`, `1000.0` and `1000.000000001`
seconds) and the property compares against the expiry in whole seconds.

### Review

The test `it_should_refuse_to_add_a_key_that_expires_after_the_largest_stored_timestamp` of the SQLite store was
removed: it built a `PeerKey` with `u64::MAX` seconds, which cannot exist any more, so the refusal it guarded
(`i64::try_from` in the store) is unreachable by construction. The conversion in the three stores stays as it was; it
cannot fail for a `KeyExpiry`.
