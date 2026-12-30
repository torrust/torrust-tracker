---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 2993
spec-path: docs/issues/open/2993-secrets-and-client-error-text/EPIC.md
epic-owner: null
last-updated-utc: "2026-12-30 14:39"
semantic-links:
  skill-links:
    - create-issue
    - handle-secrets
    - handle-errors-in-code
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/handle-secrets/SKILL.md
    - .claude/skills/handle-errors-in-code/SKILL.md
    - docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md
    - docs/adrs/20261118045443_errors_do_not_record_source_locations.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/issues/closed/2912-remove-source-locations-from-errors/EPIC.md
    - docs/issues/closed/2916-2912-si-4-tracker-core/ISSUE.md
    - docs/issues/closed/384-2912-si-7-strip-location-from-errors-sent-to-clients/ISSUE.md
---

<!-- skill-link: create-issue -->

# EPIC #2993 - Keep secrets out of errors, logs and client replies, and make client error text safe

Related to EPIC #2912 (Remove source locations from errors), but not a sub-issue of it. See "Relation to EPIC #2912".

## Goal

1. No secret (a peer authentication key, a REST API admin token, a database credential) is held by an error value, printed by an error message, or written to a log line or other output.
2. Text sent to a client of the HTTP tracker, the UDP tracker or the REST API is friendly and relevant, and gives an attacker nothing about the implementation (database driver text, nested internal error names, server timing values).

## Why This Is Needed

The review of the SI-4 pull request of EPIC #2912 (#2916) found that `authentication::key::Error::UnableToReadKey` keeps the peer key and prints it, against rule 3 of the errors ADR. The maintainer decided on 2026-11-22 that this is three separate problems:

1. Removing source locations from errors. This is EPIC #2912 and stays its only scope.
2. Not leaking secrets in logs, output and error text. This EPIC, sub-issue SI-A.
3. Client-facing errors that are friendly and relevant without exposing information an attacker can use. This EPIC, sub-issue SI-B.

The two problems differ in kind. SI-A is a bug class with concrete, listed cases. SI-B is a design question (what a client may be told) that needs an ADR before code.

## Inventory (verified against the tree at `develop` commit `bcca9764c`, 2026-11-22)

SI-4 of EPIC #2912 (#2916, pull request #2991) merged into `develop` on 2026-11-22 as `4fa49ec9c`, after this inventory was made. It removed the source locations from the tracker-core errors and nothing else that matters here: a re-run on a build that includes it (evidence file, section V9) shows the same replies without the location suffix, the key still echoed, and the MySQL duplicate-key reply still holding the key. The `tracker-core` line numbers below were refreshed against the tree that includes SI-4; the quoted reply texts in "Verified by running experiments" are from the run before it and still show locations.

Rechecked on 2026-11-23 against `develop` commit `6bc417424`, before the first sub-issue started: no item is fixed, and every line number still holds unless the row says otherwise. The recheck corrected the REST client description (A6), the A2 and A9 rows, two rows of section B, and added the cases the first inventory missed (marked "recheck" in the rows). A line number in a row points at the `#[error]` attribute where there is one; the variant is on the next line.

Paths are relative to the repository root. Every item was read in the code, and the leaks were reproduced on a running tracker (see "Verified by running experiments"). The one thing not checked is how a source location prints in a release build; the debug build prints the workspace-relative path (`packages/tracker-core/src/authentication/service.rs:98:27`), and that is EPIC #2912's concern.

### A. Secrets held by errors or written to output

| ID | Location | What leaks | Seen by |
| --- | --- | --- | --- |
| A1 | `packages/tracker-core/src/authentication/key/mod.rs:176` (`UnableToReadKey { key: Box<Key> }`, built in `authentication/service.rs:96`) | the full 32-character peer key, kept and printed (`Failed to read key: {key}`) | the HTTP client that sent the key |
| A2 | `packages/tracker-core/src/error.rs:124` (`PeerKeyError::InvalidKey { key: String }`, built in `authentication/handler.rs:103`, `:118`) and `packages/rest-api-protocol/src/v1/context/auth_key/resources/auth_key.rs:31` (`InvalidKey { key, reason }`, Display `invalid key: "{key}"`) | the key an administrator uploaded, echoed back | the REST API administrator; REST handlers `auth_key/handlers.rs:39-46`, `invalid_auth_key_response` (`packages/axum-rest-api-server/src/v1/context/auth_key/responses.rs:53-55`) and, for a malformed key on delete, `invalid_auth_key_param_response` (`packages/axum-rest-api-server/src/v1/responses.rs:60-62`, `Invalid auth key id param "<key>"`). Recheck: a third site builds `InvalidKey { key }` in `packages/rest-api-runtime-adapter/src/v1/adapters/auth_key.rs:54-57` (delete) and copies it at `:79-82` |
| A3 | `packages/axum-http-server/src/v1/routes.rs:82-104` (`TraceLayer`, `DefaultMakeSpan` at INFO plus `on_request` with `%uri`) | the peer key in `/announce/<key>` and `/scrape/<key>`, plus the whole query string, in the request event and in the span of every event inside it | server log reader |
| A4 | `packages/axum-rest-api-server/src/routes.rs:76-98` (same pattern; the auth middleware is inside the trace layer, so wrong tokens are logged too) | the admin token in `?token=<token>` and the key in `/api/v1/key/<key>` | server log reader |
| A5 | `packages/tracker-core/src/authentication/key/mod.rs:111`, `:118` (`tracing::debug!("Generated key: {}...")`) | a newly generated peer key, in clear, at DEBUG | server log reader |
| A6 | `packages/rest-api-client/src/v1/client.rs:30` (`TransportError(reqwest::Error)`) and `:369-370` (token added to the query string of GET requests); `without_url` is never called. Recheck: `DeserializationError(reqwest::Error)` (`:44`) and the body reads mapped to `TransportError` (`:205`, `:215`) wrap reqwest errors too, and `delete_auth_key` (`:277`) puts the peer key in the URL path | reqwest prints the URL, so a transport error on a GET contains `?token=<token>`, and one on a key delete contains the peer key | users of the client library and console tools |
| A7 | `packages/tracker-core/src/authentication/key/peer_key.rs:127-128`, `:46-47`, `:71-75` (`Key` and `PeerKey` derive `Debug`, `Display`, `Serialize`) | the peer key prints in clear wherever the value is formatted | any log or error that formats a `Key` |
| A8 | `packages/axum-rest-api-server/src/v1/middlewares/auth.rs:62-65` (`QueryParams { token: Option<String> }` derives `Debug`); `packages/rest-api-client/src/connection_info.rs:7-9` (`api_token: Option<String>`) | plain `String` tokens; no log of them was found | none today; a latent risk |
| A9 | `docs/containers.md` (`?token=` at lines 562, 650 and 719; the `mysql://` `path` at 532 and its DSN percent-encoding advice at 535-537). Recheck: `?token=` is also taught by the skills `use-rest-api` (`SKILL.md:43`), `manual-http-download-completion-e2e` (`:34`, `:66`, `:290`) and `manual-udp-download-completion-e2e` (`:28`, `:60`), the rustdoc of `src/lib.rs` (`:277`, `:387`), `packages/axum-rest-api-server/src/lib.rs` (`:10`, `:54`, `:59`, `:90`, `:155`), `v1/middlewares/auth.rs:20`, `v1/context/{auth_key,stats,torrent,whitelist}/mod.rs` and `v1/context/torrent/handlers.rs:54`, `:59`, and `contrib/dev-tools/experiments/dual-stack-sockets/README.md:61` | the documentation teaches `?token=` URLs and a `mysql://user:password@host` URL in config and environment | readers; the request log then records the token. The MySQL example (`path = "mysql://db_user:...@mysql:3306/torrust_tracker"`) is also stale: the v3 schema refuses `path` for a network database (`packages/configuration/src/v3_0_0/database.rs:203-204`) |
| A10 | `packages/configuration/src/v3_0_0/mod.rs:409` (`figment.extract()`), wrapped by `Error::ConfigError` (`packages/configuration/src/lib.rs:334` since SI-5 of EPIC #2912 merged) | a configuration error prints the offending value, so a numeric database password or access token is printed (details below) | the operator: stderr and the server log |
| A11 | `packages/tracker-core/src/databases/error.rs:92-116` (`From<(SqlxError, Driver)>` keeps the `sqlx` text) | a database server message names the database user and the client address (details below). Not a secret; owned by SI-B | the operator today; a client wherever driver text is forwarded |
| A12 | `packages/tracker-core/src/databases/error.rs:92-116` (the `sqlx` source is kept and printed), reached from `packages/tracker-core/src/databases/driver/mysql/auth_key_store.rs` | a database server message can contain a secret: adding a peer key that already exists makes MySQL answer `Duplicate entry '<peer key>' for key 'keys.key'`, and the error keeps and prints it. PostgreSQL (`duplicate key value violates unique constraint "keys_key_key"`) and SQLite (`UNIQUE constraint failed: keys.key`) do not print the value | the REST administrator (500 reply). Before SI-4 of EPIC #2912 also the server log at DEBUG, through the `torrust_located_error` event; that line is gone since SI-4 |

Checked and found safe, so that the spec does not redo it:

- Config tokens (`AccessTokens`) and the v3 database password are `SecretString`; `Debug` and the startup configuration log (`src/bootstrap/app.rs:66`, `to_redacted_json`) redact them. `Serialize` redacts them too (`serialize_with`).
- No `databases::error::Error` variant has a URL, DSN or password field; the connection URL goes only to `from_str`.
- No event payload, metric label or health-check output carries a key, token or credential.
- The `Authorization: Bearer` header is not logged (`include_headers` is off).
- The health-check API server has the same `TraceLayer` and logs `%uri` (`packages/axum-health-check-api-server/src/server.rs:151-167`), but its routes (`/`, `/health_check`) carry no secret. SI-A gives it the same redaction function so that the three servers behave alike.
- No `#[instrument]` takes a key, token or database URL without skipping it.

Verified by running experiments (2026-11-22, a debug build of the tracker; MySQL 8.0 and PostgreSQL 16 in local containers). The commands, configuration files and output are in [`manual-verification-evidence.md`](manual-verification-evidence.md):

- A1, A3 and A4 were reproduced on a running tracker (A2 and A5 in the next item, A10 and A11 below, A12 in section V8 of the evidence file). A6, A7 and A8 were confirmed by reading the code, and A9 is documentation. For A1, A3 and A4: the announce failure reason `Tracker authentication error: Failed to read key: <key>, <location>` carried the sent key, and the request log held `uri=/announce/<key>?...` and `uri=/api/v1/stats?token=<wrong token>`. With `Authorization: Bearer`, the admin token did not appear in the log, so the header form is the safe way to call the API today.
- More reproductions on the same build. A2: `POST /api/v1/keys` with a 14-character key returned 400 `Invalid URL: invalid auth key: string "<the key>", Invalid key length. Key must be have 32 chars, <location>`. The text is verbatim, including the grammar slip "must be have" (`packages/tracker-core/src/authentication/key/peer_key.rs:195`); SI-A replaces this message. A5: with `trace_filter = "debug"`, `POST /api/v1/key/3600` wrote `Generated key: <the 32-character key>, valid for: ...` to the log. A4: `DELETE /api/v1/key/<key>` wrote `uri=/api/v1/key/<key>`. A duplicate key returned 500 `Unhandled rejection: Err { reason: "failed to add key: The Sqlite3 query was malformed: error returned from database: (code: 2067) UNIQUE constraint failed: keys.key, <two locations>" }`. The ERROR log lines for a 500 reply hold the status and the request id but not the body, so the server log does not tell an operator why the request failed.
- A6 by reading: `reqwest` appends `for url (<url>)` to its `Display` (`reqwest-0.13.5/src/error.rs:300-302`). The REST client sends the token in the `Authorization: Bearer` header on its POST, DELETE and token-aware GET requests (`packages/rest-api-client/src/v1/client.rs:395-396` and `:476-497`), and on those GET requests it also adds it to the query string (`:369-370`), so the URL of a GET holds the token. `get_request` (`:514-517`) sends no token, and a GET whose caller supplies an `Authorization` header keeps it (`:486-489`). (The first version of this item said the client had no header form; the recheck of 2026-11-23 found that wrong, and it was already wrong at `bcca9764c`.) Its users in the workspace are the REST server tests and the qBittorrent end-to-end tool (`src/console/ci/qbittorrent_e2e/tracker/client.rs`).
- UDP replies, on a public tracker with `listed = true`: a non-whitelisted announce returned `tracker announce error: Tracker core whitelist error: The torrent: <info-hash>, is not whitelisted, <location>`; an announce with a wrong connection id returned `tracker announce error: Connection cookie error: cookie value is expired: <decoded cookie as f64>, expected > 1795353220.6572893`, which gives the client the server clock and the decoded value of the cookie it sent; a 3-byte packet returned `error parsing request: SendableRequestParseError { message: "Couldn't parse action", opt_connection_id: None, opt_transaction_id: None }`, a Rust type name in client text.
- UDP trackers are not started in private mode (`Could not start UDP trackers while in private mode. UDP is not safe for private trackers!`), so the peer key never travels over UDP. SI-3 of EPIC #2387 (decision D9) turns that warning into a startup failure: a private configuration with a UDP tracker will exit with code 2 (the usage-error code, as every configuration error since #2766). The conclusion stays: no private tracker serves UDP. The reproduction does not depend on the warning; its private configuration has no UDP tracker.
- A10, configuration errors echo secret values. `figment` prints the offending value (`Actual::Str` and the integer forms, `figment-0.10.19/src/error.rs:323-345`). Reproduced: `password = 987654321` makes the tracker print `invalid type: found signed int 987654321, expected a string for key "default.core.database.password"`, and `admin = 424242` under `[http_api.access_tokens]` prints the number the same way. A numeric password or token, which TOML reads as an integer, is therefore printed on stderr and in the log. Seen by the operator. Related: `Error::ConfigError` is built by `LocatedError`, so the line also holds a source location (SI-5 of EPIC #2912). SI-5 (#2917, pull request #3001, merged 2026-11-23) removed the location and kept the `figment` message, so the value is still printed; its specification leaves the secret value to SI-A of this EPIC.
- A11, database server messages name the user and the client address. Reproduced with MySQL: `1045 (28000): Access denied for user 'db_user'@'172.17.0.1' (using password: YES)`; with PostgreSQL: `password authentication failed for user "db_user"`. sqlx passes the server message through unchanged (`sqlx-mysql-0.8.6/src/error.rs:44-49`). Today this reaches the operator (stderr and log). It reaches a client only when a runtime database failure is mapped into a client reply (section B), which is why SI-B must not forward driver text. The MySQL case is also labelled `The MySQL query was malformed` because `From<(SqlxError, Driver)>` maps every `Database` error to `InvalidQuery`, so the label is wrong as well.
- The v2 configuration is not reachable at runtime. The tracker loads `v3_0_0::Configuration` only (`src/bootstrap/config.rs:8`); a file with `schema_version = "2.0.0"` is refused with `UnsupportedVersion` (`v3_0_0/mod.rs:413`). (Since the first pull request of issue #2766 the file cited next is deleted and the logging setup is in `src/bootstrap/logging.rs`; the v2 `Logging` types remain in `packages/configuration/src/v2_0_0/logging.rs`.) Only the v2 `Logging` types are still imported (`packages/configuration/src/logging.rs:18`). So the v2 `Database.path` masking issue is dead code, and is out of scope for SI-A.
- `url::ParseError` is safe: its `Display` is a fixed string per variant and never includes the input (`url-2.5.9/src/parser.rs:63-70`), so a malformed database URL does not echo the password.
- `src/console/ci/e2e/runner.rs:80` logs the raw tracker configuration TOML. It is a CI tool, not the tracker binary. Decided on 2026-11-23: out of scope for this EPIC, together with the other CI-tool sites the recheck found (`src/console/ci/compose.rs:111`, `:317` log the `Debug` of a `Command` with its environment; `src/console/ci/e2e/docker.rs:89` logs the `docker run` arguments, including `--env` values; `src/console/ci/e2e/tracker_checker.rs:88` logs the checker configuration; `src/console/ci/qbittorrent_e2e/tracker/config_builder.rs:16-17` holds database URLs with a password). They go to a follow-up issue of their own.
- Recheck: several types that hold a key derive `Debug` (`InMemoryKeyRepository`, `AuthenticationService`, `AddKeyRequest`, `AddKeyForm`, the REST `AuthKey` resource and `AuthKeyError`). No code formats them today. The redacting `Debug` of `Key` (A7) covers the fields typed `Key`; a field typed `String` is not covered and is listed by SI-A.

### B. What each protocol sends a client

HTTP tracker (a bencoded `failure reason`, always HTTP 200; wrapper `packages/http-protocol/src/v1/responses/error.rs:21-25`):

| Error family | Client text (shape) | Source |
| --- | --- | --- |
| authentication | `Tracker authentication error: Failed to read key: <key>[, <location>]`, `Missing authentication key`, `Key has expired` | `packages/http-core/src/services/error_mapping.rs:4-21`, `packages/tracker-core/src/authentication/key/mod.rs:176-185` |
| whitelist | `Tracker whitelist error: The torrent: <info-hash>, is not whitelisted` | `packages/tracker-core/src/error.rs:102` |
| database (announce and scrape) | `Tracker announce error: Database error: <sqlx text>`; on scrape `Tracker scrape error: Database error: <sqlx text>` | `packages/tracker-core/src/error.rs:77`, `:90`; `databases/error.rs` |
| query parse | `Bad request. Cannot parse query params: invalid param <raw param>` and per-parameter texts that echo the client's own values | `packages/http-protocol/src/v1/requests/announce.rs:216-245`, `:346-354`, `query.rs:102` |
| client IP | `Error resolving peer IP: missing or invalid right-most IP in the X-Forwarded-For header, which is mandatory when the tracker runs behind a reverse proxy` | `peer_ip_resolver.rs:112-121` |

UDP tracker (the error packet message is `error.to_string()` of `udp_server::error::Error`, `handlers/error.rs:57-60`):

| Error family | Client text (shape) | Source |
| --- | --- | --- |
| request parse | `error parsing request: {request_parse_error:?}` (Debug of a struct) | `packages/udp-server/src/error.rs:23` |
| connection cookie | `... Connection cookie error: cookie value is expired: <f64>, expected > <f64>` (server timing values) | `packages/udp-core/src/connection_cookie.rs:112-118` |
| whitelist | `tracker announce error: Tracker core whitelist error: The torrent: <info-hash>, is not whitelisted` | `packages/udp-core/src/services/announce.rs:190-204` |
| database | `tracker announce error: Tracker core announce error: Database error: Failed to connect to <driver> database: error communicating with database: <io error>` | `packages/tracker-core/src/databases/error.rs:92-116` |
| internal | `internal server error: {message}` (the location was removed by SI-5 of EPIC #2912, pull request #3001, merged 2026-11-23) | `packages/udp-server/src/error.rs:35` |

REST API (`packages/axum-rest-api-server/src/v1/responses.rs`):

| Error family | Client text (shape) | Status |
| --- | --- | --- |
| any key, whitelist or reload failure | `Unhandled rejection: Err { reason: "failed to add key: <driver error text>" }` (Debug formatting of `ActionStatus`) | 500 |
| missing or wrong admin token | `Unhandled rejection: Err { reason: "unauthorized" }`, `"token not valid"`, `"unknown token provided"` | 500 |
| bad info-hash or key parameter | `Invalid URL: invalid infohash param: string "<value>", expected a 40 character long string`; `Invalid URL: invalid auth key: string "<key>", <reason>` (echoes the supplied key) | 400 |
| feature disabled | `{"status":"err","reason":"private capability is disabled by configuration"}` | 409 |

Database error text. `databases::error::Error` (`packages/tracker-core/src/databases/error.rs`) wraps the `sqlx` error and its `Display` (for example `error returned from database: (code: 2067) UNIQUE constraint failed: keys.key`). `rest-api-runtime-adapter` forwards `e.to_string()` into `AuthKeyError::Database(String)` and `WhitelistError::Database(String)`, which the REST response prints verbatim (`adapters/auth_key.rs:49-84`, `adapters/whitelist.rs:32-46`). Server-side error logs also carry the driver text (`statistics/event/handler.rs:108`, `:129`; `packages/udp-server/src/handlers/error.rs:103-121`), which is appropriate there.

REST rejections raised by axum itself (verified on a running tracker): an unknown path such as `/api/v1/key/abc/extra` returns 404 with an empty body; a malformed JSON body returns 400 with `Failed to parse the request body as JSON: key must be a string at line 1 column 2`, which is serde's text and so a source error from a crate the workspace does not control (ADR rule 4).

The recheck of 2026-11-23 found more client texts that these tables do not list: the scrape query parse texts, the info-hash, peer-id and `ip` parameter texts of the HTTP tracker, the other UDP cookie and parse messages, the UDP negative `left` and scrape texts, the REST key-duration, `torrent not known` and axum default rejections, the 408 timeouts, and the replies of the health-check API. They are listed with their sources in the SI-B specification (section "More client texts found by the recheck"), which owns them.

Event payloads. `packages/udp-server/src/event.rs:114-153` `ErrorKind` holds `.to_string()` of internal errors (including `Database(String)`); no other event type carries an error string.

### C. Documentation on handling secrets (inventory)

| Kind | Artifact | What it covers | Gap |
| --- | --- | --- | --- |
| Skill | `.claude/skills/handle-secrets/SKILL.md` (listed in `.claude/skills/README.md:118`) | `SecretString`, `expose_secret` only at the last boundary, never in logs, `Display` or errors, constant-time compare, redaction tests | configuration secrets only; the peer key and secrets carried in URLs are not named |
| Skill | `.claude/skills/handle-errors-in-code/SKILL.md` | a secret is never echoed or kept in an error; client text is the error's own message | no rule for what client text may say about infrastructure failures |
| ADR | `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md` | use `secrecy` directly; redacted diagnostics; keep manual masking for legacy URLs until migrated | the peer key and request logging are not covered |
| ADR | `docs/adrs/20261118045443_errors_do_not_record_source_locations.md` | rule 3 (a secret is never the offending input) and rule 4 (client text is the workspace error's `Display`) | does not say how much a `Display` may reveal |
| ADR | `docs/adrs/20261007085634_inject_the_udp_connection_cookie_cipher.md` | the cipher key prints as `CookieCipher([REDACTED])` | none |
| ADR | `docs/adrs/20260519000000_define_global_cli_output_contract.md`, section 7 | JSON output must not expose secrets; `mask_secrets()` | CLI output only |
| Security doc | `docs/security/analysis/reports/2026-09-04_rest-api-token-timing.md` | constant-time token comparison; recheck when a new secret-comparison site appears | none |
| Security docs | `SECURITY.md`, `docs/security/README.md`, `vulnerability-remediation.md`, `public-scanner-findings.md` | reporting and triage process | not code guidance |
| User doc | `docs/containers.md` | configuration through environment variables | teaches `?token=` URLs and a clear database URL |
| History | `docs/issues/closed/2079-adopt-secrecy-for-sensitive-configuration/`, `docs/issues/closed/1490-1978-decompose-database-configuration/` | how config secrets were migrated | none |
| Incidental | skills `implement-workflow`, `merge-pull-request`, `triage-github-security-findings`, `check-runner-health`; the skill `commit-changes` (the profiles `committer.agent.md` and `clippy-fixer.agent.md` were removed by issue #2904) | CI, runner and commit-hygiene credentials | not about code secrets |

There is no ADR on peer-key handling, request-log redaction or client-facing error text.

## Scope

### In Scope

SI-A, secrets (a bug class):

- Remove every cluster of A1 to A8, A10 and A12 (A12: a database error must not keep or print a driver message that holds a secret) (a configuration error must not echo a secret value, for example by building the figment error message without the offending value or by rejecting a non-string secret with a fixed message): no error keeps or prints a key or token; request logging of the HTTP tracker, the REST API and the health-check API redacts the key path segment and the `token` query parameter (the maintainer's decision, 2026-11-22); the generated key is not logged in clear; the REST client strips the URL from transport errors; `Key` gets redacting `Debug` and no clear `Display` where a clear value is not needed.
- A rule for the peer key in the `handle-secrets` skill (and an ADR or an update of the secrecy ADR, decided in SI-A), and a fix of the `docs/containers.md` examples and of the skills and rustdoc that teach `?token=` (A9).
- Tests that assert redaction without printing the secret, and a regression test per leak.

SI-B, client error text (a design question):

- An ADR that defines what a client may be told, per protocol and error family (the HTTP tracker, the UDP tracker, the REST API and, decided on 2026-11-23, the health-check API), and what must stay on the server (database driver text, internal error nesting, timing values, echo of client input). The ADR decides the text for database failures; the maintainer chose to decide it there.
- The implementation of that ADR for the HTTP tracker, the UDP tracker, the REST API and the event payloads, with each old and new text listed for approval, as the SI-3 and SI-4 specs do.
- A way for a developer to find the detail the client no longer sees (a `tracing` event on the server, perhaps with a request id the client can quote); the ADR decides.

### Out of Scope

- Removing source locations (EPIC #2912, SI-2 to SI-7).
- Changing authentication behaviour, key lifetimes or the REST API status codes and response shapes (EPIC #144, API v2). SI-B changes text only unless the ADR decides otherwise and says why. One exception, added by the maintainer on 2026-12-10: removing the `token` query parameter from the REST API server is in scope, as a planned subissue (see "Left open").
- The general error-event contract (draft `docs/issues/drafts/generalize-error-events/`).
- The configuration-file secrets already covered by #2079, except the legacy v2 `Database.path` if SI-A decides to handle it.
- Server-side log content other than secrets (driver text in server logs is correct and stays).
- The CI tools under `src/console/ci/` that log configuration, environment values or database URLs (see the last items of "Verified by running experiments"). Decided on 2026-11-23: a follow-up issue of their own.

## Relation to EPIC #2912

Decided by the maintainer on 2026-11-22: this EPIC is standalone and linked. It is not a sub-issue of #2912, so #2912 keeps its single scope (source locations). Effects on #2912:

- SI-4 (#2916, PR #2991) merged on 2026-11-22. It did not fix A1 or A2; it links this EPIC for the standing review finding.
- SI-5 (#2917): one interaction. Its AC2 says the startup error for a bad configuration file "names the file and the invalid key or value". For a secret option (the database password, an access token) the value must not be printed (A10). Settled on 2026-11-23: SI-A owns it. The SI-5 pull request (#3001) keeps the `figment` message unchanged and its specification reads AC2 as "the key and the value that are not secret". #3001 merged on 2026-11-23, so SI-A starts from a tree that has it.
- SI-6 (#2918) is unchanged.
- SI-7 (#384) is unchanged: it checks that no client reply holds a source path. Its out-of-scope note about other information in a reply (for example database error codes) points to SI-B.
- Order: nothing here blocks #2912. SI-4 and SI-5 (#3001) have merged, so SI-A can start.
- Issue #3004 (EPIC #2758, pull request #3012) masks the tracker key in `tracker_client` output with its own function and the marker `****`. It touches no file of this EPIC. SI-A uses `***` on the server (decided 2026-11-23), the marker of the configuration redaction; the two markers differ on purpose and need not be unified.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| Order | Issue | Local Spec | Status | Notes |
| --- | --- | --- | --- | --- |
| 1 | #2999 - SI-A Keep secrets out of errors, logs and output | [`2999-2993-si-a-keep-secrets-out-of-errors-and-logs/ISSUE.md`](../../closed/2999-2993-si-a-keep-secrets-out-of-errors-and-logs/ISSUE.md) | DONE | A bug class with the listed cases A1 to A10 and A12. Was to start after SI-5 of EPIC #2912 (#3001) merged; it merged on 2026-11-23 |
| 2 | #3000 - SI-B Define and apply the client error text policy | [`3000-2993-si-b-client-error-text-policy/ISSUE.md`](../../closed/3000-2993-si-b-client-error-text-policy/ISSUE.md) | DONE | Starts with an ADR; implementation after the maintainer accepts the ADR. May start in parallel with SI-A, but it touches the same error types, so run them one after the other |
| 3 | #3116 - SI-C Close the health-check scenario M6b left open by SI-B | [`3116-2993-si-c-health-check-failure-and-drain-evidence/ISSUE.md`](../../closed/3116-2993-si-c-health-check-failure-and-drain-evidence/ISSUE.md) | DONE | Added on 2026-12-01 after SI-B closed with M4b and M6b `BLOCKED`. Evidence and one test only. Pull request 3118 (spec) merged on 2026-12-01 and pull request 3129 (implementation) on 2026-12-02; #3116 is closed and its spec archived. M4b went to the standalone issue #3121, outside this EPIC |
| 4 | #3388 - SI-D The REST API accepts the admin token only in the `Authorization` header | [`3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md`](../3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md) | IN_PROGRESS | Added on 2026-12-28. The maintainer decided on 2026-12-10 that the server stops accepting the `token` query parameter before the next tracker release; a breaking change of the REST API v1. Spec-first: the spec-only pull request merges before the code |

Both sub-issue specifications were approved by the maintainer on 2026-11-23 and their GitHub issues created, #2999 (SI-A) and #3000 (SI-B).

## Delivery Strategy

One pull request per sub-issue, each spec-first. SI-A first, because it is a bug with known cases. SI-B writes the ADR first and waits for the maintainer's acceptance before code.

Sessions (maintainer, 2026-11-23): one implementation session at a time, SI-A then SI-B, each with Claude Fable 5.2 at high effort.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an
   issue-local retrospective for reusable lessons, material design changes, or
   meaningful deviations from the plan; otherwise record why one was unnecessary
   in the issue progress log.

### Phase 1: secrets

- Outcome: SI-A merged (pull request 3042, 2026-11-25; close-out 3050). Done.
- Exit criteria: no log line produced by a real request holds a peer key or an admin token (shown on a running tracker); no error value or message holds one; the skill and ADR text cover the peer key.

### Phase 2: client text

- Outcome: the SI-B ADR accepted (pull request 3063, 2026-11-26) and applied (pull request 3089, 2026-12-01; close-out 3102). Done.
- Exit criteria: the replies of the three protocols for each error family match the ADR; no database driver text reaches a client.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/` and moved to `docs/issues/open/`
- [x] Epic spec reviewed and approved by user/maintainer
- [x] GitHub epic issue created and issue number added to this spec
- [x] Subissues created and linked in this spec (#2999, #3000, #3116 and #3388 are GitHub sub-issues of #2993, checked on 2026-12-30)
- [x] Subissue statuses kept up to date in the `Subissues` table
- [x] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded (SI-A: all scenarios run. SI-B: M6b closed by SI-C (#3116); M4b not run, moved to the standalone issue #3121, see AC6 and the Outcome)
- [x] For each implemented subissue: acceptance criteria reviewed post-implementation
- [x] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off (AC1 to AC13 are met; SI-D, #3388, is not done, and the review is repeated when it is)
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-22 10:28 UTC - Claude Code (Claude Fable 5.2) - Drafted the EPIC from the inventory of the tree and the maintainer's decisions of 2026-11-22: an EPIC with two sub-issues, request-URI logging in scope (redact in both servers), standalone and linked to EPIC #2912, database text for clients decided in the SI-B ADR. Not approved; no GitHub issue created.
- 2026-11-22 13:24 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the specification. Created EPIC #2993 as `josecelano-bot` (labels `EPIC`, `Security`) and moved the specification to `docs/issues/open/`. GitHub sub-issue links wait for the maintainer (the bot account cannot add them).
- 2026-11-23 11:06 UTC - Claude Code (Claude Sonnet 5.5) - The maintainer approved both sub-issue specifications. Created #2999 (SI-A) and #3000 (SI-B) as `josecelano-bot`, moved the specifications from `docs/issues/drafts/` to `docs/issues/open/`, set their `github-issue`, `spec-path`, `branch` and status, and linked them in the Subissues table. The GitHub sub-issue links of #2993 wait for the maintainer.
- 2026-11-23 18:08 UTC - Claude Code (Claude Opus 5.5), EPIC coordinator session - Rechecked the three specifications against `develop` `6bc417424` before starting any sub-issue: nothing in the inventory is fixed. Corrected the A2, A6 and A9 rows, the REST client description, two rows of section B and the SI-5 relation; added the cases the first inventory missed; recorded the maintainer's answers of 2026-11-23 under "Maintainer Decisions". Spec-only pull request; no code.
- 2026-11-24 12:38 UTC - Claude Code (Claude Opus 5.5), EPIC coordinator session - Corrected two statements that EPIC #2387 made stale, reported by its coordinator: the overlap line (its SI-19 edits the `TraceLayer` blocks of SI-A T5; SI-A goes first, decided 2026-11-24) and the private-mode UDP fact (its SI-3 makes that configuration fail at startup). Removed the reproduction script's dead private-mode UDP check. Spec-only pull request; no code.
- 2026-12-01 14:06 UTC - Claude Code (Claude Opus 5.5), EPIC coordinator session - Both sub-issues are done. SI-A (#2999): pull request 3042 merged on 2026-11-25 at 13:28 UTC (`cad54cb9b`), close-out 3050 at 17:42 UTC (`ebe9e42b9`). SI-B (#3000): the ADR (pull request 3063) merged on 2026-11-26 at 17:30 UTC (`a8cfc186f`), the implementation (3089) on 2026-12-01 at 09:17 UTC (`d5964ca86`), close-out 3102 at 14:03 UTC (`12c911240`). Reviewed the EPIC acceptance criteria against the two archived specifications and recorded the evidence, added the Outcome section with the changes for the release notes and the open points, and corrected the stale "no overlap" note on EPIC #144. The EPIC stays open: closing it and moving the specification to `docs/issues/closed/` waits for the maintainer. Spec-only pull request; no code.
- 2026-12-01 18:37 UTC - Claude Code (Claude Fable 5.2), SI-C session - Added SI-C (#3116) as row 3 of the Subissues table, in the review of its spec-only pull request 3118 (suggestion of `da2ce7`), and qualified AC1 and AC4 for it. The AC6 evidence and the Outcome change when SI-C is implemented.
- 2026-12-01 20:18 UTC - Claude Code (Claude Fable 5.2), SI-C session - Updated in the implementation pull request of SI-C (#3116): SI-C is `IN_PROGRESS`, the AC6 evidence, the manual-verification checkpoint and the "Left open" list say that M6b was closed by SI-C and that M4b moved to the standalone issue #3121. AC1 stays open until the GitHub sub-issue link of #3116 exists.
- 2026-12-02 10:57 UTC - Claude Code (Claude Sonnet 5.5), SI-C session - Pull request 3129 merged on 2026-12-02 and #3116 is closed. Row 3 is `DONE` with the archived path, and "Left open" says M6b is closed. AC1 and the manual-verification checkpoint stay open: the GitHub sub-issue link of #3116 is the maintainer's to set, and M4b went to the standalone issue #3121. The EPIC stays open.
- 2026-12-17 09:43 UTC - Claude Code (Claude Opus 5.5), cryptography audit session (EPIC #3286) - Recorded the planned subissue that removes the `token` query parameter from the REST API server, and the matching exception in Out of Scope, as decided by the maintainer on 2026-12-10. The subissue is not filed yet, and this EPIC is not ready to close until it is done. Review of pull request #3287.
- 2026-12-28 12:14 UTC - Claude Code (Claude Fable 5.2), SI-D session - Added SI-D (#3388) as row 4 of the Subissues table, after the maintainer approved its specification on 2026-12-28. "Left open" now names it, AC1 waits for its GitHub sub-issue link, and AC4 is open again until it is done. The Outcome line "The server still accepts both" changes with its implementation.
- 2026-12-28 12:17 UTC - Claude Code (Claude Fable 5.2), SI-D session - Corrected the exit code in the bullet "UDP trackers are not started in private mode" of the inventory, on the maintainer's decision of 2026-12-28: a configuration error exits with code `2` (`USAGE_ERROR` in `src/bootstrap/exit_code.rs`; `docs/logging.md`, "Exit codes"), not `1`. SI-3 of EPIC #2387 has not landed: the tracker still only warns.
- 2026-12-28 12:31 UTC - Claude Code (Claude Fable 5.2), SI-D session - Correction of the entry of 2026-12-28 12:14 UTC, from the review of pull request 3392 (review-finding:pr-3392-f2): AC4 is not open again. AC4 asks that the EPIC status reflects the actual state of the linked subissues, and row 4 listed as `TODO` does. Its evidence row is `DONE` again, and the workflow checkpoint no longer names AC4. That SI-D is not done is recorded under "Left open".
- 2026-12-30 14:39 UTC - Claude Code (Claude Sonnet 5.6), SI-D session - Updated in the implementation pull request of SI-D (#3388): row 4 is `IN_PROGRESS`, the release notes say that the server refuses `?token=`, and AC1 is `DONE` because the maintainer added the sub-issue links.

## Maintainer Decisions

Recorded 2026-11-22 in the session that drafted this specification:

1. The work is an EPIC with two sub-issues (SI-A secrets, SI-B client text), because the first is a bug class and the second a design question that needs an ADR.
2. Request-URI logging is in scope: redact the peer key and the `token` query parameter in both the HTTP tracker and the REST API.
3. The EPIC is standalone, linked from EPIC #2912 and SI-4, not a sub-issue of it.
4. What a client receives for database failures is decided in the SI-B ADR, not fixed in this specification. The user and host in database server messages (A11) are an operator-side exposure and a client-text question, so SI-B owns them. A database server message that holds a secret (A12) is a secret leak, so SI-A owns it: SI-A makes the retained error, the reply and the log free of the secret, and SI-B then decides what non-secret detail a client may see.

5. Principle for client text about a secret: help the legitimate user as much as possible without revealing the secret. The project is public, so an attacker can read the source, and security must not rely on hiding how the tracker works. A message may therefore state any fact about the client's own input (its length, that it holds a character outside the allowed set) and the state of the credential (not registered, expired), but never the secret itself. SI-B applies the same principle to the other error families.

### Decisions of 2026-11-23

Recorded in the EPIC coordinator session, after the recheck of the specifications against `develop`:

1. The coordinator refreshes the EPIC and SI-A specifications in one spec-only pull request before SI-A starts; the client texts SI-B's first table missed are listed in the SI-B specification for its ADR, not rewritten now.
2. SI-A starts after SI-5 of EPIC #2912 (#3001) merges. (It merged later the same day.)
3. The server-side redaction marker is `***`; the `****` of #3004 in `tracker_client` stays as it is.
4. The skills and rustdoc that teach `?token=` are fixed in SI-A, with `docs/containers.md`.
5. The SI-B ADR covers the replies of the health-check API too.
6. The CI tools under `src/console/ci/` that log secrets are out of scope; they get a follow-up issue.
7. Implementation sessions run one at a time (SI-A, then SI-B), with Claude Fable 5.2 at high effort.

### Proposed messages for the peer key (to be confirmed in the SI-A specification)

The key can be wrong for four different reasons, and each gets its own message. None of them needs the key: the client already has what it sent.

| Case | Today | Proposed | What it tells an attacker |
| --- | --- | --- | --- |
| No key in the URL | `Missing authentication key` | `Missing authentication key: this tracker is private, use /announce/<key>` | nothing new: the tracker is private |
| Malformed, wrong length | `Invalid format for authentication key param: expected 32 alphanumeric characters` (already without the key) | `Invalid authentication key: expected 32 characters, got <n>` | the length of the client's own input, and the format, which is public in the source and the documentation |
| Malformed, wrong characters | the same text as above | `Invalid authentication key: only the characters 0-9, a-z and A-Z are allowed` (no position and no character) | the format, which is public |
| Well formed, not registered | `Failed to read key: <key>` | `Authentication key not registered` (or `Unknown authentication key`) | that this guess failed, which any reply reveals |
| Registered, expired | `Key has expired` | `Authentication key expired` (the expiry time may be added; SI-A decides) | that the key existed. It no longer works, and guessing a key by trial is not practical: 62^32 values |

The REST API messages for an uploaded key (A2) follow the same pattern: the length or the character rule, never the key.

## Acceptance Criteria

- [x] All required subissues are created and linked.
- [x] Implementation order is explicit and justified.
- [x] Dependencies and blockers are documented and current.
- [x] Epic status reflects actual state of linked subissues.
- [x] Every completed subissue includes automated verification evidence.
- [x] Every completed subissue includes manual verification evidence.
- [x] Every completed subissue includes post-implementation acceptance criteria review.
- [x] Every completed subissue includes an implementation completion review.
- [x] Documentation and governance updates are included when required.
- [x] No error value keeps a peer key or an admin token, and no message prints one (A1, A2, A6, A10, A12).
- [x] No log line written for a real request on the HTTP tracker, the REST API or the health-check API holds a peer key or an admin token, shown on a running tracker (A3, A4, A5).
- [x] The `handle-secrets` skill, and an ADR, state how the peer key is handled (A7), and `docs/containers.md` no longer teaches a pattern that logs a secret (A9).
- [x] An accepted ADR defines the client text policy, and the replies of the HTTP tracker, the UDP tracker and the REST API follow it, shown on a running tracker.

### Acceptance Verification

Reviewed on 2026-12-01 by the EPIC coordinator against the archived specifications of SI-A (`docs/issues/closed/2999-2993-si-a-keep-secrets-out-of-errors-and-logs/`) and SI-B (`docs/issues/closed/3000-2993-si-b-client-error-text-policy/`). The paths in the table are relative to those folders.

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | #2999, #3000, #3116 and #3388 are GitHub sub-issues of #2993 (`gh-bot api repos/torrust/torrust-tracker/issues/2993/sub_issues`, 2026-12-30) and are listed in the Subissues table. |
| AC2 | DONE | Delivery Strategy: SI-A first (a bug class with known cases), then SI-B (ADR before code); one session at a time (decision 7 of 2026-11-23). |
| AC3 | DONE | Relation to EPIC #2912 and References: #2912 SI-4 and SI-5 merged first; the overlap with EPIC #2387 (SI-19 after SI-A) and the inputs for EPIC #144 are recorded. |
| AC4 | DONE | Rows 1 and 2 of the Subissues table (#2999 and #3000) are `DONE` and closed; row 3 (SI-C, #3116) is `DONE` and closed (pull request 3129, 2026-12-02); the EPIC stays open for the reasons under "Left open". Row 4 (SI-D, #3388), added on 2026-12-28, is `IN_PROGRESS`, which is its actual state: its implementation is in review. |
| AC5 | DONE | SI-A: `ISSUE.md` checkpoints and `manual-verification-evidence.md` sections T3 to T7b (red runs and mutations). SI-B: `manual-verification-evidence.md` T4 to T7b; `linter all` and the workspace tests pass in both. |
| AC6 | DONE | SI-A: scenarios M1 to M7 all `DONE` (`manual-verification-evidence.md` T9). SI-B: M1, M2, M3, M4a, M5 and M6a `DONE`; M4b (database down on MySQL or PostgreSQL) is `BLOCKED`, covered only by the driver unit tests and moved on 2026-12-01 to the standalone issue #3121 (see Outcome); M6b (failed probe and shutting down of the health-check API) was `BLOCKED` and was closed by SI-C (#3116) on 2026-12-01: the four failed-probe contract tests with the manual run waived, scenario M1 on the binary and a new executable-boundary test (see its `manual-verification-evidence.md`). |
| AC7 | DONE | The Acceptance Verification table of each `ISSUE.md`, each row with its evidence. SI-B's checkpoint "Reviewer validated acceptance criteria" stays unticked: the review was the author's (its progress log, 2026-12-01 09:19 UTC). |
| AC8 | DONE | The Implementation Completion Review of each `ISSUE.md`: no retrospective needed, with the reason. |
| AC9 | DONE | The secrecy ADR amendment, `handle-secrets` 1.3, `docs/containers.md`, the skills and rustdoc without `?token=` (SI-A T8); the new client error text ADR and `handle-errors-in-code` 1.1 (SI-B). |
| AC10 | DONE | SI-A AC1, AC7 and AC9: `manual-verification-evidence.md` T3, T6, T7, T7b and T9 (M1, M2, M5, M7). |
| AC11 | DONE | SI-A AC3: the three `request_logging` test binaries (T5) and scenario M3 on a running tracker with `trace_filter = "debug"` (T9). SI-A AC4 for the generated key (A5): the generated-key tests (T5) and scenario M4 (T9). |
| AC12 | DONE | SI-A AC8: `manual-verification-evidence.md` T8. |
| AC13 | DONE | SI-B AC1 (the ADR, pull request 3063), AC2 and AC4: replies of the three protocols shown on a running tracker in `manual-verification-evidence.md` T9 (scenarios M1, M2, M3, M4a and M5) against the baseline V0. M4b (MySQL or PostgreSQL down) was not run; it moved to #3121. |

## Outcome

Both phases are done. A peer key or an admin token is no longer kept in an error, printed in a message or written in a request log, and a client of the HTTP tracker, the UDP tracker, the REST API and the health-check API now gets one sentence it can act on, while the failure detail stays in a server `ERROR` event with the request id of the reply.

### For the release notes

- The REST client sends the admin token only in the `Authorization` header, never as `?token=` (SI-A).
- **Breaking (REST API):** the server no longer accepts the admin token in the `token` query parameter (`?token=<token>`). Send it in the header `Authorization: Bearer <token>`. A request with only `?token=` is refused with `unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>` (status `500`, as every authentication failure of API v1). Update scripts, monitoring and clients before you upgrade: in `curl`, `-H "Authorization: Bearer <token>"`; in a Prometheus scrape configuration, replace `params: token: [...]` with an `authorization` block (`type: Bearer`, `credentials` or `credentials_file`). The REST client of this workspace (`torrust-tracker-rest-api-client`) already sends the header. In the crate `torrust-tracker-axum-rest-api-server`, the public type `v1::middlewares::auth::QueryParams` is removed (SI-D).
- Public API changes in workspace crates (SI-A): `ConnectionInfo::api_token` is `Option<SecretString>` and `ConnectionInfo` is no longer `Clone`; `UnableToReadKey`, `PeerKeyError::InvalidKey` and `AuthKeyError::InvalidKey` no longer have a `key` field; `Key` prints `Key([REDACTED])` in `Debug`; `PeerKey`'s `Display` no longer prints the key.
- Request logs of the HTTP tracker, the REST API and the health-check API show `***` in place of the peer key path segment and of the `token` query parameter, and the generated key is no longer logged (SI-A).
- Client error texts changed on every protocol, as listed in the ADR `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md` (SI-B). A client that matched on the old text must be updated. On the HTTP tracker and the UDP tracker, an internal failure reads `Internal tracker error: the <operation> could not be completed, try again later (request id: <id>)`; on the REST API v1, the reason reads `failed to <operation>: internal tracker error (request id: <id>)` (ADR rule 2). Status codes and body shapes are unchanged.
- A database error raised by the server is now `ServerError` in tracker-core, not `InvalidQuery` (SI-B).

### Left open

- SI-B scenario M4b (database down on MySQL or PostgreSQL) was not run on a tracker (see AC6). It moved to the standalone issue #3121, outside this EPIC, whose stopped-database test and manual run close it. SI-B scenario M6b was closed by SI-C (#3116, pull request 3129 merged on 2026-12-02).
- The v1 statuses stay as they were (ADR rule 10). The client mistakes still answered with `500`, such as a duplicate key (`409` in v2) and admin-token failures, are inputs for API v2, EPIC #144 (recorded there by pull request 3075). Issue #3055 (a key duration above `i64::MAX` returned `500`) was of the same class; pull request 3104 fixed it (merged 2026-12-01 14:10 UTC), and such a key now gets `400`.
- The CI tools under `src/console/ci/` that log secrets (decision 6 of 2026-11-23): the draft `docs/issues/drafts/ci-tools-keep-secrets-out-of-logs/ISSUE.md` waits for the maintainer's approval before its issue is created.
- SI-D (#3388, row 4 of the Subissues table), filed on 2026-12-28: the REST API server stops accepting the admin token in the `token` query parameter and accepts only the `Authorization` header. The maintainer decided on 2026-12-10, in the working session of the cryptography audit, that it is a subissue of this EPIC and goes before the next tracker release. Input: [finding 07 of EPIC #3286](../3286-cryptography-audit-and-post-quantum-readiness/findings/07-rest-api-token-recommendations.md).
- Closing #2993 and moving this specification to `docs/issues/closed/`, after that subissue is done.

## Risks and Trade-offs

- **Redacting the URI loses debugging value.** An operator can no longer see which key a client used. Mitigation: log a stable short fingerprint if the maintainer wants correlation; SI-A decides.
- **Hiding database detail from clients hides it from administrators.** The REST admin loses the driver text. Mitigation: the detail goes to a `tracing` event on the server, and the reply may carry a request id.
- **Changing client text breaks clients that match on it.** Today's text is unstable and unspecified, but a client may still match it. Mitigation: each sub-issue lists old and new texts for approval, and the ADR says whether any text is a contract.
- **Conflict with EPIC #2912.** Both touch tracker-core error types. SI-4 has merged; SI-5 and SI-6 touch other packages and the `LocatedError` dependency. Mitigation: re-check the inventory lines against the tree before the first change.
- **Scope growth.** Mitigation: the Out of Scope list; API v2 status codes stay in EPIC #144.

## References

- Related issues: #2912 (EPIC, source locations), #2916 (SI-4, where the finding arose), #384 (original client-exposure report, SI-7 of #2912), #2079 (adopt `secrecy`, closed), #144 (API v2)
- Related PRs: #2991 (SI-4), #3001 (SI-5 of EPIC #2912), #3012 (#3004, tracker key in `tracker_client` output), #3042 and #3050 (SI-A), #3063, #3089 and #3102 (SI-B), #3075 (the SI-B inputs recorded in EPIC #144)
- Related ADRs: `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md` (amended by SI-A), `docs/adrs/20261118045443_errors_do_not_record_source_locations.md`, `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md` (SI-B)
- Overlap with EPIC #2387 (lifecycle logs), found by its coordinator on 2026-11-24: its SI-19 (draft `docs/issues/drafts/2387-si-19-request-log-latency-field/ISSUE.md`) renames `latency_ms` in the same three `TraceLayer` blocks that SI-A T5 rewrites (`packages/axum-http-server/src/v1/routes.rs`, `packages/axum-rest-api-server/src/routes.rs`, `packages/axum-health-check-api-server/src/server.rs`). Maintainer decision of 2026-11-24: SI-A (#2999) goes first, and SI-19 comes after it and adapts to its code. Its SI-3 changes the private-mode UDP behaviour noted in section A. Otherwise #2387 points request-log levels to #1166, an open discussion about `tracing` levels (for example ERROR for a wrong UDP connection id), not about what a log line may contain.
- Checked for overlap and found none: #2411 (spam and abuse resistance) does not cover log redaction.
- EPIC #144 (API v2) defines the error body and status codes of API v2, so SI-B changed v1 text only. SI-B handed it the v1 client mistakes still answered with `500` (pull request 3075). Issue #3055, one of them, was fixed by pull request 3104.
- Related drafts: `docs/issues/drafts/generalize-error-events/EPIC.md`
- Skills: `.claude/skills/handle-secrets/SKILL.md`, `.claude/skills/handle-errors-in-code/SKILL.md`
