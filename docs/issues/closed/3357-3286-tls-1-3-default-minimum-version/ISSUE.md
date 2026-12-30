---
schema-version: 1
doc-type: issue
issue-type: enhancement
status: done
priority: p2
epic: 3286
github-issue: 3357
spec-path: docs/issues/closed/3357-3286-tls-1-3-default-minimum-version/ISSUE.md
branch: "3357-3286-tls-1-3-default-minimum-version"
related-pr: 3396
last-updated-utc: "2026-12-30 11:50"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
    - create-adr
    - structured-runtime-logging
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/03-minimum-tls-version-not-decided.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md
    - docs/issues/closed/3357-3286-tls-1-3-default-minimum-version/tls-1-3-client-support.md
    - packages/axum-server/src/tls.rs
    - packages/axum-server/Cargo.toml
    - packages/configuration/src/v3_0_0/tls.rs
    - packages/configuration/src/v3_0_0/mod.rs
    - packages/configuration/docs/migrate-v2-to-v3.md
    - docs/containers.md
---

<!-- skill-link: create-issue -->

# Issue #3357 - Make TLS 1.3 the Default Minimum Version of the Tracker's TLS Listeners

Parent EPIC: #3286 (Audit the tracker's cryptography and prepare it for post-quantum migration).

Source: finding 03 of the cryptography audit
([`03-minimum-tls-version-not-decided.md`](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/03-minimum-tls-version-not-decided.md)).
Its "Decided" section is binding for this specification.

## Goal

The HTTP tracker and the REST API refuse a TLS 1.2 handshake by default and accept only TLS 1.3. An operator who
needs TLS 1.2 clients allows them with one optional setting per listener, and the tracker says so in a warning
when it starts.

## Background

### What happens today

1. A listener with a `tls_config` table gets its TLS configuration from `make_rust_tls`
   (`packages/axum-server/src/tls.rs`), which calls `RustlsConfig::from_pem_file(cert, key)` of `axum-server`.
2. `axum-server` 0.9.2 builds the `rustls` configuration with `with_safe_default_protocol_versions()`
   (`src/tls_rustls/mod.rs`, `config_builder`). In `rustls` 0.23.49 the default versions are TLS 1.3 and, when the
   `tls12` crate feature is on, TLS 1.2 (`src/versions.rs`, `DEFAULT_VERSIONS`).
3. The `tls12` feature is on in the shipped build, but no first-party package asks for it: `reqwest` enables it
   through `hyper-rustls` and `tokio-rustls` (`cargo tree -p torrust-tracker -e features -i rustls`).
4. So the tracker accepts TLS 1.2 and TLS 1.3 because of two defaults in dependencies. Nobody decided it.

This was read from source. The audit did not test it at runtime; the first failing test of this issue (T3) is the
runtime proof.

### Why it matters

- TLS 1.2 cannot carry the post-quantum hybrid key exchange, which RFC 10024 defines for TLS 1.3 only (audit
  source S4). Every TLS 1.2 connection stays classical, and nothing tells the operator.
- If tracker 4.0.0 shipped accepting TLS 1.2, raising the minimum later would break operators' clients with no
  configuration change on their side. A major version is the place for it.

### Decided (maintainer, 2026-12-10, recorded in the audit draft)

- TLS 1.3 is the minimum by default, with an optional setting that allows TLS 1.2 again.
- It is done before the next tracker release (tracker 4.0.0, configuration schema 3.0.0).

This specification settles the remaining points: where the setting lives and its name, how it is applied, who is
cut off, the reverse-proxy case, and the tests.

## Design

### D1. The setting lives in each listener's `tls_config`

```toml
[[http_trackers]]
bind_address = "0.0.0.0:7070"

[http_trackers.tls_config]
ssl_cert_path = "/var/lib/torrust/tracker/tls/tracker.crt"
ssl_key_path = "/var/lib/torrust/tracker/tls/tracker.key"
min_tls_version = "1.2" # optional; the default is "1.3"
```

- **Field:** `min_tls_version`, in the `TlsConfig` type (`packages/configuration/src/v3_0_0/tls.rs`). Both
  `[[http_trackers]].tls_config` and `[http_api.tls_config]` use that type, so one field covers both listeners.
- **Values:** the strings `"1.3"` (default) and `"1.2"`. Any other value is a configuration error that names the
  two valid values. The value is a string, not a TOML float: a version is not a number (`1.10` would equal `1.1`).
- **Environment override:** for the REST API the field can also be set with a `TORRUST_TRACKER_CONFIG_OVERRIDE_*`
  variable, `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__TLS_CONFIG__MIN_TLS_VERSION`. For an HTTP tracker it
  cannot: `http_trackers` is a list, and an override of a list item by its index fails today for every field of
  a listener (`docs/issues/closed/2067-1978-analyze-flat-service-configuration/analysis.md` records it for
  `bind_address`). This issue does not change that limitation, so an HTTP tracker gets the setting from the
  complete configuration only: the configuration file, or the `TORRUST_TRACKER_CONFIG_TOML` variable, which holds
  the same contents as the file. Only the per-value override is unavailable for it. A value that
  looks like a number arrives from the environment as a number (the test
  `it_should_not_print_a_numeric_database_password_that_comes_from_an_environment_override` in
  `packages/configuration/src/secret_options.rs` shows it for a password), so an unquoted `1.2` would probably be
  refused. Neither point was run for this field. T1 tests the override of the REST API and what the tracker does
  with the indexed override of an HTTP tracker, and the documentation shows the form that works and names the
  limitation.
- **Type:** a typed enum (for example `MinTlsVersion { V1_2, V1_3 }`, with `Default` = `V1_3`), following the
  field type convention of schema v3 (typed values, no unvalidated `String`).
- **Additive:** the field is optional, so no configuration file that is valid for schema 3.0.0 today becomes
  invalid. Only the behaviour changes.

Why per listener and not one global setting:

| Reason | Evidence |
| ------ | -------- |
| Schema v3 moved global listener settings into each listener. | `packages/configuration/docs/migrate-v2-to-v3.md`: `[core.net]` and `on_reverse_proxy` became per-tracker `network` tables (#1640). |
| TLS is already configured per listener. | `tls_config` is a field of `HttpTracker` and `HttpApi`; there is no global TLS table. |
| The listeners have different clients. | The HTTP tracker serves BitTorrent clients the operator does not control. The REST API serves the operator's own tools. An operator can allow TLS 1.2 for the first and keep 1.3 for the second. |
| The reverse-proxy case is per listener. | See D4. |
| No wiring changes. | Both bootstrap jobs (`src/bootstrap/jobs/http_tracker.rs`, `tracker_apis.rs`) already pass the whole `TlsConfig` to `make_rust_tls`, and no function gains a parameter: the jobs read the field themselves for the warning of D3. |

Why a minimum and not a list of versions: `rustls` implements only TLS 1.2 and 1.3, so a minimum has exactly two
values and cannot express "TLS 1.2 only", which nobody should configure. A list (`["1.2", "1.3"]`, as nginx
`ssl_protocols` does) allows that mistake and gains nothing.

Why this name: the finding proposed it, and PostgreSQL (`ssl_min_protocol_version`), HAProxy (`ssl-min-ver`) and
Traefik (`minVersion`) use the same "minimum version" idea. The shorter `min_version` was considered; inside a
table that also holds `ssl_cert_path` it would not say which protocol it is about when the field is read alone in
an error message or a log line.

### D2. The `rustls` configuration is built in first-party code

`rustls` 0.23 fixes the protocol versions when the configuration is built: the `versions` field of `ServerConfig`
is private (`src/server/server_conn.rs`), so the configuration that `RustlsConfig::from_pem_file` returns cannot
be changed afterwards. `axum-server` 0.9.2 has no loader that takes versions. Its documented way in is
`RustlsConfig::from_config(Arc<ServerConfig>)`.

`make_rust_tls` therefore keeps the PEM loader for what it does today and builds the final configuration itself:

1. Load the certificate and the key with `RustlsConfig::from_pem_file(cert, key)`, as today (after the existing
   "path exists" check). Call the result the base configuration (`RustlsConfig::get_inner`).
2. Build a second configuration with the versions of the setting:
   `ServerConfig::builder_with_provider(provider).with_protocol_versions(versions)?.with_no_client_auth().with_cert_resolver(resolver)`,
   where `provider` is the base configuration's `crypto_provider()`, `resolver` is its `cert_resolver`, and
   `versions` is `&[&TLS13]` for `"1.3"` and `&[&TLS13, &TLS12]` for `"1.2"`.
3. Copy `alpn_protocols` from the base configuration (`h2` and `http/1.1`, in that order). The builder leaves
   them empty.
4. Wrap it with `RustlsConfig::from_config`.

Everything except the protocol versions stays as it is today, because it is taken from the configuration that
`axum-server` builds today: the PEM parsing, the check that the key matches the certificate, the ALPN protocols,
the error type (`BadTlsConfig`) and the crypto provider. The tracker adds no code that reads a private key.
`with_protocol_versions` returns an error when the provider has no cipher suite for the versions; it becomes a
`BadTlsConfig` too.

Why the provider is read from the base configuration: `rustls` 0.23.49 deprecates
`ServerConfig::builder_with_protocol_versions` ("use `builder_with_provider()` instead"), and the workspace
denies warnings. `builder_with_provider` needs a provider, and no production code selects one: `axum-server`
resolves it (`crypto_provider` in `src/tls_rustls/mod.rs`: the process default, or the one the `rustls` crate
features name). Reading it back keeps that resolution exactly as it is. Selecting the provider on purpose is
finding 02 and is not done here; when finding 02 installs a provider at startup, step 2 can take it from there.

`packages/axum-server` gains a direct dependency on `rustls` 0.23 with `default-features = false` and the
features `std` and `tls12`. Declaring `tls12` ourselves matters: without that feature the `TLS12` value does not
exist, and today only `reqwest` turns it on. The package declares no provider feature, for the reason above.

Alternatives considered:

- **Turn off the `tls12` feature of `rustls`.** Rejected: it removes the opt-in that the maintainer decided to
  keep, and `reqwest` turns the feature on anyway.
- **Ask `axum-server` for a loader that takes versions.** Rejected for this issue: it depends on an upstream
  release before tracker 4.0.0, and `from_config` already is the supported way.
- **Parse the PEM files in first-party code and call `ServerConfig::builder_with_protocol_versions`.** This was
  the design of the draft until 2026-12-25. Rejected: the call is deprecated since `rustls` 0.23.49, its
  replacement needs a provider that this issue must not select, and the tracker would own code that reads the
  private key.
- **Name `aws-lc-rs` in `make_rust_tls`.** Rejected for this issue: it is the first half of finding 02.

### D3. A warning at startup when TLS 1.2 is allowed

When a listener's `min_tls_version` is `"1.2"`, the tracker logs one warning for that listener at startup. It
says that TLS 1.2 connections are accepted and that they cannot use post-quantum key exchange. The wording and
fields follow the `structured-runtime-logging` skill.

Where it is logged: in the bootstrap job of the listener (`src/bootstrap/jobs/http_tracker.rs` and
`tracker_apis.rs`), right after `make_rust_tls` returns, and not inside `make_rust_tls`. That function receives
only the `TlsConfig`, so it does not know which listener it serves; with `"1.2"` on both listeners its two
warnings would be the same line. The jobs have the identity, and the warning carries it as the event fields
`service_role` and `instance_index`, as `docs/logging.md` ("Spans") asks of lifecycle lines, because the JSON
record has no span fields. Both jobs take the message from one place, so the two listeners log the same text.

### D4. Behind a reverse proxy

There are two connections, and the setting is about one of them:

| Connection | Who sets the TLS version | Effect of this issue |
| ---------- | ------------------------ | -------------------- |
| Client to proxy | The proxy | None. Old BitTorrent clients keep working if the proxy accepts TLS 1.2. |
| Proxy to tracker, plain HTTP (no `tls_config` on the listener) | Nobody; there is no TLS | None. |
| Proxy to tracker, TLS (the listener has a `tls_config`) | The tracker listener | The proxy must offer TLS 1.3, or the operator sets `min_tls_version = "1.2"` on that listener. |

Which proxies offer TLS 1.3 to an upstream with their default settings is in
[tls-1-3-client-support.md](tls-1-3-client-support.md#reverse-proxies). The documentation written in T6 names
the proxy setting to change before it suggests allowing TLS 1.2.

### D5. Who is cut off by TLS 1.3 only

The evidence, with sources and how each one was read, is in
[tls-1-3-client-support.md](tls-1-3-client-support.md). The documentation written in T6 takes its "when to allow
TLS 1.2" text from that file, and only from rows whose source was read.

## Scope

### In Scope

- The `min_tls_version` field in `TlsConfig`, its type, default and validation.
- Building the final `rustls` server configuration in `packages/axum-server/src/tls.rs` with the chosen versions.
- The startup warning when TLS 1.2 is allowed.
- Automatic tests for the configuration field and for the handshakes.
- Documentation: the configuration crate documentation, `docs/containers.md`, the v2 to v3 migration guide,
  `docs/logging.md` (the new warning in the list of warnings a clean run may log and in "Changes in 4.0.0"), and
  an ADR that records the decision.
- After the GitHub issue exists: the issue link in finding 03 and in the findings table of the audit EPIC.

### Out of Scope

- Finding 02: selecting the crypto provider on purpose and preferring the hybrid key exchange group. It touches
  the same function and is postponed until after the release. This issue must not make it harder: the new code
  keeps one place where the `rustls` configuration is built.
- Choosing TLS 1.2 cipher suites. `rustls` decides them.
- The outbound HTTP clients (`reqwest` in the tracker client, the REST API client and the health check). The
  decision is about the tracker's listeners.
- The health check API, which has no TLS option (finding 11), and the UDP tracker, which has no TLS.
- Database connections (finding 01).
- A metric for the negotiated TLS version. The finding lists it as a later idea.
- Reloading certificates at runtime. The tracker does not do it today.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261027145429_place_process_wide_settings_in_the_application_configuration_section.md`
  (this setting is per listener, so it does not go in `[application]`).
- ADRs to create: "Require TLS 1.3 by default on the tracker's TLS listeners", in `docs/adrs/` (it concerns the
  configuration package, the server packages and the operators). It records the decision, the opt-in, D1 and D2,
  and the alternatives.

## Design and Ownership Review

The handshake tests start a listener and connect to it, so:

- **Interface:** the tests use only public items: `make_rust_tls`, `TlsConfig` and
  `custom_axum_server::from_tcp_rustls_with`. No private type is added for the tests.
- **Ownership:** each test owns its listener through a guard that shuts the server down when it is dropped, also
  when the test fails. `packages/axum-server/tests/idle_connections.rs` already has this pattern (`TestServer`).
- **Deadlines:** every connect and handshake in a test is inside one absolute test deadline, so a regression
  fails in a bounded time. A refused handshake is an error returned by the client, not a timeout.
- **Checkpoint:** after the first test passes (TLS 1.2 refused by default), review the test design before adding
  the rest of the matrix.

## Bug-Fix Process

Not applicable. The current behaviour is an undecided default, not a defect against a specification.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Classification: enhancement. It adds an optional setting and changes a default; nothing is broken today.

Strategy: progressive, in one implementation pull request. The tasks depend on each other in order, and the
change is small. Test first: T3 is written and seen failing before T4.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | DONE   | Add `min_tls_version` to `TlsConfig` | The enum, the default `"1.3"`, parsing of `"1.2"` and `"1.3"`, rejection of other values. Unit tests in the configuration package, including one that sets the field of the REST API with an environment override and one that records what the indexed override of an HTTP tracker does (D1). Every `TlsConfig { .. }` literal in the workspace compiles. Depends on: nothing. |
| T2  | DONE   | Build the final `rustls` configuration in first-party code, behaviour unchanged | `make_rust_tls` follows D2 but still enables both versions. The `rustls` dependency is added with `std` and `tls12`. Existing tests pass; a new test checks the ALPN protocols of the returned configuration. Depends on: nothing. |
| T3  | DONE   | Handshake tests | `packages/axum-server/tests/tls_minimum_version.rs` with the matrix of AC2 to AC4. The "TLS 1.2 refused by default" case fails at this point; that failure is the runtime baseline the audit did not have. Record it in the progress log. Depends on: T1, T2. |
| T4  | DONE   | Apply `min_tls_version` | `make_rust_tls` passes the versions of D2. All tests of T3 pass. Depends on: T3. |
| T5  | DONE   | Startup warning | D3: logged by the two bootstrap jobs, with `service_role` and `instance_index` as event fields. The same pull request adds the warning to `docs/logging.md`: the list of warnings a clean run may log, and "Changes in 4.0.0". Depends on: T4. |
| T6  | DONE   | Documentation and ADR | The TLS section of `packages/configuration/src/v3_0_0/mod.rs`, the field's doc comment, the "Setup SSL" section of `packages/axum-rest-api-server/src/lib.rs`, `docs/containers.md`, `packages/configuration/docs/migrate-v2-to-v3.md` (a new step: TLS 1.2 is refused by default, how to allow it, the reverse-proxy case), and the ADR. Depends on: T4. |
| T7  | DONE   | Manual verification | Scenarios M1 to M4, recorded in `manual-verification-evidence.md`. Depends on: T5. |
| T8  | DONE   | Link the issue from the audit EPIC | Finding 03 status line and the EPIC findings table name the issue. Done in the spec pull request, as soon as the issue number exists. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | The configuration field, its type and its unit tests | Commit after the configuration package tests pass. |
| T2   | First-party `rustls` configuration with unchanged behaviour, and the ALPN test | Commit after the `axum-server` package tests and the HTTPS tests of the server packages pass. |
| T3   | The handshake tests, with the default-refusal case failing | Commit together with T4: a commit must not leave a failing test. The red run is recorded in the progress log first. |
| T4   | The versions applied | Commit after the handshake tests pass. |
| T5   | The warning | Commit after focused validation. |
| T6   | Documentation; the ADR in its own commit | Commit after `linter all`. |
| T7   | `manual-verification-evidence.md` | Commit after the scenarios are recorded. |
| T8   | The links in the audit EPIC | Part of the spec pull request. |

For the tests, use the `write-unit-test` skill and do the design review it requires after each passing test
increment (prose-first Arrange-Act-Assert comparison), recorded in the progress log.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3357-3286-tls-1-3-default-minimum-version/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the
agent, for example `GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to
the model that produced them.

- 2026-12-11 12:21 UTC - Claude Code (Claude Fable 5.2) - Drafted the specification from finding 03 of the
  cryptography audit. The TLS code path was read in the workspace and in the sources of `axum-server` 0.9.2 and
  `rustls` 0.23.47 (the versions in `Cargo.lock`). The client and proxy evidence was gathered by a subagent from
  public pages. Nothing was tested at runtime. - [tls-1-3-client-support.md](tls-1-3-client-support.md)

- 2026-12-14 20:12 UTC - Claude Code (Claude Fable 5.2) - The audit EPIC got its GitHub issue, #3286 (maintainer
  decision of 2026-12-14, reported by the session that wrote the audit and checked on GitHub). Marked this draft
  as its subissue: `epic: 3286` and the folder prefix. - <https://github.com/torrust/torrust-tracker/issues/3286>

- 2026-12-22 17:39 UTC - Claude Code (Claude Fable 5.2) - Pull request #3287 moved the audit EPIC to
  `docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/`. Updated the links of this draft to the
  new path, on top of the current `develop`. - #3287

- 2026-12-25 12:55 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft in the agent session
  that wrote it (2026-12-25), for creating the subissue and the spec-only pull request.

- 2026-12-25 12:58 UTC - Claude Code (Claude Fable 5.2) - Corrected D2 after the approval, against the current
  `develop`: #3327 moved `rustls` to 0.23.49, which deprecates `ServerConfig::builder_with_protocol_versions`,
  the call of the approved D2. D2 now takes the provider, the certificate resolver and the ALPN protocols from
  the configuration `axum-server` builds, and sets only the versions. The maintainer has not seen this change
  yet; the spec pull request asks him to confirm it. Read in the sources, not compiled. - #3327

- 2026-12-25 12:58 UTC - Claude Code (Claude Fable 5.2) - Created the GitHub issue #3357 and moved this specification to
  `docs/issues/open/`. T8 done: finding 03 and the audit EPIC link the issue. On GitHub the issue has no type and
  no parent yet: the contributor account that created it cannot set them (the sub-issue request for #3286
  returned 404), so a maintainer sets both. - <https://github.com/torrust/torrust-tracker/issues/3357>

- 2026-12-25 13:09 UTC - Claude Code (Claude Fable 5.2) - Opened the specification pull request, #3363. - #3363

- 2026-12-25 19:45 UTC - Claude Code (Claude Fable 5.2) - The maintainer confirmed the corrected D2 in the agent session
  that wrote this specification (2026-12-25). He also set the type (`Feature`) and the parent (#3286) of the
  GitHub issue #3357, so the note above that both are missing no longer holds. - #3363

- 2026-12-28 09:45 UTC - Claude Code (Claude Fable 5.2) - Applied two reviews of the specification pull request. From
  `coderabbitai[bot]` (2026-12-25): the client evidence qualifies Go and aria2 builds, and the RFC 9325 levels are
  separated. From `da2ce7` (2026-12-26): D3 says that the bootstrap jobs log the warning with the listener's
  identity, `docs/logging.md` is in scope, AC11 is unticked, D1 and T1 cover the environment override, and T6
  names the REST API server crate. The findings are in `docs/pr-reviews/pr-3363-review/PR-REVIEW.md`. The
  maintainer has not seen the change of D3 yet. - #3363

- 2026-12-28 13:40 UTC - Claude Code (Claude Fable 5.2) - The maintainer accepted D3 as written, with the two bootstrap jobs
  logging the warning, in the Claude Code session that wrote this specification (2026-12-28), so the note above
  that he has not seen the change no longer holds. The branch was rebased on `develop` the same day, because the
  merge of the specification of finding 01 conflicted with it in the "Subissues" section of the EPIC. - #3363

- 2026-12-28 13:54 UTC - Claude Code (Claude Fable 5.2) - Applied a third review, from `coderabbitai[bot]` (2026-12-28), made on the
  rebased branch. D1 and T1 limit the environment override to the REST API, because an override of a list item
  by its index fails today; M4 checks the two identity fields of the warning; the client evidence qualifies
  aria2 1.35.0 by the version of its TLS library. The findings are F15 to F17 of
  `docs/pr-reviews/pr-3363-review/PR-REVIEW.md`. - #3363

- 2026-12-28 14:07 UTC - Claude Code (Claude Fable 5.2) - Applied a fourth review, from `coderabbitai[bot]` (2026-12-28): D1 says that
  an HTTP tracker can also get the setting from `TORRUST_TRACKER_CONFIG_TOML`, and that only the per-value
  override is unavailable for it. The finding is F18 of the same record. - #3363

- 2026-12-28 17:10 UTC - Claude Code (Claude Fable 5.2) - The specification pull request #3363 was merged on 2026-12-28 17:05 UTC.
  T1 done on the implementation branch: `MinTlsVersion` and the `min_tls_version` field, with unit tests written
  first (they failed to compile without the type). The two points D1 left as "not run" were run with
  `cargo test -p torrust-tracker-configuration` (stable Rust toolchain, 185 tests pass): from the environment an
  unquoted `1.2` is refused as a float and the error names both valid values, the quoted form `"1.2"` works for
  the REST API, and the indexed override of an HTTP tracker fails to load with "found map, expected a sequence".
  Test design review: each test has one act and asserts only what the type decides; the three override tests
  sit with the other override tests of the schema module, because the loader and not the type decides them.

- 2026-12-28 17:13 UTC - Claude Code (Claude Fable 5.2) - T2 done: `make_rust_tls` builds the final `rustls` configuration as D2
  says, still with both versions. D2 compiled as written with `rustls` 0.23.49 (the latest stable release;
  0.24 is a development version) and no deprecation warning. `packages/axum-server` declares `rustls` with
  `std` and `tls12`. The new ALPN test passes, and it failed when the copy of the ALPN protocols was replaced
  by an empty list (mutation run, then restored). `cargo test` of the four Axum server packages passes (stable
  Rust toolchain), and `cargo machete` reports no unused dependency.

- 2026-12-28 17:17 UTC - Claude Code (Claude Fable 5.2) - T3, the runtime baseline the audit did not have. With the code of T2
  (both versions enabled) `cargo test -p torrust-tracker-axum-server --test tls_minimum_version` (rustc 1.100.1)
  ran 6 tests: 5 passed and `it_should_refuse_a_tls_1_2_client_with_the_protocol_version_alert_by_default`
  failed with `left: Ok(TLSv1_2)`, `right: Err(AlertReceived(ProtocolVersion))`. So before this change a
  listener built by `make_rust_tls` completed a handshake with a client that offers only TLS 1.2.
- 2026-12-28 17:17 UTC - Claude Code (Claude Fable 5.2) - T4 done: `make_rust_tls` passes the versions of `min_tls_version`. The same 6
  tests pass. `cargo test --workspace` passes (stable Rust toolchain, 5470 passed, 0 failed, 5 ignored),
  with no change to an existing HTTPS test. Test design review after the first passing test and after the
  matrix: every test starts its own listener behind a guard, has one handshake as its act, and compares the
  whole outcome (the negotiated version, or the `rustls` error the client got) with one expected value; the
  three `"1.2"` cases are one test with three cases because only the client's offer changes. The ALPN test stays
  in the same file: it asserts on the configuration and needs no listener.

- 2026-12-28 17:20 UTC - Claude Code (Claude Fable 5.2) - T5 done. The shared place D3 asks for is the new module
  `src/bootstrap/jobs/min_tls_version.rs`: it holds the message and the decision (`allows_tls_1_2`, with two
  unit tests), and each job writes its own `tracing::warn!` because the target of a log line must be a
  constant at the call site. The line also carries `min_tls_version` as a field. The targets are the ones the
  two services log under today (`HTTP TRACKER` and `API`). `docs/logging.md` has the warning in the list of
  allowed warnings and in "Changes in 4.0.0". The line itself is checked in the manual scenarios (AC7): the
  tracker package has no public helper that captures log lines in tests, and none was built.

- 2026-12-28 17:25 UTC - Claude Code (Claude Fable 5.2) - T7 done: M1 to M4 were run against the debug build of the tracker and
  are recorded in `manual-verification-evidence.md`. All four gave the expected result. Two attempts to
  restart the tracker on the same ports within a minute failed to bind the HTTP tracker listener; the
  evidence file records them, the scenario was run on other ports, and the bind is outside this issue.

- 2026-12-28 17:33 UTC - Claude Code (Claude Fable 5.2) - T6 done: the operator documentation (configuration crate, REST API server
  crate, `docs/containers.md`, step 13 of the migration guide) and the ADR
  `docs/adrs/20261228173119_require_tls_1_3_by_default_on_the_tls_listeners.md`. The list of clients that need
  `"1.2"` uses only rows of the evidence file whose source was read, so it leaves out the Java 8 clients.
  Completion review: no retrospective is needed. The design of D1 to D4 was implemented as specified, and the
  points the specification marked as not run were run and matched it. The differences are small and are in
  the entries above: the shared place of D3 holds the message and the decision while each job writes its own
  log call, the warning also carries `min_tls_version`, and the environment form that works for the REST API
  is the quoted one. The Acceptance Verification table has the evidence of each criterion; the criteria
  themselves are left unticked for the reviewer.

- 2026-12-28 17:39 UTC - Claude Code (Claude Fable 5.2) - Independent task review, round 1 (`agent-replies/task-reviewer-t7-r1.json`,
  a general-purpose agent that followed the `review-task` skill): `REVIEW_PASSED`, with four minor findings
  and one nit, all applied. (1) The ADR now records the difference from RFC 9325, as the Risks section says.
  (2) The evidence file records the third failed start and says where the bind failure was reported. (3) The
  frontmatter has the implementation branch and `in-review`; `related-pr` gets the implementation pull request
  when it has a number. (4) Correction of the T2 entry: plain `cargo machete` does report unused dependencies,
  in three packages this change does not touch (`invalid-connection-id-client` under `docs/issues/closed/`,
  `torrust-tracker-e2e-tools` and `torrust-tracker-hung-component-tracker`); it reports none for
  `torrust-tracker-axum-server`, and the pre-commit hook, which runs its own form of the check, passed on
  every commit. The reviewer counted 5472 passing tests in the workspace: the 5470 of the T4 entry was before
  T5 added two. (5) The prose-first Arrange-Act-Assert comparison the `write-unit-test` skill asks for was
  done only now, after the commits and not before them: one sentence each for Arrange, Act and Assert of
  every new test, compared with its code. It changed nothing; the earlier "test design review" notes were a
  shorter check and not that comparison. The reviewer ticked AC1 to AC11 and four workflow checkpoints.

- 2026-12-28 17:44 UTC - Claude Code (Claude Fable 5.2) - `./contrib/dev-tools/git/hooks/pre-push.sh` passed on the branch before the
  first push (6 steps, 2 min 32 s: the nightly format, check and documentation steps, the packaging check and
  all tests on the stable toolchain). The pre-commit hook, which runs `linter all`, passed on every commit.

- 2026-12-28 17:45 UTC - Claude Code (Claude Fable 5.2) - Edited two evidence lines of the reviewer's reply file
  `agent-replies/task-reviewer-t7-r1.json`: they named commits of this branch by id, which a rebase changes,
  and now name them by their commit subject. Nothing else in the reply was changed.

- 2026-12-28 17:48 UTC - Claude Code (Claude Fable 5.2) - Opened the implementation pull request #3396. The frontmatter's
  `related-pr` now names it; the specification pull request was #3363. - #3396

- 2026-12-28 18:38 UTC - Claude Code (Claude Fable 5.2) - The failed bind of the manual run is now the bug issue #3403, which
  another session filed after the maintainer decided on 2026-12-28, in this session, that it is filed. The
  evidence file names it. On pull request #3396 so far: a review by `greptile-apps[bot]` with no finding, and
  a notice by `coderabbitai[bot]` that its review limit was reached. - #3403
- 2026-12-29 12:56 UTC - Claude Code (Claude Sonnet 5.6) - The `Test (Docker) (release)` check of #3396 failed on two tests of
  `tls_minimum_version`: they built the certificate path from `CARGO_MANIFEST_DIR` at compile time, and the container
  runs the tests from another directory than the one it builds them in. The test now uses a path relative to the package
  directory. `docker build --target release` then passed locally with 2743 tests passed, 0 skipped.
- 2026-12-30 11:50 UTC - Claude Code (Claude Opus 5.6) - The maintainer merged pull request #3396 on 2026-12-30 at 11:48 UTC, which
  closed the issue. Archived the specification to `docs/issues/closed/` and repaired the links to it. Corrected
  `docs/security/operator-guide.md`: it was merged on 2026-12-29, while #3396 was open, and still said that TLS 1.2 is
  accepted by default and that this change is planned. The build for macOS did not run on the last head of #3396: GitHub
  assigned no hosted runner to the job. - #3396

## Acceptance Criteria

- [x] AC1: A `tls_config` without `min_tls_version` means TLS 1.3. `"1.2"` and `"1.3"` are accepted. Any other
      value (for example `"1.1"`, `"1.4"`, `"tls1.2"` or the float `1.2`) is a configuration error that names
      the valid values.
- [x] AC2: With the default, a client that offers only TLS 1.2 is refused during the handshake with the
      `protocol_version` alert, and a client that offers TLS 1.3 connects.
- [x] AC3: With `min_tls_version = "1.2"`, a client that offers only TLS 1.2 connects and the negotiated version
      is TLS 1.2.
- [x] AC4: With `min_tls_version = "1.2"`, a client that offers TLS 1.2 and 1.3 negotiates TLS 1.3.
- [x] AC5: AC2 and AC3 hold for the HTTP tracker and for the REST API of a running tracker.
- [x] AC6: The TLS configuration still offers the ALPN protocols `h2` and `http/1.1`, and the existing HTTPS
      tests of the workspace pass unchanged.
- [x] AC7: A listener that allows TLS 1.2 logs one warning at startup that says so and carries the event fields
      `service_role` and `instance_index` of that listener, so the warnings of two listeners can be told apart.
      A listener with the default logs no such warning.
- [x] AC8: `packages/axum-server` declares its own `rustls` dependency with the `tls12` feature and no provider
      feature.
- [x] AC9: The documentation says that TLS 1.2 clients are refused by default, how to allow them per listener,
      which clients need it (from the evidence file), and what to do behind a reverse proxy. The migration guide
      has the same as an upgrade step.
- [x] AC10: An ADR records the decision.
- [x] AC11: Finding 03 and the findings table of the audit EPIC link the GitHub issue.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-configuration` (AC1)
- `cargo test -p torrust-tracker-axum-server` (AC2, AC3, AC4, AC6)
- `cargo test --workspace` for the existing HTTPS tests (AC6)
- `cargo machete` (the new `rustls` dependency is used)
- Pre-push checks

Handshake tests (`packages/axum-server/tests/tls_minimum_version.rs`). Each one starts a TLS listener whose
configuration comes from `make_rust_tls` and the test certificate in `tests/fixtures/`, and connects with a
`tokio-rustls` client built with `ClientConfig::builder_with_provider(provider).with_protocol_versions(versions)`
and the `aws-lc-rs` provider that the tests of the package already install:

| Server `min_tls_version` | Client offers | Expected |
| ------------------------ | ------------- | -------- |
| omitted (default) | TLS 1.2 only | The handshake fails; the client receives the `protocol_version` alert |
| omitted (default) | TLS 1.3 only | Connected; negotiated TLS 1.3 |
| `"1.2"` | TLS 1.2 only | Connected; negotiated TLS 1.2 |
| `"1.2"` | TLS 1.3 only | Connected; negotiated TLS 1.3 |
| `"1.2"` | TLS 1.2 and 1.3 | Connected; negotiated TLS 1.3 |

The test package's `rustls` dev-dependency also needs the `tls12` feature for the TLS 1.2 client.

AC5 has no separate automatic test: both listeners receive their `TlsConfig` unchanged and call the same
`make_rust_tls` (`src/bootstrap/jobs/http_tracker.rs:77`, `tracker_apis.rs:90`). A test per listener would repeat
the matrix through the same function. The manual scenarios cover the running tracker.

AC7 is checked in the manual scenarios. If the package already has a helper that captures log lines in tests,
add an automatic test and note it here; do not build a capture helper for it.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

The scenarios run the tracker binary with a configuration that has a `tls_config` on one HTTP tracker and on the
REST API, with a self-signed certificate. Record the `openssl version` used.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | HTTP tracker, default, TLS 1.2 client | `openssl s_client -connect 127.0.0.1:<http port> -tls1_2 </dev/null` | The handshake fails with a `protocol version` alert | DONE | `manual-verification-evidence.md` section V1 |
| M2  | HTTP tracker and REST API, default, TLS 1.3 client | `openssl s_client ... -tls1_3 </dev/null` on both ports, and one announce with `curl --tlsv1.3 -k` | `Protocol: TLSv1.3` on both; the announce is answered; no TLS 1.2 warning in the tracker log | DONE | `manual-verification-evidence.md` section V2 |
| M3  | REST API, default, TLS 1.2 client | `curl --tls-max 1.2 -k https://127.0.0.1:<api port>/api/health_check` | curl reports a TLS alert; no HTTP response | DONE | `manual-verification-evidence.md` section V3 |
| M4  | Both listeners with `min_tls_version = "1.2"` | Restart with the setting on both `tls_config` tables; repeat M1 and M3 | Both connect with TLS 1.2; the tracker log has one warning per listener, and each warning carries the `service_role` and `instance_index` of its listener (AC7) | DONE | `manual-verification-evidence.md` section V4 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behaviour
  (the Rust toolchain for `cargo` commands, the OpenSSL and curl versions for the client commands).
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing
  these scenarios.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE | Unit tests in `packages/configuration/src/v3_0_0/tls.rs` (default, the two accepted values, six refused values with both valid values named, round trip) and the three override tests in `packages/configuration/src/v3_0_0/mod.rs`. `cargo test -p torrust-tracker-configuration`: 185 passed. |
| AC2   | DONE | `it_should_refuse_a_tls_1_2_client_with_the_protocol_version_alert_by_default` and `it_should_accept_a_tls_1_3_client_by_default` in `packages/axum-server/tests/tls_minimum_version.rs`. The first one failed before T4 (progress log). |
| AC3   | DONE | Case `a_client_that_offers_only_tls_1_2` of `it_should_negotiate_the_newest_version_the_client_offers_when_tls_1_2_is_allowed`, same file. |
| AC4   | DONE | Case `a_client_that_offers_both_versions` of the same test. |
| AC5   | DONE | Manual scenarios M1 to M4, sections V1 to V4 of `manual-verification-evidence.md`: both listeners of the running tracker, default and `"1.2"`. |
| AC6   | DONE | `it_should_offer_http2_and_then_http1_1_as_alpn_protocols`, same test file (it failed under a mutation, progress log). `cargo test --workspace`: 5470 passed, 0 failed, no existing test changed except three `TlsConfig` literals that gained `..TlsConfig::default()`. |
| AC7   | DONE | Section V4 of `manual-verification-evidence.md` shows the two `WARN` records with `service_role`, `instance_index` and `min_tls_version`; section V2 shows no `WARN` with the default. Unit tests of `allows_tls_1_2` in `src/bootstrap/jobs/min_tls_version.rs`. |
| AC8   | DONE | `packages/axum-server/Cargo.toml`: `rustls = { version = "0.23", default-features = false, features = [ "std", "tls12" ] }` under `[dependencies]`. |
| AC9   | DONE | Section "Minimum TLS version" of the configuration crate documentation (`packages/configuration/src/v3_0_0/mod.rs`), the "Setup SSL" section of `packages/axum-rest-api-server/src/lib.rs`, `docs/containers.md`, and step 13 of `packages/configuration/docs/migrate-v2-to-v3.md`. |
| AC10  | DONE | `docs/adrs/20261228173119_require_tls_1_3_by_default_on_the_tls_listeners.md`, registered in `docs/adrs/index.md`. |
| AC11  | DONE | Finding 03 (status line and the line below the sources note) and row 03 of the EPIC findings table name #3357; the EPIC subissue list links this specification. |

## Risks and Trade-offs

- **Clients that only speak TLS 1.2 stop working against a default tracker.** This is the decided trade-off. The
  mitigation is the per-listener opt-in, the documentation of who is affected, and the upgrade step in the
  migration guide.
- **The default goes further than RFC 9325 (BCP 195).** Its section 3.1.1 says that implementations must support
  TLS 1.2, should support TLS 1.3 and, if they implement it, must prefer it. The tracker still supports TLS 1.2, behind the opt-in, but does not accept it
  by default. The ADR records this as a known and wanted difference.
- **The client evidence is incomplete.** Some clients have no public statement about their TLS library. The
  evidence file marks each row with how it was read, and the documentation uses only the rows with a source.
  Nobody measured which TLS versions real tracker traffic uses.
- **The configuration is built twice.** `axum-server` builds one and the tracker builds the one it uses, once
  per listener at startup. The cost is not measurable; the gain is that PEM parsing, ALPN and the provider stay
  owned by `axum-server`. The ALPN test (AC6) fails if the copy is lost.
- **Finding 02 changes the same function later.** Mitigation: one function builds the configuration, and this
  issue does not touch the provider.
- **Finding 01 is in progress in another pull request and also changes the configuration package and the
  migration guide.** Expect a small merge conflict in `migrate-v2-to-v3.md`; whoever merges second rebases.
- **Assumption:** a configuration built with `with_cert_resolver` from the base configuration's resolver behaves
  as the one `with_single_cert` builds today (read in `rustls` 0.23.49, `src/server/builder.rs`: the two differ
  only in who creates the resolver; not tested). T2 keeps both versions enabled so that the existing tests show
  any difference before the behaviour change of T4.

## Implementation Completion Review

After implementation, compare the result with this specification. Record
invalidated assumptions, material design changes, unexpected validation
findings, and reusable lessons.

- Retrospective: `Not needed` (see the progress-log entry of 2026-12-28 that starts with "T6 done")
- If needed, create `implementation-retrospective.md` from the repository
  template at `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue
  specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining
  why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it
  writes its result as a JSON reply file in the `agent-replies/` folder of the
  specification, named `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Audit EPIC (#3286): [`EPIC.md`](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md) (Release Plan) and
  [finding 03](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/03-minimum-tls-version-not-decided.md)
- Postponed, same code:
  [finding 02](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md)
- Related PRs: #3217 (the audit draft)
- [`rustls` 0.23.49, `ServerConfig::builder_with_provider`](https://docs.rs/rustls/0.23.49/rustls/server/struct.ServerConfig.html#method.builder_with_provider)
- [`axum-server` 0.9.2, `RustlsConfig::from_config`](https://docs.rs/axum-server/0.9.2/axum_server/tls_rustls/struct.RustlsConfig.html#method.from_config)
- Client and proxy evidence: [tls-1-3-client-support.md](tls-1-3-client-support.md)
