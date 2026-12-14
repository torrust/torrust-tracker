---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3187-http-announce-empty-event/ISSUE.md
last-updated-utc: "2026-12-14 09:40"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the behavior. This is evidence from commands
actually performed against the artifact.

## Preserving Verification Artifacts

The run wrote its files under the git-ignored `.tmp/event-repro/`. Everything the evidence relies
on is copied into this document: the configuration changes, the commands, the responses and the
relevant log line.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-03 16:28
- Artifact under test: `torrust-tracker` built with `cargo build --bin torrust-tracker` (`dev`
  profile) from `develop` at `3ba958773` ("Merge torrust/torrust-tracker#3143"), with no local
  change.
- Toolchain: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, stable Rust toolchain.
- Operating system / environment: Ubuntu 26.04.1 LTS, x86_64. Requests sent with `curl 8.18.0`.
- Prerequisites and setup performed: a copy of
  `share/default/config/tracker.development.sqlite3.toml` with only these values changed, so the
  run could not collide with another tracker on the machine:

  ```toml
  [core.database]
  path = "./.tmp/event-repro/sqlite3.db"

  [[udp_trackers]]
  bind_address = "127.0.0.1:26868"

  [[udp_trackers]]
  bind_address = "127.0.0.1:26969"

  [[http_trackers]]
  bind_address = "127.0.0.1:27070"

  [[http_trackers]]
  bind_address = "127.0.0.1:27171"

  [http_api]
  bind_address = "127.0.0.1:21212"
  ```

  The tracker was started with
  `./target/debug/torrust-tracker --config-toml-path .tmp/event-repro/tracker.toml` and answered
  `GET /health_check` on port 27070 before the first announce.

## Verification Processes

### V1 - Baseline: the `event` values the HTTP announce accepts and rejects

- Goal: observe, before any change, what the HTTP tracker answers for each form of the `event`
  parameter.
- Initial state: a freshly started tracker with an empty database.
- Status: `DONE`

#### Steps Performed

1. One shell loop sent nine announces, one after another, to the same HTTP tracker. Each request
   was the base URL below plus one suffix. The loop is sequential; no two requests ran at the
   same time. The requests use the same peer, so the `complete` count in a reply depends on the
   earlier requests; the verdict (accepted or refused) does not.

   ```bash
   B='http://127.0.0.1:27070/announce?info_hash=%9c8b%22%13%e3%0b%ff%21%2b0%c3%60%d2o%9a%02%13d%22&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&compact=1'
   for e in "" "&event=" "&event=empty" "&event=started" "&event=completed" "&event=stopped" "&event=paused" "&event=Started" "&event"; do
     printf '%-18s -> ' "[$e]"
     curl -s -m 5 -o - -w '  (HTTP %{http_code})\n' "$B$e" | cat -v
   done
   ```

2. The tracker was stopped with `kill <pid>`.

#### Observed Result

```text
[]                 -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=]          -> d14:failure reason56:Invalid announce request: invalid param value  for evente  (HTTP 200)
[&event=empty]     -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=started]   -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=completed] -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=stopped]   -> d8:completei0e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=paused]    -> d14:failure reason62:Invalid announce request: invalid param value paused for evente  (HTTP 200)
[&event=Started]   -> d14:failure reason63:Invalid announce request: invalid param value Started for evente  (HTTP 200)
[&event]           -> d14:failure reason44:Invalid request: malformed query param evente  (HTTP 200)
```

The failure reason for `event=` has two spaces between "value" and "for": the echoed value is the
empty string.

Tracker log for the `event=` request (the tracker logs the request and a `200 OK` response, and
nothing that says the announce was refused):

```json
{"timestamp":"2026-12-03T16:28:19.177675Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"request","server_socket_addr":"127.0.0.1:27070","service_binding":"http://127.0.0.1:27070/","method":"GET","uri":"/announce?info_hash=%9c8b%22%13%e3%0b%ff%21%2b0%c3%60%d2o%9a%02%13d%22&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&compact=1&event=","request_id":"79750cd5-46a5-441b-9505-f127e8c2d0e7"}
{"timestamp":"2026-12-03T16:28:19.177724Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"response","server_socket_addr":"127.0.0.1:27070","service_binding":"http://127.0.0.1:27070/","latency_ms":"0","status_code":"200 OK","request_id":"79750cd5-46a5-441b-9505-f127e8c2d0e7"}
```

#### Conclusion

The finding is reproduced. With no `event` key the announce is accepted. `event=` (empty value)
is refused with "invalid param value  for event". `event=empty` is accepted like a regular
announce. `event=paused`, a capitalized value and a key with no `=` are refused.

UDP was not run. From the code (`packages/udp-protocol/src/request.rs`,
`Request::parse_bytes`, and `impl From<AnnounceEventBytes> for AnnounceEvent` in
`packages/udp-protocol/src/announce.rs`): event 0 is accepted and means none, 1 to 3 are the
three events, and any other value is refused with "Invalid announce event".

### V2 - Final recheck on the final build

- Goal: repeat the V1 loop after the change; `event=` must get the reply of the request without the key.
- Date and time (UTC): 2026-12-11 17:32
- Artifact: `torrust-tracker` (`dev` profile) built from `develop` at `84799a430` plus the uncommitted change of this issue
  (the `""` arm of `impl FromStr for Event`). Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`. Same configuration
  and ports as V1 (database under `.tmp/event-repro/`), same loop, fresh empty database, tracker stopped with `kill <pid>`.
- Status: `DONE`

```text
[]                 -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=]          -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=empty]     -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=started]   -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=completed] -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=stopped]   -> d8:completei0e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
[&event=paused]    -> d14:failure reason62:Invalid announce request: invalid param value paused for evente  (HTTP 200)
[&event=Started]   -> d14:failure reason63:Invalid announce request: invalid param value Started for evente  (HTTP 200)
[&event]           -> d14:failure reason44:Invalid request: malformed query param evente  (HTTP 200)
```

#### Conclusion

`[]`, `[&event=]` and `[&event=empty]` give the identical reply, byte for byte. `started`, `completed` and `stopped`
are unchanged. `paused`, `Started` and a key with no `=` are still refused. Only `event=` changed against V1.

### V3 - Red and green of the maintained regression tests

- Goal: record the red and green runs of the two regression tests of this issue, which `fix-bug` asks for in this file. They were run during the implementation but not recorded; this is a rerun of the same mutation, made after review 6304199935 of da2ce7 on PR #3233.
- Date and time (UTC): 2026-12-11 19:02
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Method: in `packages/http-protocol/src/v1/requests/announce.rs`, change the `"" | "empty" => Ok(Self::Empty)` arm of `impl FromStr for Event` to `"empty" => Ok(Self::Empty)` (red), run the two tests, restore the arm (green), run them again. After the restore, `git diff` of that file shows no change from the production arm.
- Code state: the branch at the commit `test(http-protocol): [#3187] name the event test after the asserted Event::Empty` (the production arm and the tests as pushed for review, before the merges from `develop`), plus the mutation above. The panic locations quoted below (`announce.rs:816:88`, `receiving_an_announce_request.rs:547:9`) are lines of that state; after the merges from `develop` the same asserts are at `announce.rs:817` and `receiving_an_announce_request.rs:577`. The run was not repeated on the merged head.
- Commands:

  ```bash
  cargo test -p torrust-tracker-http-protocol it_should_read_an_empty_event_value_and_the_word_empty_as_the_empty_event
  cargo test -p torrust-tracker-axum-http-server --test integration should_treat_an_empty_event_value_and_the_word_empty_as_an_announce_without_the_event_key
  ```

- Status: `DONE`

```text
## RED (arm removed)
test v1::requests::announce::tests::announce_request::it_should_read_an_empty_event_value_and_the_word_empty_as_the_empty_event ... FAILED
thread 'v1::requests::announce::tests::announce_request::it_should_read_an_empty_event_value_and_the_word_empty_as_the_empty_event' (149888) panicked at packages/http-protocol/src/v1/requests/announce.rs:816:88:
called `Result::unwrap()` on an `Err` value: InvalidParam { param_name: "event", param_value: "" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 97 filtered out; finished in 0.00s
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_treat_an_empty_event_value_and_the_word_empty_as_an_announce_without_the_event_key ... FAILED
thread 'server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_treat_an_empty_event_value_and_the_word_empty_as_an_announce_without_the_event_key' (152751) panicked at packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs:547:9:
assertion `left == right` failed: event param "&event="
  left: 0
 right: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 77 filtered out; finished in 1.03s
## GREEN (arm restored)
test v1::requests::announce::tests::announce_request::it_should_read_an_empty_event_value_and_the_word_empty_as_the_empty_event ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 97 filtered out; finished in 0.00s
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_treat_an_empty_event_value_and_the_word_empty_as_an_announce_without_the_event_key ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 77 filtered out; finished in 3.03s
```

#### Conclusion

Both tests fail without the arm and pass with it. The parser test fails on the `InvalidParam` of the empty value. The contract test fails on the stored peers: a refusal is an HTTP 200 as well, so the status check passes and `peers.len() == 1` is what fails (`left: 0`, `right: 1`).

## Failures and Follow-up

None.
