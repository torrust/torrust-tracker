---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3116-2993-si-c-health-check-failure-and-drain-evidence/ISSUE.md
last-updated-utc: "2026-12-02 10:57"
---

# Manual Verification Evidence

## Purpose

Record the real verification of SI-C (#3116): the manual run M1 of the health-check answer during shutdown, the contract tests that close the waived case M2, and the validation of the new executable-boundary test (green runs and mutation runs).

## Environment and Prerequisites

- Date and time (UTC): 2026-12-01, 20:11 to 20:20.
- Artifact under test: the tracker binary built by `cargo build --bin torrust-tracker` from the branch at the commit `test(torrust-tracker): [#3116] answer 503 shutting down on the health check while the tracker drains`. `git diff --quiet HEAD -- src` exited 0 before the build, so `src/` held no mutation.
- Operating system / environment: Linux 7.0.0-44-generic; stable Rust toolchain, `rustc 1.100.0` and `cargo 1.100.0`.
- Prerequisites and setup performed: the default development configuration `share/default/config/tracker.development.sqlite3.toml` copied with only its SQLite `path` changed to a temporary folder, so the run touches no repository storage. All default ports (1313, 7070, 7171, 1212, 6868, 6969) were free (checked with `ss`). No special privileges.

## Verification Processes

### V1 - Health check during shutdown (scenario M1, SI-B M6b case 2)

- Goal: on the real binary, `GET /health_check` answers `200` before the signal and `503` with `shutting down` while the tracker drains.
- Initial state: tracker started with the copied configuration, no connection open.
- Status: `DONE`

#### Steps Performed

Each step ran on its own, after the previous one finished.

1. Started `target/debug/torrust-tracker --config-toml-path <copied configuration>` in the background (20:12:12.180) and called `curl -si http://127.0.0.1:1313/health_check` (20:12:12.412).
2. In one command: opened a connection to the HTTP tracker (`exec 3<>/dev/tcp/127.0.0.1/7070`), sent a partial request header (`printf 'GET /health_check HTTP/1.1\r\nHost: tracker\r\n' >&3`), sent `SIGTERM` to the tracker PID, then polled `curl` on the health check every 100 ms for at most 3 s until the first answer that is not `200`, and closed the connection (`exec 3>&-`).
3. Waited for the process to exit (`kill -0` loop) and read the tracker log.

#### Observed Result

Before the signal (step 1):

```text
HTTP/1.1 200 OK
content-type: application/json
{"status":"Ok","message":"","details":[ ... five services, each "result":{"Ok":...} ... ]}
```

Step 2, with the time of each action:

```text
held connection opened 20:12:16.945
SIGTERM sent 20:12:16.948
poll 20:12:16.957 -> 503
held connection closed 20:12:16.959

HTTP/1.1 503 Service Unavailable
content-type: application/json
{"status":"Error","message":"shutting down","details":[]}
```

Step 3: the process had exited by 20:12:20.976. The tracker log shows, in order (JSON log lines shortened):

```text
20:12:16.946128Z INFO  torrust_tracker  Torrust tracker shutting down (SIGTERM) ...
20:12:16.946264Z INFO  ... All connections closed, shutting down server in address 0.0.0.0:1212
20:12:16.946231Z INFO  ... All connections closed, shutting down server in address 0.0.0.0:7171
20:12:16.953518Z ERROR HEALTH CHECK API  response  status_code "503 Service Unavailable"
20:12:17.946748Z INFO  ... All connections closed, shutting down server in address 0.0.0.0:7070
20:12:17.946923Z INFO  ... All connections closed, shutting down server in address 127.0.0.1:1313
20:12:17.946977Z INFO  torrust_tracker  Torrust tracker successfully shutdown.
```

#### Conclusion

Met. The health check answered `200` before the signal, and `503` with `{"status":"Error","message":"shutting down","details":[]}` and no service details after it. The first poll, 9 ms after the signal, already answered `503`. The health-check API (`127.0.0.1:1313`) logged its stop at 20:12:17.946923, about one second after the HTTP tracker on `0.0.0.0:7171` (20:12:16.946) and 0.2 ms after the one on `0.0.0.0:7070` (20:12:17.946748), so it was not stopped before the other components; the log does not show the exact stop order inside that millisecond. The log reports `successfully shutdown`; I did not capture the exit code, because the tracker ran as a background job of the shell.

Observation, no action taken: the `503` during the drain is logged at `ERROR` level by the health-check API's request logging (two lines per answer). That is outside this issue's scope.

### V2 - Failed probe on registered services (scenario M2, SI-B M6b case 1, waived)

- Goal: show that the four contract tests cited in place of a manual run pass.
- Initial state: clean checkout of the branch.
- Status: `DONE`

#### Steps Performed

1. `cargo test -p torrust-tracker-axum-health-check-api-server --test integration -- it_should_return_error_when_the_registered` (20:12:25 to 20:12:51, stable Rust toolchain).

#### Observed Result

```text
test server::contract::udp::it_should_return_error_when_the_registered_udp_service_answers_the_check_with_junk ... ok
test server::contract::api::it_should_return_error_when_the_registered_api_service_refuses_the_check ... ok
test server::contract::http::it_should_return_error_when_the_registered_http_service_refuses_the_check ... ok
test server::contract::udp::it_should_return_error_when_the_registered_udp_service_never_answers_the_check ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 3.01s
```

#### Conclusion

Met. The four tests of decision D1 pass; they assert status `200`, the message `health check failed` and the exact per-service ADR text.

### V3 - The new drain test: green runs and mutation runs (T1, AC2)

- Goal: show that `it_should_answer_503_shutting_down_on_the_health_check_while_the_tracker_drains` passes on the real code and fails for the two mutations of AC2.
- Initial state: the test as committed; `src/app.rs` copied aside before each mutation and restored after it (`git status --short` showed only the test file between runs).
- Status: `DONE`

#### Steps Performed

All with `cargo test -q --test lifecycle-shutdown-policy it_should_answer_503` (stable Rust toolchain).

1. Green on the unmodified code, once, then ten times in a loop. These runs, and the mutation runs below, were first made with a 3 s poll deadline in the test. The independent task review found that 3 s is longer than the 2 s HTTP drain budget the test configures, against what the helper's comment said. The deadline was lowered to 1.5 s, a 2 s timeout was added to the read of the response body, and steps 1 to 5 were repeated on the test as committed; the results below are those repeats.
2. Mutation A: removed the call `app_container.readiness.mark_not_ready();` from `begin_shutdown` in `src/app.rs` and kept the variable used (`let _ = &app_container.readiness;`). The first attempt, which deleted the line without keeping the variable used, did not compile (`unused variable: app_container`); that run is not evidence and was redone.
3. Mutation B: changed `job_manager.reserve_stop_last("health_check_api")` to `job_manager.reserve("health_check_api")` in `src/app.rs`.
4. Mutation C (the swap the spec says stays green): `job_manager.cancel();` before `app_container.readiness.mark_not_ready();`, three runs.
5. Restored `src/app.rs` after each mutation, and ran the whole file once more on the restored code.

Round 2 repeat (CodeRabbit finding on pull request 3129): the test now sends a second request to the health check, on a new connection, before releasing the held connection, so that a listener which stops early cannot pass when the first `503` lands in the short gap between the not-ready mark and the cancellation. The gap itself cannot be forced from outside; the repeat shows that the test as changed is still green on the real code and red for the mutations. Results of the repeat: unmodified 10 of 10 green and the whole file 36 passed; mutation A 3 of 3 failed with the same deadline message; mutation B 3 of 3 failed with the same refused connection on the first poll (so the second request was not what failed it); the swap C 3 of 3 green.

Round 3 repeat (CodeRabbit follow-up on pull request 3129, which said the second request narrows the timing gap without closing it and that its 1 s timeout was not tied to the drain budget): one absolute deadline, 1.5 s after the signal and below the 2 s HTTP drain, now bounds the polling, the body read and the second request, and the second request waits 300 ms first, so a cancellation still unobserved after 300 ms is very unlikely. This bounds the gap; it does not prove it away from outside, and the stop order is asserted deterministically in process by the stop-order test in `src/app.rs`. Results of the repeat on the test as committed: unmodified 10 of 10 green and the whole file 36 passed; mutation A 3 of 3 failed; mutation B 3 of 3 failed; the swap C 3 of 3 green.

Round 4 repeat (CodeRabbit finding on pull request 3129: the 300 ms pause ran after the body read and could push the second request past the deadline): the pause is now measured from the signal (`sleep_until` 300 ms after it), so it never uses the time the second request needs. Results of the repeat on the test as committed: unmodified 10 of 10 green and the whole file 36 passed; mutation A 3 of 3 failed; mutation B 3 of 3 failed; the swap C 3 of 3 green.

Round 5 repeat (da2ce7's review of pull request 3129: one deadline for all three awaits halves the margin of the body read and the second request, since only the poll needs a deadline below the drain): the poll keeps its deadline 1.5 s after the signal, so that mutation A fails while the API still answers; the body read and the second request now use a second deadline 1.8 s after the signal, still below the 2 s drain. The wording about the settle pause was softened from "cannot pass by chance" to "very unlikely", because a pass under the `reserve` mutation is possible if the shutdown task of the API stays unscheduled for about 300 ms. Results of the repeat on the test as committed: unmodified 10 of 10 green and the whole file 36 passed; mutation A 3 of 3 failed; mutation B 3 of 3 failed; the swap C 3 of 3 green.

#### Observed Result

```text
1. unmodified: test result: ok. 1 passed (10 of 10 runs); whole file: ok. 36 passed; 0 failed
2. mutation A: test result: FAILED. 0 passed; 1 failed
     panicked at tests/lifecycle/shutdown_policy.rs:100:10: the health-check API should answer
     something other than 200 before the deadline: Elapsed(())
3. mutation B: test result: FAILED. 0 passed; 1 failed
     panicked at tests/lifecycle/shutdown_policy.rs:101:10: the health-check API should keep answering
     while the tracker drains: reqwest::Error { ... ConnectionRefused ... }
4. mutation C: test result: ok. 1 passed (3 of 3 runs)
```

#### Conclusion

Met. The test is green on the real code and red for both mutations of AC2, for the reason it exists: without the not-ready mark, or without the stop-last reservation, the health-check API stops serving while the tracker drains. Mutation A fails as the specification predicted (the API keeps answering `200` until the 1.5 s poll deadline). In the first runs, with a 3 s deadline, it failed with a refused connection instead, because the API answered `200` and went away at the end of the 2 s drain, before that deadline; the cause was the test's deadline, not the specification, and the deadline was lowered below the drain budget. Mutation B fails because the health-check API stops with the other components, so the poll gets a refused connection. Mutation C stays green, as the specification says; the order it changes is guarded in process by `it_should_mark_the_application_not_ready_before_any_component_observes_its_cancellation`.

Design review of the test (prose-first Arrange-Act-Assert), done before the commit and approved by the maintainer: Arrange is "a tracker that drains because a partial request is held open on the HTTP tracker"; Act is "signal it and ask the health check until the first answer that is not `200`"; Assert is "that answer is `503`, JSON, status `Error`, message `shutting down`". The one causal difference is the held request; the fixture adds no type; the single helper (`first_health_check_answer_that_is_not_ok`) hides only the polling mechanics.

## Failures and Follow-up

- The first form of mutation A did not compile and was redone (V3, step 2).
- The task review found the 3 s poll deadline longer than the 2 s drain budget; the deadline was lowered and V3 repeated (V3, step 1).
- No scenario failed. The exit code of the tracker in V1 was not captured; the log line `successfully shutdown` is the evidence of a clean stop.
