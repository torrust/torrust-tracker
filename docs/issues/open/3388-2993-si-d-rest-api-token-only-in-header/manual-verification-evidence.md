---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md
last-updated-utc: "2026-12-31 09:48"
---

# Manual Verification Evidence

## Purpose

Record the real verification of issue #3388: the baseline before the change, the inventory of task T1
and, after the change, the scenarios M1 to M5 of the specification.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29, the times are in each section.
- Artifact under test for V0: `develop` at `1ba5743bb` (the merge of the specification pull request),
  with no change in the working tree.
- Operating system / environment: Linux 7.0.0-56-generic, `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  `cargo 1.100.1`, binary `./target/debug/torrust-tracker` built with `cargo build -p torrust-tracker`.
- Prerequisites and setup performed: the configuration is a copy of
  `share/default/config/tracker.development.sqlite3.toml` with one line changed, so the request lines
  of M5 are logged:

```diff
-trace_filter = "info"
+trace_filter = "debug"
```

The tracker is started from the repository root with
`TORRUST_TRACKER_CONFIG_TOML_PATH=<copy> ./target/debug/torrust-tracker` and stopped with `SIGINT`.
The token is the development token `MyAccessToken` of that file.

## Token Inventory (T1)

<!-- cspell:ignore eter -->

Commands, run on 2026-12-29 on `develop` `1ba5743bb`:

```sh
git grep -n "token=" -- . ':!docs/issues' ':!docs/pr-reviews'
git grep -n -i -E "get param|query param(eter)?|in the query|as a query|query string" -- . ':!docs/issues' ':!docs/pr-reviews' | grep -i -E "token|auth"
```

The first gives 41 lines in 14 files, the same counts as the specification. The line numbers below
are those of that commit.

Decisions: **move** (send the token in the header), **rewrite** (the text or the test changes because
the server now refuses the query form), **keep** (with the reason).

### Lines that contain `token=`

| File | Lines | Decision |
| --- | --- | --- |
| `.claude/skills/handle-secrets/SKILL.md` | 79 | Keep: the log masking; the parameter still reaches the log |
| `.claude/skills/handle-secrets/SKILL.md` | 83 | Rewrite: the server refuses `?token=` |
| `.claude/skills/use-rest-api/SKILL.md` | 42 | Rewrite: the server refuses `?token=` |
| `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md` | 36 | Keep: `cancellation_token=` is not the admin token |
| `docs/containers.md` | 568 | Rewrite: the server refuses `?token=` (D4) |
| `packages/axum-health-check-api-server/tests/request_logging.rs` | 21, 32 | Keep: test of the log masking |
| `packages/axum-rest-api-server/src/lib.rs` | 89 | Rewrite: the server refuses `?token=` |
| `packages/axum-rest-api-server/src/routes.rs` | 245, 262, 311, 335 | Move to the header |
| `packages/axum-rest-api-server/src/v1/middlewares/auth.rs` | 22 | Rewrite: the module documentation |
| `packages/axum-rest-api-server/src/v1/middlewares/auth.rs` | 268, 269 | Rewrite: the query form becomes a refusal case |
| `packages/axum-rest-api-server/src/v1/middlewares/auth.rs` | 270, 291, 292, 293, 323, 349, 390 | Rewrite or keep as refusal cases, following D1 and D2 |
| `packages/axum-rest-api-server/tests/request_logging.rs` | 4, 30, 32, 61 | Keep: test of the log masking |
| `packages/axum-rest-api-server/tests/server/v1/contract/authentication.rs` | 216, 225 | Rewrite: the server refuses a request whose only credential is `?token=` |
| `packages/axum-server/src/request_log.rs` | 5 | Rewrite: the comment says an old client sends it |
| `packages/axum-server/src/request_log.rs` | 165, 166, 168, 171, 172, 175, 257, 270 | Keep: tests of the log masking |
| `packages/rest-api-client/src/v1/client.rs` | 687, 720 | Keep: tests that the client strips the URL from an error |
| `src/lib.rs` | 288 | Rewrite: the server refuses `?token=` |
| `tests/http_health_check.rs` | 203 | Keep: test that the health check does not echo a query secret |

### Lines that speak of the query form without `token=`

| File | Lines | Decision |
| --- | --- | --- |
| `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md` | 62 | Rewrite: the amendment of D3 |
| `packages/axum-rest-api-server/src/v1/middlewares/auth.rs` | 6, 9, 18, 44, 47, 63, 114 | Rewrite: one way to provide the token; `QueryParams` is removed |
| `packages/axum-rest-api-server/tests/request_logging.rs` | 3 | Rewrite: the comment says an old client sends it |
| `packages/axum-rest-api-server/tests/server/v1/contract/authentication.rs` | 301 | Keep: D2, the parameter is ignored when the header is valid |
| `packages/rest-api-client/src/v1/client.rs` | 54, 368, 688, 718 | Keep: the client's URL stripping, and that the client never puts the token in the query |

## Verification Processes

### V0 - Baseline: the server accepts the query form (M1 before the change)

- Goal: record what `develop` does before the change.
- Initial state: tracker started at 13:26:21 UTC; the health check on `127.0.0.1:1313` answered.
- Status: `DONE`

#### Steps Performed

1. `curl -si "http://127.0.0.1:1212/api/v1/stats?token=MyAccessToken"` (13:26:21.594 UTC)
2. `curl -si -H "Authorization: Bearer MyAccessToken" http://127.0.0.1:1212/api/v1/stats` (13:26:21.602 UTC)
3. `SIGINT` to the tracker; it exited with code 0.

#### Observed Result

Step 1 answered `HTTP/1.1 200 OK`, `content-type: application/json`, with the statistics
(`{"torrents":0,"seeders":0,"completed":0,...}`). Step 2 answered `200` with the same statistics.

The request lines of the tracker log:

```text
{"timestamp":"2026-12-29T13:26:21.599360Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats?token=***","request_id":"03db38a1-543c-4bda-957d-0a6402c3858c"}
{"timestamp":"2026-12-29T13:26:21.606727Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats","request_id":"de56ba2f-c278-46fa-9cee-6a04e762bf32"}
```

`grep -c MyAccessToken` on the whole log printed `0`.

#### Conclusion

`develop` serves a request whose only credential is `?token=`. The log masks the value.

### V1 to V5 - The changed tracker (M1 to M5)

- Goal: show what a running tracker does after the change.
- Artifact under test: `develop` `7b94e011a` plus the commit `feat(axum-rest-api-server)!: [#3388]
  accept the admin token only in the Authorization header` and the commits after it on the
  implementation branch. Same toolchain and configuration as V0.
- Initial state: tracker started at 14:42:09 UTC on 2026-12-30; the health check answered.
- Status: `DONE`

#### Steps Performed

1. M1 (14:42:10.408 UTC): `curl -si "http://127.0.0.1:1212/api/v1/stats?token=MyAccessToken"`
2. M2 (14:42:10.416 UTC): `curl -si -H "Authorization: Bearer MyAccessToken" http://127.0.0.1:1212/api/v1/stats`
3. M3 (14:42:10.423 UTC): `curl -si -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/stats?token=anything"`
4. M4 (14:42:10.431 UTC): `curl -si "http://127.0.0.1:1212/api/v1/stats?token=wrong"`
5. `diff` of the replies of M1 and M4 without their `date` and `x-request-id` headers.
6. `curl -s http://127.0.0.1:1212/api/v1/stats` (no credentials).
7. `curl -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/metrics?format=prometheus"`
   (the request the Prometheus example of `docs/containers.md` makes).
8. `SIGINT`; the tracker exited with code 0. Then M5, on its log.

#### Observed Result

M1 (V1):

```text
HTTP/1.1 500 Internal Server Error
content-type: text/plain; charset=utf-8
vary: accept-encoding
x-request-id: aec2c01b-abbc-42c7-944b-a0fc442115cf
content-length: 141
date: Wed, 30 Dec 2026 14:42:10 GMT

Unhandled rejection: Err { reason: "unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>" }
```

M4 (V4):

```text
HTTP/1.1 500 Internal Server Error
content-type: text/plain; charset=utf-8
vary: accept-encoding
x-request-id: 9fba0fed-90bb-4c38-9bda-02ee84c591e5
content-length: 141
date: Wed, 30 Dec 2026 14:42:10 GMT

Unhandled rejection: Err { reason: "unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>" }
```

The `diff` of step 5 printed nothing. M2 (V2) and M3 (V3) answered `HTTP/1.1 200 OK`. Step 6 answered
`Unhandled rejection: Err { reason: "unauthorized: send the header Authorization: Bearer <token>" }`.
Step 7 answered `200`, `text/plain; charset=utf-8`.

M5 (V5), the request lines of the log:

```text
{"timestamp":"2026-12-30T14:42:10.413283Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats?token=***","request_id":"aec2c01b-abbc-42c7-944b-a0fc442115cf"}
{"timestamp":"2026-12-30T14:42:10.420335Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats","request_id":"7a010ca8-d5be-481a-a738-12482248d6bf"}
{"timestamp":"2026-12-30T14:42:10.428488Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats?token=***","request_id":"e98823ef-3efd-4c69-9b1b-51f12d10aca6"}
{"timestamp":"2026-12-30T14:42:10.434578Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats?token=***","request_id":"9fba0fed-90bb-4c38-9bda-02ee84c591e5"}
{"timestamp":"2026-12-30T14:42:10.443758Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/stats","request_id":"b3357adb-2ce9-475b-adb3-b5df880ffae8"}
{"timestamp":"2026-12-30T14:42:10.447139Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"0.0.0.0:1212","service_binding":"http://0.0.0.0:1212/","method":"GET","uri":"/api/v1/metrics?format=prometheus","request_id":"dc7623bf-8b59-4305-8db1-3b8b39a1c5f3"}
```

`grep -c MyAccessToken` on the whole log printed `0`, and no line held `token=anything` or
`token=wrong`.

#### Conclusion

A request whose only credential is `?token=` is refused with the text of decision D1, the same for a
configured token and a wrong one. The header is served, with or without the parameter. The log masks
the value.

### V6 - A token made with the new README recipe

- Goal: a token of 32 random bytes (D5) works in the header and in the environment override, although
  its base64 form can hold `+`, `/` and `=`.
- Status: `DONE`

#### Steps Performed

1. `T=$(gpg --armor --gen-random 1 32)` (14:42:10.465 UTC); its length was 44 characters. The value
   was not printed.
2. Started the tracker with `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN` set to
   it.
3. `curl` to `/api/v1/stats` with the new token in the header, then with `MyAccessToken`.

#### Observed Result

```text
new token in header: 200
old token: 500
```

`grep -c -F` for the new token in the tracker log printed `0`.

#### Conclusion

The new recipe gives a working token.

## Tests

### Test-design review (T2 and T4)

Prose-first Arrange, Act and Assert for the new unit test
`it_should_refuse_the_token_query_parameter_when_the_request_has_no_authorization_header`:

- Arrange: a request with no `Authorization` header whose query has a parameter named `token`, with
  any value. The one difference from a served request is visible in the case: no header, and the URI.
- Act: the request crosses the authentication middleware.
- Assert: a `500` with the D1 text, and the handler did not run.

The code says each of the three without comments (`request(None, uri)`, `send(request)`, one
`assert_eq!` on the whole observable result), so no prose stays in the test. The server test
`it_should_not_authenticate_requests_when_a_configured_token_is_only_provided_as_a_query_param` has
the same shape on a started server, and also checks the `ERROR` event with the request id.

### Red, then green

With the tests written and the middleware unchanged, 7 of 35 middleware tests failed: the six cases of
the query form and the served case with a duplicated parameter. After the change all passed. The case
`a_percent_encoded_name` was added next and failed against a comparison of the raw name, then passed
when the names were decoded as the request log decodes them.

### Mutations

Each one was applied to the working tree, compiled, run with
`cargo test -p torrust-tracker-axum-rest-api-server --lib middlewares::auth`, and restored.

| Clause | Mutation | Tests that failed |
| --- | --- | --- |
| Only a parameter named `token` counts | Match any name that contains `token` | `a_parameter_whose_name_only_contains_token` |
| A valid header is served whatever the query holds (D2) | Refuse the query form also with a valid header | the three served cases with a `token` parameter |
| A token in the query never authenticates | Authenticate a configured token taken from the query | `a_configured_token`, `between_other_parameters`, `a_percent_encoded_name`, `a_duplicated_parameter` |

### Tests removed or merged

| Removed | What covers it now |
| --- | --- |
| Unit: the cases `the_token_in_the_query` and `the_token_in_the_query_at_any_position` (served) | The refusal cases `a_configured_token` and `between_other_parameters` |
| Unit: the cases `an_invalid_token_in_the_query` and `an_empty_token_in_the_query` | The refusal cases `a_token_that_is_not_configured` and `an_empty_value` |
| Unit: `it_should_reject_a_duplicated_token_query_parameter_before_authenticating` (`400`) | The refusal case `a_duplicated_parameter` and the served case `a_valid_header_and_a_duplicated_query_token`: the duplicate is no longer a `400` |
| Server: the four tests of `given_that_the_token_is_only_provided_in_the_query_param` (served, empty, invalid, at any position) | One test there that a configured token in the query is refused; the other variants are the unit cases above |

## Automatic Checks

Run on 2026-12-30 on the implementation branch.

- `./contrib/dev-tools/git/hooks/pre-push.sh`: all 6 steps passed (nightly format, check and
  documentation builds, packaging, and all tests).
- The pre-commit hook, which runs `linter all` and the documentation tests, passed on every commit.

Run again on 2026-12-31, after the fixes of the review of that day:

- `./contrib/dev-tools/git/hooks/pre-push.sh`: all 6 steps passed (2m 6s; the run ended at
  09:47 UTC).
- `cargo test -p torrust-tracker-axum-rest-api-server --test request_logging`: 1 passed. Its log
  lines show `200 OK` for `GET /api/v1/stats?token=***` with the header, `409 Conflict` for
  `DELETE /api/v1/key/***?token=***` with the header (the key does not exist; the handler answers),
  and `500 Internal Server Error` for `GET /api/v1/torrents?token=***` without the header.

## Token Inventory After the Change (AC6)

`git grep -n "token="` outside `docs/issues/` and `docs/pr-reviews/` now gives 40 lines (counted again on 2026-12-31 after the review fixes; it gave 39 on 2026-12-30 after the second rebase on `develop`, and the request log test of the REST API has one more request with the parameter since review-finding:pr-3445-f4):

| Lines | Kind |
| --- | --- |
| `handle-secrets` skill (84), `use-rest-api` skill (40), `docs/containers.md` (631), `docs/security/operator-guide.md` (117), `packages/axum-rest-api-server/src/lib.rs` (89), `src/lib.rs` (288), `auth.rs` (14) | Text that says the server refuses the query form |
| `auth.rs` (289, 319, 345, 363, 364, 365, 367, 369, 392) | Tests of the refusal |
| `auth.rs` (266, 267, 268) | Tests that a valid header is served and the parameter ignored (D2) |
| `handle-secrets` skill (79), the two `request_logging.rs`, `request_log.rs`, `tests/http_health_check.rs` (203) | The log masking |
| `packages/rest-api-client/src/v1/client.rs` (692, 725) | The client's URL stripping |
| `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md` (36) | Not the admin token (`cancellation_token=`) |

## Failures and Follow-up

None. Two things the inventory of T1 did not have:

- The server tests of the query form build the parameter from the constant `TOKEN_PARAM_NAME`, so a
  search for `token=` found only the two lines of one of the four tests.
- `docs/security/operator-guide.md` reached `develop` after the specification and said the token is
  also accepted in the URL. It is rewritten in this change.
