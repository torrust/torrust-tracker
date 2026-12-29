---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md
last-updated-utc: "2026-12-29 13:26"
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

## Failures and Follow-up

None so far.
