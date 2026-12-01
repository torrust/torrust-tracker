---
doc-type: test-design-review
issue-spec: docs/issues/closed/3055-key-expiry-beyond-domain-maximum/ISSUE.md
last-updated-utc: "2026-12-01 14:12"
---

# Test design review: key expiry beyond the domain maximum

Prose-first Arrange-Act-Assert comparison of each regression test of the spec, written before maintainer review, as
the `write-unit-test` skill asks.

## What each module decides

- `key::expiry_from_now` decides whether an expiry is allowed. It is `pub(crate)` and has two callers, so it is
  tested through `generate_key`, the public function that the rule is promised on.
- `KeysHandler` decides nothing about the limit. Its tests are collaboration tests: they pin that every path asks
  the rule before it stores, and that a rejected request leaves nothing in the database or in memory.
- The stores decide nothing about the limit either. The driver test pins what the domain needs from them: they
  hold the maximum.
- The REST handlers already map the error to `400` (tested in #3051). The contract tests pin what a client sees.

## `generate_key` and `MAX_KEY_EXPIRY` (unit, `packages/tracker-core/src/authentication/key/mod.rs`)

Module `when_the_key_would_expire_after_the_maximum_key_expiry`. Every test stops the clock, so the expiry is
exact.

- `it_should_pin_the_maximum_key_expiry_to_the_last_second_that_has_a_calendar_date`
  - Arrange: the timestamp of `chrono::DateTime::<Utc>::MAX_UTC`.
  - Assert: the constant equals it. The constant is a literal, so a `chrono` change fails this test and does not
    move the limit silently.
- `it_should_generate_a_key_that_expires_exactly_at_the_maximum`
  - Arrange: clock at the Unix epoch. Act: a key with a lifetime of `MAX_KEY_EXPIRY`. Assert: it expires at the
    maximum.
- `it_should_give_a_key_that_expires_at_the_maximum_an_expiry_date`
  - Same key. Act: `expiry_time()`. Assert: `+262142-12-31 23:59:59 UTC`. This is the promise the maximum exists
    for; the text makes the limit readable in the test.
- `it_should_return_an_error_with_the_requested_seconds` (two cases: one second after the maximum, 2^63 seconds)
  - Assert: `DurationOverflow` with the requested seconds. The two cases are the two ranges of the bug.
- `it_should_compare_the_expiry_with_the_maximum_and_not_the_lifetime`
  - Arrange: clock at 100 seconds. Act: two keys, one whose lifetime ends at the maximum and one a second later.
    Assert: the first is accepted and the second rejected. With the clock at the epoch a rule that compared the
    lifetime would pass every other test (mutation M2).
- `it_should_ignore_the_fraction_of_a_second_which_no_store_keeps`
  - Arrange: clock at half a second. Act: a lifetime of `MAX_KEY_EXPIRY`. Assert: accepted, and it has an expiry
    date. The stores and `expiry_time` drop the fraction, so the rule does too (mutation M4).

The older module `when_the_lifetime_of_the_key_overflows_the_clock` stays: `u64::MAX` seconds is the clock overflow
of #3051, a different branch of the same function. Its message test follows the new wording.

## `KeysHandler` (collaboration, `packages/tracker-core/src/authentication/handler.rs`)

Module `when_the_key_would_expire_after_the_maximum_key_expiry`, three tests with the same two cases:
`it_should_not_add_a_randomly_generated_key`, `it_should_not_add_a_pre_generated_key`,
`it_should_not_generate_an_expiring_key`.

- Arrange: `keys_handler_with_the_clock_stopped_at_the_unix_epoch` builds a handler over a real, empty SQLite
  database and keeps the store and the in-memory repository, so the test can look into both.
- Act: the one call under test.
- Assert: `assert_rejected_and_nothing_kept` checks the error with the requested seconds, that the database holds
  no key and that the in-memory repository is empty. The failure message prints the actual result, which is how
  the red run reads without opening the file ("got: Ok(PeerKey ...)", "got: Err(DatabaseError ...)").
- A real database, not a mock: before the fix the wrong outcome above `i64::MAX` came from the store's own
  conversion, which a mock would not reproduce.
- `InMemoryKeyRepository::is_empty` is new and test-only. Without it a test cannot see that no random key was kept,
  because the key of a rejected request is unknown.
- The pre-generated test is not redundant with the random one: that branch had its own check (mutation M6).

## Driver test (`packages/tracker-core/src/databases/driver/mod.rs`)

- `it_should_save_and_load_a_key_that_expires_at_the_maximum_key_expiry`, run by `run_maximum_key_expiry_test`.
- Arrange: a permanent key whose `valid_until` is set to `MAX_KEY_EXPIRY`. Act: add it and read it back. Assert:
  the expiry read is the maximum.
- It is outside `run_tests` so that the MySQL driver test can leave it out until #3093; the SQLite and PostgreSQL
  driver tests call it. It passes before and after this fix: it guards the stores, not the fix. Issue #3093 has the
  run that shows it failing on MySQL's 32-bit column.

## REST contract (`packages/axum-rest-api-server/tests/server/v1/contract/context/auth_key.rs`)

- `should_fail_adding_a_random_auth_key_that_would_expire_after_the_maximum_key_expiry`,
  `should_fail_uploading_an_auth_key_that_would_expire_after_the_maximum_key_expiry` and
  `deprecated_generate_key_endpoint::should_fail_generating_an_auth_key_that_would_expire_after_the_maximum_key_expiry`,
  each with 10^13 and 2^63 seconds: the six requests of the reproduction.
- Arrange: an ephemeral private tracker. Act: the request to a real server. Assert: `400` with the full body, and
  no key in the tracker's database (`stored_auth_keys`).
- The request uses `expect("the tracker should answer the request")`, so the red run says what was expected when
  the handler panicked and the connection closed.
- These tests use the real clock: both values are far beyond the maximum whatever the time is.

## Duplication and naming

- The three handler tests and the three contract tests repeat their bodies with one call different. A shared
  helper for the act would hide which path a test covers; the arrange and the assert are shared already.
- The expected REST body is written in each contract test, as the existing overflow tests do, so a failure shows
  the text.
- Names say the outcome ("should not add", "should fail ... that would expire after the maximum key expiry"), not
  the mechanism.

## Not tested, and why

- A `PeerKey` built directly with a later expiry still panics in `expiry_time()`: out of scope, #3095.
- MySQL holding the maximum: #3093.
