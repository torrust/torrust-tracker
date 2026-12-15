---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3198-reject-malformed-percent-escapes/ISSUE.md
last-updated-utc: "2026-12-14 11:45"
---

<!-- cspell:ignore digitse -->

# Manual Verification Evidence

## Purpose

Real reproduction of the bug before the fix, recorded while drafting the specification. The final
like-for-like recheck (V2) is added after the fix.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-08 19:02 to 19:03
- Artifact under test: the `torrust-tracker` binary built from `develop` at `eb9439295` (Merge of
  PR #3150), no local changes to Rust code.
- Operating system / environment: Linux 7.0.0-44-generic, `rustc 1.100.0 (0ef1bc386 2026-11-09)`,
  `cargo build` (dev profile), `curl`.
- Prerequisites and setup performed: the tracker ran on loopback only, with the no-persistence
  container configuration and three addresses changed so it cannot collide with another tracker:

  ```bash
  sed -e 's/0.0.0.0:6969/127.0.0.1:16969/;s/0.0.0.0:7070/127.0.0.1:17070/;s/0.0.0.0:1313/127.0.0.1:11313/' \
    share/default/config/tracker.container.no-persistence.toml > tracker.toml
  target/debug/torrust-tracker --config-toml-path tracker.toml
  ```

  The HTTP tracker listened on `http://127.0.0.1:17070`. The tracker was stopped with `SIGINT` after
  the run.

## Verification Processes

### V1 - A malformed percent escape is accepted and changes the swarm (before the fix)

- Goal: show the wrong outcome from a client's point of view: a request with an unescaped `%` is
  answered as a success instead of a `failure reason`, and it is filed under a different info-hash.
- Initial state: a tracker with no torrents.
- Status: `DONE`. Outcome: **Reproduced** (the wrong outcome itself was observed).

#### Steps Performed

The steps are dependent, so they ran one at a time, in this order. `$B` is `http://127.0.0.1:17070`
and `$PA` is `-qB00000000000000001`.

1. Announce with `info_hash=%zz` followed by 17 `a` (a `%` that is not followed by two hexadecimal
   digits), as a seeder (`left=0`):

   ```bash
   curl -s -i --path-as-is "$B/announce?info_hash=%zzaaaaaaaaaaaaaaaaa&peer_id=$PA&port=6881&uploaded=0&downloaded=0&left=0&compact=0"
   ```

2. Scrape the **correctly** escaped form of the 20 bytes `25 7a 7a` + 17 x `a`, that is `%25zz` followed
   by 17 `a`. Nobody has announced that info-hash with a correct request:

   ```bash
   curl -s "$B/scrape?info_hash=%25zzaaaaaaaaaaaaaaaaa"
   ```

3. Announce with a `peer_id` of 19 `a` and a bare `%` at the end, and a valid info-hash:

   ```bash
   curl -s "$B/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=aaaaaaaaaaaaaaaaaaa%&port=6881&uploaded=0&downloaded=0&left=0&compact=0"
   ```

4. Control: the `ip` parameter with a malformed escape (this one is strict):

   ```bash
   curl -s "$B/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=$PA&port=6881&uploaded=0&downloaded=0&left=0&compact=0&ip=%zz"
   ```

5. Scrape with the malformed form of step 1:

   ```bash
   curl -s "$B/scrape?info_hash=%zzaaaaaaaaaaaaaaaaa"
   ```

#### Observed Result

Step 1 (headers kept, `?` stands for a non-printable byte of the binary body):

```text
HTTP/1.1 200 OK
content-type: application/octet-stream
content-length: 75

d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 2 (the key of the `files` dictionary is the 20 raw bytes `25 7a 7a` and 17 x `61`, printed as
text `%zzaaaaaaaaaaaaaaaaa`):

```text
d5:filesd20:%zzaaaaaaaaaaaaaaaaad8:completei1e10:downloadedi0e10:incompletei0eeee
```

Step 3:

```text
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 4:

```text
d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
```

Step 5 (same swarm as step 2):

```text
d5:filesd20:%zzaaaaaaaaaaaaaaaaad8:completei1e10:downloadedi0e10:incompletei0eeee
```

#### Conclusion

- Step 1 answered `200` with a normal announce response, not a `failure reason`: the malformed `info_hash`
  was accepted.
- Step 2 shows the consequence: the seeder of step 1 is counted under the info-hash whose first bytes are
  `25 7a 7a` (`complete` is `1`), a torrent the client never named. The client meant something else, and
  nothing told it so.
- Step 3 was accepted as well (`200`, no `failure reason`): the peer id ended with the byte `0x25`.
  Only its acceptance was observed through the public surface; the stored byte was confirmed by the
  throwaway unit probe of the F1 finding in the
  http-protocol tests specification (finding F1 of `docs/issues/drafts/1347-add-tests-http-protocol/ISSUE.md`, PR #3161).
- Step 4 is the control: the same kind of malformed escape in `ip` is refused with a `failure reason`.
- Step 5: a scrape with a malformed escape is accepted and answered for the same wrong info-hash.

The bug is reproduced for announce (`info_hash`, `peer_id`) and scrape (`info_hash`). The bug is real and
visible to clients, with no server log needed.

---

### T2 - Red run of the regression tests (before the fix)

Toolchain: stable Rust, the workspace default (`cargo test`, no `+nightly`). Base: `develop` at `dddfbd91e`.

#### Increment 1 - decoder tests (`packages/http-protocol/src/percent_encoding.rs`)

Command: `cargo test -p torrust-tracker-http-protocol --lib malformed_percent_escape`

Result: `test result: FAILED. 0 passed; 12 failed; 0 ignored; 0 measured; 97 filtered out`. The twelve are the
six malformed values times `percent_decode_info_hash` and `percent_decode_peer_id`. Every failure is the
assertion that the decoder returned `Err` (lines of the two `assert!` calls), not a compile or fixture error.
The failure message read as a stranger, for the bare `%` at the end of the info-hash:

```text
a malformed percent escape in the info_hash "aaaaaaaaaaaaaaaaaaa%" must be rejected, but it decoded to Ok(InfoHash([97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 97, 37]))
```

The tests assert only `is_err()`, because the typed error does not exist yet; the fix commit adapts them to
assert the distinct error (D1), which the spec allows ("no test edited in it except to adapt the error type").
The existing tests of the decoders (valid escapes, plain wrong-length input) are unchanged and stay green.

Design review (prose-first Arrange-Act-Assert, compared with the code):

- Arrange: "a 20-character value that holds a `%` not followed by two hexadecimal digits, so that passing the
  escape through literally gives exactly 20 bytes and the length check cannot be what rejects it". In the code
  this is the named constant of each case (`BARE_PERCENT_AT_THE_END`, `HEX_DIGIT_THEN_NON_HEX_DIGIT`, ...), with
  one comment explaining why every value is 20 characters. The one causal difference is the malformed escape; no
  fixture is needed.
- Act: "decode the value as an info-hash or as a peer id". The production call `percent_decode_info_hash(raw)` or
  `percent_decode_peer_id(raw)` is visible in the test body.
- Assert: "the decoder refuses it". `assert!(result.is_err(), ...)` with a message that names the parameter, the
  value and what it decoded to. The expected result (a refusal) is specified independently of production code.
- Smells: no hidden Act, no production-derived expectation, one assertion for one complete result, helpers not
  needed. The two tests duplicate the case list on purpose (a table per decoder keeps each failure named after its
  decoder); the values are shared constants.
- Reviewed and kept: the six cases are the ones of the Regression Test Strategy. Valid-escape guards (AC3) already
  exist in the current tests; a lower- and upper-case hexadecimal guard is added with the fix, because it is green
  today and so is not a red test.

---

#### Increment 2 - query-level tests (`announce.rs`, `scrape.rs`)

Command: `cargo test -p torrust-tracker-http-protocol --lib v1::requests`, filtered to the new names.

Result: four new tests fail and one new test passes by design.

- Red (4): the announce `info_hash` and `peer_id` message tests (`describing_a_rejected_query`), the scrape
  `info_hash` message test, and the scrape test of a malformed hash within the first 100. The announce and scrape
  message tests panic in the existing `rejection_message` helper with ``called `Result::unwrap_err()` on an `Ok` value``
  and print what was accepted, for example `Scrape { info_hashes: [InfoHash([37, 122, 122, 97, ...])] }`: the bytes
  `25 7a 7a` of the literal `%zz`, the wrong swarm of V1. The within-100 test fails at its own assertion with
  "a malformed percent escape in the first of 100 info_hashes must be rejected, got Ok(Scrape { ... })".
- Green by design (1): `it_should_ignore_a_malformed_percent_escape_after_the_first_100_without_validating_it`
  pins that the cap still decides what is validated (the existing test does the same with a plainly invalid
  value). It is not a red test and guards the fix against validating past the cap.
- Expected texts are the literals of the Design: `invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must
  be followed by two hexadecimal digits` (and the `peer_id` form), asserted on the error's `Display`; the
  `Invalid announce request:` or `Invalid scrape request:` prefix is added by the existing `From` impls and is
  covered end to end by the contract test of increment 3.

Design review (prose-first Arrange-Act-Assert, compared with the code):

- Arrange: "a query whose `info_hash` (or `peer_id`) holds one malformed escape and every other parameter is valid".
  The query string is inline in the test body; `VALID_INFO_HASH`, `VALID_PEER_ID` are the module's existing
  constants for the incidental valid parameters, so the one causal difference is the malformed value.
- Act: `rejection_message(...)` (existing helper, one line: parse, `try_from`, `unwrap_err`, `to_string`) for the
  message tests, `parse_scrape(...)` for the cap tests. The production call `Announce::try_from` / `Scrape::try_from`
  stays inside the named helper the module already uses; the helper hides only incidental mechanics.
- Assert: the exact text, independently written as a literal, plus `assert_names_no_source_path` as in the
  neighboring tests; for the cap tests a `matches!` on the error variant with a message that shows the result.
- Smells: no hidden fixture coupling (the expected text does not use `echo` or the error type); one result per test.
  The red tests assert the existing variant name `InvalidInfoHashParam` in the within-100 test because the new
  variant does not exist yet; the fix commit adapts that one assertion to the new variant (D1).
- Reviewed and kept: three tests of the Regression Test Strategy (announce info hash and peer id, scrape message) and
  the two cap tests. The `peer_id` message test passes the value `aaaaaaaaaaaaaaaaaaa%` (a bare `%` at the end),
  which the query parser keeps raw.

---

#### Increment 3 - contract tests (`packages/axum-http-server`)

Command: `cargo test -p torrust-tracker-axum-http-server --test integration malformed_percent_escape`

Result: `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 77 filtered out`. Both fail at the contract
assertion, not at compile or setup: the real listener answered a normal success where a refusal is expected. For the
announce with `info_hash=%zzaaaaaaaaaaaaaaaaa`:

```text
response body should be a valid bencoded string for the 'Invalid announce request: invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digits' error, got "d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e"
```

The body is the `announce` response of V1 step 1 (`complete` 1: the peer was stored). The two tests are
`it_should_refuse_a_malformed_percent_escape_in_the_info_hash_or_the_peer_id` (announce, two values over a real
listener) and `it_should_refuse_a_malformed_percent_escape_in_the_info_hash` (scrape). They use the existing
`assert_failure_reason_contains` helper, which also checks the status `200`.

Design review (prose-first Arrange-Act-Assert, compared with the code):

- Arrange: "a started public tracker, and a request whose `info_hash` or `peer_id` holds one malformed escape while the
  other parameters are valid". The started environment is the module's usual setup; the valid parameters are encoded
  from `AnnounceBuilder::default()` as the neighboring `ip` test does, and the malformed value is inline.
- Act: one `GET` through the real client, visible in the test body.
- Assert: the exact `failure reason` text, written as a literal and including the `Invalid announce request:` or
  `Invalid scrape request:` prefix that the unit tests do not cover.
- Smells: the announce test loops over two cases in one test, like the neighboring `ip` test, so the one reason to
  fail is "a malformed escape is accepted". The scrape test has one case.
- Reviewed and kept: the contract level adds only the wire path (axum, the query, the `failure reason` prefix); the
  decoding cases stay at the unit level.

Stop for review: the three increments are the whole of T2. The fix (T3) has not been written and waits for the
maintainer's review of these tests.

---

### V2 - Final like-for-like recheck (after the fix)

- Goal: repeat the five steps of V1 unchanged against the fixed build.
- Date and time (UTC): 2026-12-11 18:35:37 for all six requests (one script, one request after the other, each
  step started after the previous one had finished; the clock of the record has a resolution of one second, so the
  order is the order of the list below). An earlier run of the same steps at 17:37 on the build before the rebase onto
  `develop` gave the same answers; this is the run recorded here, made on the build that the pull request carries.
- Artifact under test: the `torrust-tracker` binary built from the branch `3198-reject-malformed-percent-escapes` at
  the head that includes the fix commit `fix(http-protocol): [#3198] reject malformed percent escapes in info_hash and peer_id` and no later production change, dev profile,
  `rustc 1.100.1 (20ddd0171 2026-11-25)`. The same loopback configuration and addresses as V1 (`127.0.0.1:17070`), the
  tracker stopped with `SIGINT` after the run.
- Status: `DONE`. Outcome: **Fixed** (the expected refusals were observed, like for like).

#### Observed Result

`$B` is `http://127.0.0.1:17070` and `$PA` is `-qB00000000000000001`. The commands are those of V1, with `-i` added to
every one so that the status line is part of the evidence. Every answer has the status line `HTTP/1.1 200 OK`; the
body follows.

- Step 1, announce with `info_hash=%zzaaaaaaaaaaaaaaaaa` (the command of V1 step 1): the body is a refusal, no peer
  stored:

  ```text
  d14:failure reason130:Invalid announce request: invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digitse
  ```

- Step 2, scrape of the correctly escaped `%25zzaaaaaaaaaaaaaaaaa` (the command of V1 step 2), run after step 1: an entry
  for that info-hash with `complete` `0`, so step 1 did not file a peer under it (in V1 it answered `complete` `1`):

  ```text
  d5:filesd20:%zzaaaaaaaaaaaaaaaaad8:completei0e10:downloadedi0e10:incompletei0eeee
  ```

- Step 3, announce with `peer_id=aaaaaaaaaaaaaaaaaaa%` (the command of V1 step 3):

  ```text
  d14:failure reason128:Invalid announce request: invalid param value aaaaaaaaaaaaaaaaaaa% for peer_id: a '%' must be followed by two hexadecimal digitse
  ```

- Step 4, the control with `ip=%zz` (the command of V1 step 4), unchanged from V1:

  ```text
  d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
  ```

- Step 5, scrape with `info_hash=%zzaaaaaaaaaaaaaaaaa` (the command of V1 step 5):

  ```text
  d14:failure reason128:Invalid scrape request: invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digitse
  ```

- Added control, a valid announce with the escaped info-hash of the examples of the rustdoc, run last:

  ```bash
  curl -s -i "$B/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=$PA&port=6881&uploaded=0&downloaded=0&left=0&compact=0"
  ```

  ```text
  d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
  ```

  It is still answered as a success (`complete` `1`, `interval` `120`), so well-formed requests are unaffected.

#### Conclusion

Steps 1, 3 and 5 answer a `failure reason` that names the parameter and the rule, step 2 answers the zero-count
entry, step 4 is unchanged, and a valid request still works. The bug of V1 is fixed on the real artifact.

### T2 and T4 - Green run of the regression tests (after the fix)

Toolchain: stable Rust, the workspace default; on the fix commit `fix(http-protocol): [#3198] reject malformed percent escapes in info_hash and peer_id`.

- `cargo test -p torrust-tracker-http-protocol`: `116 passed` (library tests, including the twelve decoder cases,
  the four query-level message tests and the two cap tests of T2) and `12 passed` (doctests); `0 failed`.
- `cargo test -p torrust-tracker-axum-http-server`: `79 passed` in the integration suite (including the two contract
  tests of T2), `0 failed`.
- `cargo clippy -p torrust-tracker-http-protocol -p torrust-tracker-axum-http-server --all-targets`: no warnings.
- The pre-commit hook (`linter all`, `cargo machete`, `cargo deny check bans`, `cargo +nightly fmt --all -- --check`
  on the nightly Rust toolchain, doctests of the workspace) passed on the commit.
