---
schema-version: 1
doc-type: issue
issue-type: enhancement
status: done
priority: p1
epic: 3286
github-issue: 3356
spec-path: docs/issues/closed/3356-3286-database-tls-mode/ISSUE.md
branch: "3356-database-tls-mode"
related-pr: 3393
last-updated-utc: "2026-12-30 08:43"
semantic-links:
  skill-links:
    - create-issue
    - add-rust-dependency
    - write-unit-test
    - handle-secrets
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/add-rust-dependency/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - .claude/skills/handle-secrets/SKILL.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/01-database-tls-not-enforced.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/04-database-driver-uses-openssl.md
    - docs/research/20261228-database-tls-ca-certificates/README.md
    - packages/configuration/src/v3_0_0/database.rs
    - packages/configuration/docs/migrate-v2-to-v3.md
    - packages/tracker-core/src/databases/setup.rs
    - packages/tracker-core/src/databases/driver/mysql/mod.rs
    - packages/tracker-core/src/databases/driver/postgres/mod.rs
    - share/default/config/tracker.container.mysql.toml
    - share/default/config/tracker.container.postgresql.toml
    - compose.qbittorrent-e2e.mysql.yaml
    - compose.qbittorrent-e2e.postgresql.yaml
    - docs/containers.md
    - .github/workflows/db-compatibility.yaml
---

<!-- skill-link: create-issue -->

# Issue #3356 - Require an explicit TLS mode for MySQL and PostgreSQL connections

**Parent EPIC:** #3286 - Audit the tracker's cryptography and prepare it for post-quantum
migration: [EPIC.md](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md). This issue is its
[finding 01](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/01-database-tls-not-enforced.md).

## Goal

The tracker connects to MySQL or PostgreSQL only with a TLS mode that the operator wrote in the
configuration. It refuses to start when the mode is missing.

## Background

The tracker builds the MySQL and PostgreSQL connection URL with no TLS setting, and schema 3.0.0
has no field for one (`packages/configuration/src/v3_0_0/database.rs`, `network_connection_url`).
The `sqlx` driver then uses its default: TLS only if the server offers it, a silent fallback to
plain text, and no check of the server certificate. Someone on the network path between the
tracker and the database can read or change the traffic, including the password exchange.

The maintainer decided on 2026-12-10 (finding 01, section "Decided"; these are not reopened
here):

- It is handled in public, as hardening.
- The `mode` is mandatory and has no default.
- It goes into configuration schema 3.0.0, before the next major tracker release, because a
  mandatory field is a breaking change.

The shape comes from the same finding, section "Ideas for the fix", item 1: a `tls` table in
`[core.database]`, the modes `disabled`, `preferred`, `required`, `verify_ca` and `verify_full`,
and an optional `ca_cert_path`. The maintainer approved it with this specification on
2026-12-25 ([decision 4](#decisions)).

Classification: `enhancement`. Nothing is broken; the configuration gains a mandatory security
setting.

## Design

Each point below was open in the finding. The evidence is the `sqlx` 0.8.6 source (the version in
`Cargo.lock`), read in the local cargo registry, and the tracker code at commit `f7a20180c`.

### D1. The configuration shape

```toml
[core.database]
driver = "postgresql"
host = "db.example.com"
port = 5432
user = "tracker"
password = "..."
database = "torrust_tracker"

[core.database.tls]
mode = "verify_full"
ca_cert_path = "/etc/torrust/tracker/db-ca.pem"
```

- `mode` is one of `disabled`, `preferred`, `required`, `verify_ca`, `verify_full`. There is no
  default.
- `ca_cert_path` is optional. It is a path to a PEM file with exactly one CA certificate. This
  is a temporary limit (D7 says why).
- The environment override follows the existing rule:
  `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE` and `...__TLS__CA_CERT_PATH`.
- In the code, `ConnectionInfo` gains a `tls` field. Its type holds the mode as an enum and the
  optional path, and can only be built in a valid combination (see D3), following the
  typed-field convention of `packages/configuration/src/v3_0_0/tls.rs`.

### D2. SQLite does not accept the table

The `tls` table is required for `mysql` and `postgresql` and is a configuration error for
`sqlite3`.

Evidence: SQLite opens a local file and has no network connection, so no mode has a meaning
there. The schema already rejects fields that belong to another driver: `reject_network_fields`
returns "SQLite database configuration only accepts the `path` field" for `host`, `port`, `user`,
`password` and `database`. Requiring `mode = "disabled"` for SQLite would make every SQLite
operator write a line that can have only one value.

### D3. Validation at load time

The configuration fails to load, and so the tracker does not start, when:

| Case                                                        | Error says                                                        |
| ----------------------------------------------------------- | ----------------------------------------------------------------- |
| `mysql` or `postgresql` with no `tls` table or no `mode`    | What is missing, the five modes, that `verify_full` is recommended, and where the documentation is |
| `mode` is not one of the five                               | The five modes                                                    |
| `ca_cert_path` with `disabled`, `preferred` or `required`   | That the path is used only by `verify_ca` and `verify_full`       |
| `ca_cert_path` is empty, or is PEM text instead of a path   | That it must be a file path                                       |
| An unknown key in the `tls` table                           | The key (existing `deny_unknown_fields` behaviour)                |
| `sqlite3` with a `tls` table                                | That SQLite accepts only `path`                                   |

Why `ca_cert_path` is rejected with a mode that does not verify: the driver would never use it
to decide anything, so accepting it would let an operator believe the server is verified when it
is not. Why PEM text is rejected: the field is a path. Both URL parsers pass the value to
`ssl_ca` (MySQL) or `ssl_root_cert` (PostgreSQL), which always take a file path
(`src/options/parse.rs` and `src/options/mod.rs` of each driver), so PEM text would fail later
as a missing file, with an error that does not explain it. The conversion of text that starts
with `-----BEGIN` into an inline certificate (`sqlx-core`, `src/net/tls/mod.rs`,
`impl From<String> for CertificateInput`) is used for `PGSSLROOTCERT`, not for the URL.

The configuration package does not read the file. Whether it exists and is a valid certificate
is checked at startup (D7).

### D4. How the modes map to the driver

The configuration package stays free of `sqlx`: it appends two query parameters to the URL that
`network_connection_url` builds, and the drivers parse the URL as they do today.

| Mode          | MySQL `ssl-mode`  | PostgreSQL `sslmode` | Encrypts          | Verifies the CA chain | Verifies the host name |
| ------------- | ----------------- | -------------------- | ----------------- | --------------------- | ---------------------- |
| `disabled`    | `disabled`        | `disable`            | No                | No                    | No                     |
| `preferred`   | `preferred`       | `prefer`             | If the server offers it | No              | No                     |
| `required`    | `required`        | `require`            | Yes, or it fails  | No                    | No                     |
| `verify_ca`   | `verify_ca`       | `verify-ca`          | Yes, or it fails  | Yes                   | No                     |
| `verify_full` | `verify_identity` | `verify-full`        | Yes, or it fails  | Yes                   | Yes                    |

`ca_cert_path` becomes `ssl-ca` for MySQL and `sslrootcert` for PostgreSQL.

Evidence:

- Parameter names: `sqlx-mysql-0.8.6/src/options/parse.rs` accepts `ssl-mode` and `ssl-ca`;
  `sqlx-postgres-0.8.6/src/options/parse.rs` accepts `sslmode` and `sslrootcert`.
- Values: `src/options/ssl_mode.rs` of each driver. MySQL parses `disabled`, `preferred`,
  `required`, `verify_ca`, `verify_identity`; PostgreSQL parses `disable`, `allow`, `prefer`,
  `require`, `verify-ca`, `verify-full`.
- Behaviour: `src/connection/tls.rs` of each driver. `Required`, `VerifyCa` and
  `VerifyIdentity`/`VerifyFull` return the error "server does not support TLS" when the server
  does not offer it, so there is no fallback. Only the two verify modes clear
  `accept_invalid_certs`, and only the full mode clears `accept_invalid_hostnames`. The host name
  checked is the `host` of the configuration.
- PostgreSQL `allow` is not offered: `sqlx` treats it as `disable` (a `FIXME` in
  `sqlx-postgres-0.8.6/src/connection/tls.rs`).
- The `sqlx` documentation of `PgSslMode::Require` says that with a root CA file it verifies
  the connection like `VerifyCa`. The code of 0.8.6 does not: `maybe_upgrade` in the same file
  accepts invalid certificates for every mode except `VerifyCa` and `VerifyFull`. The operator
  page must follow the table above, not that sentence. D3 also keeps the case from arising,
  because `ca_cert_path` is rejected with `required`.

Without `ca_cert_path` the two verify modes use the trust roots of the TLS backend, which today
is the system store (`native-tls`, OpenSSL). With `ca_cert_path` the CA is added to those roots;
it does not replace them (`sqlx-core-0.8.6/src/net/tls/tls_native_tls.rs`,
`add_root_certificate`). The documentation must say "adds", because an operator may expect a
private CA file to be the only trusted root. It must also say that this will change: in the
`sqlx` fix named in D7, an explicit CA file replaces the built-in roots instead of being added
to them (read in the [research](../../../research/20261228-database-tls-ca-certificates/README.md), not run).
[Finding 04](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/04-database-driver-uses-openssl.md)
changes the default roots when the driver moves to `rustls`; this issue only makes the trust
setting explicit first, as that finding asks.

### D5. The operator cannot put TLS parameters in the URL

Nothing to resolve. Schema 3.0.0 has no connection URL: the operator writes `host`, `port`,
`user`, `password` and `database`, and `network_connection_url` percent-encodes each one. The
existing test `it_should_percent_encode_network_database_connection_components` shows a database
name `tracker/name?tenant=one` becoming a path segment, not a query. So the only query
parameters in the URL are the ones the tracker adds. Schema 2.0.0 had a URL, but no runtime code
loads it (`v2_0_0` is referenced only inside the configuration package).

A unit test pins this: a database name that contains `?ssl-mode=disabled` or
`?sslmode=disable` does not change the mode the driver parses.

### D6. PostgreSQL environment variables

`PgConnectOptions` starts from the process environment before it reads the URL
(`sqlx-postgres-0.8.6/src/options/mod.rs`, `new_without_pgpass`). For TLS it reads `PGSSLMODE`,
`PGSSLROOTCERT`, `PGSSLCERT` and `PGSSLKEY`. The MySQL driver reads no environment variable.

- `PGSSLMODE` can never win: the URL always carries `sslmode`, and URL parameters are applied
  after the environment. A test pins it.
- `PGSSLROOTCERT` is used when the configuration has no `ca_cert_path`. It would add a trusted
  CA that the configuration does not show.
- `PGSSLCERT` together with `PGSSLKEY` makes the driver present a client certificate. Client
  certificates are out of scope here, so this would be an undocumented feature.

Decision (maintainer, 2026-12-25, see [Decisions](#decisions)): with the `postgresql` driver, the tracker refuses to start when
`PGSSLROOTCERT`, `PGSSLCERT` or `PGSSLKEY` is set, and the error names the variable and says to
use `[core.database.tls]` or unset it. The configuration is then the only source of database TLS
settings, which is what a mandatory `mode` promises. `PGSSLMODE` is ignored and gets a warning
in the log, because it has no effect. The check lives where the tracker initializes persistence,
not in the configuration package.

This check and the `ca_cert_path` checks of D7 are an exception to the note in
`packages/AGENTS.md` that `configuration` is the only package that reads from the filesystem or
the environment at startup. The reason: they do not load configuration. They look at what the
database driver itself is about to read, the three variables and the CA file, so they belong
next to the driver, and the configuration package stays free of driver knowledge. Whether that
note is reworded is decided when the implementation is reviewed.

Alternative considered and not chosen: only log a warning for the three variables. It is
friendlier to an operator whose shell exports them for `psql`, but the trust change stays in
effect.

### D7. Startup behaviour

- The pools are lazy (`connect_lazy_with`), but `initialize_database_from_configuration` runs the
  migrations at startup, so the first connection happens before the tracker serves anything. A
  server without TLS under `required`, a wrong CA or a wrong host name therefore stop the
  startup. No extra connection check is added.
- Before connecting, the tracker checks that `ca_cert_path` can be read and reports the path in
  the error. The driver's own error for a missing file does not name it.
- In the same check, the tracker refuses to start when the file does not hold exactly one
  certificate, and the error names the path and the number found. Evidence: `sqlx-core` loads
  the file with `native_tls::Certificate::from_pem`
  (`sqlx-core-0.8.6/src/net/tls/tls_native_tls.rs`), which on the OpenSSL backend is
  `X509::from_pem` (`native-tls-0.2.18/src/imp/openssl.rs`) and reads only the first
  certificate. A second CA in the file would be ignored without a message, and a server that
  chains to it would fail verification with an error that does not say why.
- The one-certificate limit is temporary (decision 5). The truncation is a defect of the
  `native-tls` backend of `sqlx`, fixed on its main branch by
  [transact-rs/sqlx#4553](https://github.com/transact-rs/sqlx/pull/4553), merged on 2026-12-17,
  and in no release on 2026-12-28. When the tracker takes a `sqlx` release with the fix, the
  check is removed in the same change. That upgrade is separate work, not part of this issue.
  There is no way to accept a bundle before it: both drivers take one CA input and parse it
  once, so the tracker cannot pass a second certificate, and `rustls` with `sqlx` 0.8.6 is not
  an option either. The evidence is in the [research](../../../research/20261228-database-tls-ca-certificates/README.md).
- The limit refuses the CA bundles that managed database providers publish. The error and the
  documentation give the two ways around it: keep in the file only the CA that signed the
  server's certificate, or leave `ca_cert_path` unset and add the CAs to the system trust store.
- The tracker logs one warning at startup when the mode does not verify the server:
  - `disabled`: the connection is not encrypted.
  - `preferred`: the connection may fall back to plain text, and the server is not verified.
  - `required`: the connection is encrypted, but the server is not verified.

  `verify_ca` logs nothing; the documentation explains what it leaves out.
- The redacted configuration output and the persisted configuration both include the `tls`
  table. Neither value is a secret.

### D8. Default configurations, containers and compose files

- `share/default/config/tracker.container.mysql.toml` and `tracker.container.postgresql.toml`
  are installed by the container entry script when
  `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER` is set. Decided (maintainer, 2026-12-25, see [Decisions](#decisions)): they carry **no**
  `tls` table, with a comment that explains the choice and names the override variable. A
  container started with only the driver variable then fails with the D3 error, like any other
  installation. Writing a mode into these files would give every container user a default, which
  is what the maintainer decided against. The alternative, an explicit `mode = "disabled"`
  with a comment, was not chosen.
- Two tests in `src/bootstrap/config.rs` load these two files and require success today:
  `it_should_load_every_shipped_configuration_template` and
  `it_should_state_the_default_shutdown_budgets_in_the_container_and_development_templates`.
  They change with the files: each of the two files alone fails with the missing-mode error
  of D3, and loads when the override variable of D1 supplies a mode. Writing a mode into the
  files to keep the tests green is not an option (decision 1).
- `compose.qbittorrent-e2e.mysql.yaml` and `compose.qbittorrent-e2e.postgresql.yaml` are test
  stacks. Each sets `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE` explicitly, with
  a comment: `required` for MySQL (the official image creates certificates and enables TLS by
  itself) and `disabled` for PostgreSQL (the official image has TLS off). If MySQL `required`
  does not work with the image as the compose file starts it, the implementation uses `disabled`
  and records why.
- The qBittorrent E2E configuration builder (`src/console/ci/qbittorrent_e2e/tracker/config_builder.rs`),
  the tracker-core driver tests and the tests in `packages/configuration/src/v3_0_0/` build
  `ConnectionInfo` in code and each gets an explicit mode. The main-application tests under
  `tests/` do not: their `ConnectionInfo` is the REST API client's, a different type.
- The persistence benchmark builds a `ConnectionInfo` for MySQL and for PostgreSQL
  (`driver_bench/database/mysql.rs` and `postgres.rs` in `packages/persistence-benchmark`); only
  its readiness probe uses a hand-written URL. Both get `preferred`, which is the driver default
  they run with today, so the change does not alter what the benchmark measures. A comment
  there says so.

### D9. Documentation for operators

- A new page `docs/database-tls.md`, linked from `docs/index.md`. It has: the five modes and the
  table of D4, which mode to choose (`verify_full`; when a lower mode is acceptable, for example
  a database on the same host over loopback), how `ca_cert_path` and the system trust store
  work (including that the file holds one certificate for now, the two ways around that limit
  for a provider's bundle, and that the file is added to the system roots today and will
  replace them after the `sqlx` upgrade of D7), a worked example for MySQL and one for
  PostgreSQL, the PostgreSQL environment variables
  of D6, and the errors an operator will see.
- `docs/containers.md`: the MySQL and PostgreSQL sections show the `tls` table and link to the
  page.
- `packages/configuration/docs/migrate-v2-to-v3.md`, step 9, and the module documentation of
  `packages/configuration/src/v3_0_0/mod.rs`: the new table. The migration guide is where the
  upgrade note lives until the release notes are written; it says that a MySQL or PostgreSQL
  installation does not start until the operator adds a `mode`.
- The D3 error for a missing mode points to the page.

### D10. Tests against real databases

New tests in `torrust-tracker-core`, behind the existing `db-compatibility-tests` feature and the
existing `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST` and
`TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST` variables, run by new steps in
`.github/workflows/db-compatibility.yaml`. They use `testcontainers`, like the driver tests.
That workflow runs today only for changes under `packages/tracker-core/**`, but the D4 mapping
lives in `packages/configuration`. Its path filter gains `packages/configuration/**`, so that a
change to the mapping runs these tests.

For each of MySQL and PostgreSQL, against a container started with TLS and a test certificate:

| Mode          | Setup                                              | Expected            |
| ------------- | -------------------------------------------------- | ------------------- |
| `verify_full` | Right CA, host name in the certificate             | Connects            |
| `verify_full` | Right CA, host name not in the certificate         | Fails               |
| `verify_full` | Another CA                                         | Fails               |
| `verify_ca`   | Right CA, host name not in the certificate         | Connects            |
| `verify_ca`   | Another CA                                         | Fails               |
| `required`    | No CA                                              | Connects, encrypted |
| `preferred`   | No CA                                              | Connects, encrypted |
| `disabled`    | Server that accepts only TLS connections           | Fails               |

And against a container started without TLS:

| Mode        | Expected                         |
| ----------- | -------------------------------- |
| `required`  | Fails: there is no fallback      |
| `preferred` | Connects                         |
| `disabled`  | Connects                         |

"Connects, encrypted" is asserted from the server side (`SHOW STATUS LIKE 'Ssl_cipher'` for
MySQL, `pg_stat_ssl` for PostgreSQL), not assumed.

The test certificates are generated when the test runs, with the `rcgen` crate as a
dev-dependency of `torrust-tracker-core` (see the `add-rust-dependency` skill). No private key
is committed, and no certificate expires in the repository.

## Scope

### In Scope

- The `tls` table in schema 3.0.0 and its validation (D1 to D3).
- The URL parameters (D4, D5).
- The PostgreSQL environment check, the `ca_cert_path` check and the startup warning (D6, D7).
- Default configurations, compose files and every place that builds a network database
  configuration (D8).
- Documentation (D9) and tests (D10).
- Linking this issue from finding 01 and from the EPIC's list of subissues (done with this
  specification), and updating the status of finding 01 when the implementation is merged.

### Out of Scope

- Client certificates (mutual TLS).
- Moving the driver from `native-tls` to `rustls` (finding 04).
- Upgrading `sqlx` to a release that loads every certificate of the CA file, and removing the
  one-certificate check with it (D7). It needs its own issue.
- The RSA password exchange of MySQL without TLS (finding 05).
- A minimum TLS version or a cipher choice for database connections.
- Schema 2.0.0. It is not loaded at runtime.
- Changing what the persistence benchmark measures. It gets an explicit mode equal to
  today's driver default (D8).

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20260825193119_make_persistence_an_optional_application_composition_capability.md`
  (where persistence is composed, and so where the startup checks belong).
- ADRs to create: none known. The decisions are recorded in finding 01 and in this
  specification. If the implementation finds that the URL cannot carry the settings and the
  drivers need typed options instead, that changes a package boundary and needs an ADR.

## Design and Ownership Review

The production change has no new asynchronous resource. The new test fixtures do:

- **Responsibility:** one fixture per database starts a container with or without TLS and
  returns its host, port and the CA it trusts. The certificate generation is a separate helper
  that returns PEM text and touches no container. The tests own the mode under test and the
  expected result.
- **Lifetime:** generated certificates and keys live in a temporary directory owned by the
  fixture and removed when it is dropped, also when a test fails. Containers are stopped by the
  `testcontainers` handle on drop, as in the existing driver tests.
- **Deadlines:** container readiness uses the wait strategies and the bounded connect-and-retry
  loop the existing driver tests use. A connection that is expected to fail is bounded by a
  connect timeout, so a wrong expectation fails the test instead of hanging it.
- **Checkpoint:** after the first passing vertical slice (PostgreSQL, `verify_full` connects and
  a wrong CA fails), review the fixture design before writing the other cases.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Strategy: progressive. The configuration type comes first because every other task depends on
it; the tracker keeps building and passing its tests after each task.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                              | Notes / Expected Output                                                                                                   |
| --- | ------ | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Add the `tls` table to schema 3.0.0               | Types, deserialization, the D3 errors, both serializations, unit tests for every row of D3. Every `ConnectionInfo` in the workspace gets an explicit mode so the workspace builds, and the two tests of `src/bootstrap/config.rs` that load the packaged MySQL and PostgreSQL files get their new expectation (D8), because those files stop loading as soon as the mode is mandatory. Depends on: nothing. |
| T2  | DONE   | Put the mode and the CA in the connection URL     | The D4 mapping, with a unit test per mode and driver that parses the URL with the driver's own options type, plus the D5 tests. Depends on: T1. |
| T3  | DONE   | Startup checks and the warning                    | The PostgreSQL environment check (D6), the `ca_cert_path` checks and the warning (D7), with unit tests, including a file with two certificates and a file with none. Depends on: T1.    |
| T4  | DONE   | Default configurations and compose files          | D8: the comment in the two packaged files, and the compose files. The container and qBittorrent E2E workflows pass. Depends on: T1. |
| T5  | DONE   | Tests against MySQL and PostgreSQL with TLS       | D10: the fixtures, the cases and the workflow steps. Verified by running them locally and in the workflow. Depends on: T2. |
| T6  | DONE   | Documentation                                     | D9. Verified by `linter all` and by following the two worked examples in M3 and M4. Depends on: T1 to T3.                 |
| T7  | DONE   | Manual verification and the audit draft           | The scenarios below, recorded; the status of finding 01 says the fix is implemented. Depends on: T1 to T6.               |

## Commit Points

| Task | Coherent change set                                            | Commit policy                                        |
| ---- | -------------------------------------------------------------- | ---------------------------------------------------- |
| T1   | The schema change, its unit tests and the call sites it breaks | Commit after focused validation and required review. |
| T2   | The URL parameters and their unit tests                        | Commit after focused validation and required review. |
| T3   | The startup checks, the warning and their unit tests           | Commit after focused validation and required review. |
| T4   | Default configurations and compose files                       | Commit after focused validation and required review. |
| T5   | One commit for the fixtures and the first vertical slice, then one per database | Commit after the design-review checkpoint. |
| T6   | Documentation                                                  | Commit after `linter all`.                           |
| T7   | Manual verification evidence; the audit draft update           | One commit each.                                     |

For the test-producing tasks, use the `write-unit-test` skill and complete an explicit design
review after each passing test increment, before the commit: the test exposes the one causal
initial-state difference, its fixture owns only incidental mechanics, and the production Act and
the independently specified expected result stay visible. Use the prose-first
Arrange-Act-Assert comparison and record the review in the task evidence. Sign every commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/3286-database-tls-mode/ISSUE.md`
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

- 2026-12-11 12:22 UTC - Claude Code (Claude Fable 5.2) - Drafted the specification from finding
  01 of the cryptography audit. The design points were settled by reading the `sqlx` 0.8.6
  source and the tracker code at commit `f7a20180c`. Nothing was run. -
  [finding 01](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/01-database-tls-not-enforced.md)
- 2026-12-14 20:12 UTC - Claude Code (Claude Fable 5.2) - Made the draft a subissue of EPIC #3286,
  created on 2026-12-14, and renamed its folder with the EPIC prefix. - [Open Questions](#open-questions)
- 2026-12-22 17:39 UTC - Claude Code (Claude Fable 5.2) - Pointed the links at the EPIC's new
  folder in `docs/issues/open/`, after pull request #3287 moved it, including the link of the
  first entry of this log. - [EPIC.md](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md)
- 2026-12-25 12:57 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft as
  written, with both proposals (D6 and D8). Created issue #3356 and moved the specification to
  `docs/issues/open/`, which also changed the relative links of the earlier entries. The request
  to attach #3356 to #3286 as a GitHub sub-issue returned 404 for the contributor account, so
  that link is left to a maintainer. - [Decisions](#decisions)
- 2026-12-25 13:07 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3362. - PR #3362
- 2026-12-25 13:12 UTC - Claude Code (Claude Fable 5.2) - Added a D10 case after a review of pull request
  #3362: `preferred` against the server with TLS must connect encrypted. -
  `review-finding:pr-3362-f1`
- 2026-12-25 13:36 UTC - Claude Code (Claude Fable 5.2) - Limited `ca_cert_path` to one certificate after a
  second review of pull request #3362: the driver reads only the first certificate of the
  file (read in the `native-tls` 0.2.18 source, not run). Left as an open question for the
  maintainer. - `review-finding:pr-3362-f2`
- 2026-12-28 09:35 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's decision on the
  one-certificate limit (decision 5) and closed the open question: the limit is temporary, until
  a `sqlx` release loads the whole file. Added the two ways around it, the change of the trust
  rule after that upgrade, and the research behind the decision. Nothing was run. -
  [research](../../../research/20261228-database-tls-ca-certificates/README.md)
- 2026-12-28 09:48 UTC - Claude Code (Claude Fable 5.2) - Changed the specification after a third review
  of pull request #3362: the source of the table's shape, the two tests that load the packaged
  configurations, the persistence benchmark, two statements about the driver, the workflow's
  path filter, the exception to the startup-read rule, and the links from finding 01 and the
  EPIC. Nothing was run against a database. - `review-finding:pr-3362-f3` to `review-finding:pr-3362-f12`
- 2026-12-28 14:15 UTC - Claude Code (Claude Sonnet 5.6) - Implemented T1 to T7. An independent review
  agent found that a byte order mark or a `TRUSTED CERTIFICATE` block could hide a second
  certificate from the one-certificate check, that the warnings were not asserted, a false safety
  comment in a test and a wrong statement about v2 in the migration guide; all are fixed. M5 used a
  local relay instead of `tcpdump`, which needs root. The `sqlx` assumptions of the Risks section
  held: the URL carries the settings and `verify_full` works, so no ADR is needed. No retrospective:
  no material design change. - [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-28 14:20 UTC - Claude Code (Claude Sonnet 5.6) - Opened the implementation pull request #3393. - PR #3393
- 2026-12-30 08:30 UTC - Claude Code task-reviewer (Claude Sonnet 5.6) - Reviewed the whole
  specification after the merge of pull request #3393: AC1 to AC12 pass. The review fails on one
  documentation gap: `docs/security/operator-guide.md` still says that the tracker cannot require
  or verify database TLS, so the documentation checkbox stays open. -
  [reply](agent-replies/task-reviewer-pr3393-r1.json)
- 2026-12-30 08:35 UTC - Claude Code (Claude Sonnet 5.6) - Close-out after PR #3393 merged and
  closed the issue. Corrected `docs/security/operator-guide.md`, which the review found still
  describing no database TLS setting. Archived the specification to `docs/issues/closed/`. The
  test design reviews that the Commit Points section asks for were not recorded. - PR #3393
- 2026-12-30 08:34 UTC - Claude Code task-reviewer (Claude Sonnet 5.6) - Second review, of the documentation
  criterion only: the corrected operator guide agrees with the code and with `docs/database-tls.md`,
  so the criterion passes. - [reply](agent-replies/task-reviewer-pr3393-r2.json)

## Acceptance Criteria

- [x] AC1: A configuration with the `mysql` or `postgresql` driver and no `mode` does not load.
      The error says what is missing, lists the five modes, recommends `verify_full` and points
      to the documentation. The tracker exits without opening a connection.
- [x] AC2: Every row of the D3 table is rejected with the error it describes.
- [x] AC3: A `sqlite3` configuration, and a configuration without `[core.database]`, load and
      run as before, with no new field.
- [x] AC4: For each mode and each driver, the driver's parsed options hold the mode of the D4
      table, and `ca_cert_path` reaches the driver as the root certificate.
- [x] AC5: A database name that contains query-like text does not change the parsed mode, and
      `PGSSLMODE` in the environment does not change it either.
- [x] AC6: With the `postgresql` driver, the tracker does not start when `PGSSLROOTCERT`,
      `PGSSLCERT` or `PGSSLKEY` is set, and the error names the variable.
- [x] AC7: The tracker does not start when `ca_cert_path` cannot be read, or when the file does
      not hold exactly one certificate, and the error names the path.
- [x] AC8: The tracker logs one warning at startup for `disabled`, `preferred` and `required`,
      and none for `verify_ca` and `verify_full`.
- [x] AC9: Every case of the D10 tables passes against real MySQL and PostgreSQL containers, in
      the database compatibility workflow.
- [x] AC10: The packaged MySQL and PostgreSQL container configurations have no `tls` table, and
      a container started with only the driver variable exits with the AC1 error. The qBittorrent
      E2E runs for MySQL and PostgreSQL pass with an explicit mode.
- [x] AC11: `docs/database-tls.md` exists and is linked from `docs/index.md`, `docs/containers.md`
      and the migration guide. The migration guide says the change is breaking for MySQL and
      PostgreSQL installations.
- [x] AC12: Finding 01 and the EPIC's list of subissues link this issue, and the status of
      finding 01 says the fix is implemented.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo machete`
- `cargo test --doc --workspace`
- `cargo test --tests --benches --examples --workspace --all-targets --all-features`
- `cargo test -p torrust-tracker-core --features db-compatibility-tests` with
  `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST` and `TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST`
  set (needs Docker)
- The pre-push checks
- In CI: the database compatibility, container and testing workflows

Record the Rust toolchain (`rustc --version`) and the Docker version with every recorded result.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                   | Human-oriented command/steps                                                                                                              | Expected Result                                                                 | Status | Evidence                                     |
| --- | ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Upgrade without a mode                     | Start the tracker binary with a MySQL configuration that was valid before this change                                                     | It exits with the AC1 error; the message is enough to fix the file              | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | The container without a mode               | Run the built image with only `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER=mysql`, then again with the `...__TLS__MODE` variable | The first run exits with the AC1 error; the second reaches the database connection | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | MySQL with `verify_full`                   | Follow the MySQL example of `docs/database-tls.md` with a local MySQL container; then change the CA file to another CA                    | The tracker starts and announces are persisted; with the other CA it exits      | DONE   | `manual-verification-evidence.md` section V3 |
| M4  | PostgreSQL with `verify_full`              | Follow the PostgreSQL example of `docs/database-tls.md`; then change `host` to a name that is not in the certificate                      | The tracker starts; with the other name it exits                                | DONE   | `manual-verification-evidence.md` section V4 |
| M5  | The traffic is encrypted                   | With `required`, capture the database port with `tcpdump` while the tracker starts; repeat with `disabled`                                | No readable SQL with `required`; readable SQL with `disabled`                   | DONE   | `manual-verification-evidence.md` section V5 |
| M6  | The warning and the PostgreSQL environment | Start with `required` and read the log; start with `PGSSLROOTCERT` set                                                                    | One warning that the server is not verified; the second start exits (AC6)       | DONE   | `manual-verification-evidence.md` section V6 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`
  when executing these scenarios, with the actual commands, output and tracker logs. Follow the
  `handle-secrets` skill: no real password or private key goes into the evidence.
- If a scenario fails, record the failure and the diagnosis in the progress log before
  proceeding.

### Disposable Verification Scripts

None planned. The certificate setup for M3 and M4 is the worked example of the documentation,
so running it by hand is the verification.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Unit tests in `database/tls.rs`; V1 |
| AC2   | DONE                   | Unit tests in `database/tls.rs`, one per row of D3 |
| AC3   | DONE                   | Existing SQLite and no-database tests of the workspace |
| AC4   | DONE                   | `tls_url_tests` in `databases/setup.rs` |
| AC5   | DONE                   | `tls_url_tests` in `databases/setup.rs` |
| AC6   | DONE                   | Unit tests in `databases/tls.rs`; V6 |
| AC7   | DONE                   | Unit tests in `databases/tls.rs` |
| AC8   | DONE                   | Unit tests in `databases/tls.rs`; V6 |
| AC9   | DONE                   | `tests/database_tls.rs` of `torrust-tracker-core`, run locally on MySQL 8.0 and 8.4 and PostgreSQL 14, 16 and 17; the workflow runs on PR head `e76359968` (run 52521183583) passed the TLS tests on MySQL 8.0 and 8.4 and PostgreSQL 14 to 17 |
| AC10  | DONE                   | V2; tests in `src/bootstrap/config.rs`; the qBittorrent E2E runs for MySQL and PostgreSQL passed in CI on PR head `e76359968` (run 52521183640) |
| AC11  | DONE                   | `docs/database-tls.md` and the links to it |
| AC12  | DONE                   | Finding 01 and the EPIC |

## Decisions

Given by the maintainer in the agent session that wrote this specification, unless noted.

1. **Packaged container configurations (D8), 2026-12-25.** No `tls` table in
   `tracker.container.mysql.toml` and `tracker.container.postgresql.toml`, so a container user
   must also choose a mode. Not chosen: an explicit `mode = "disabled"` with a comment, which
   keeps "set one variable and it runs" but gives containers a default.
2. **PostgreSQL TLS environment variables (D6), 2026-12-25.** The tracker refuses to start when
   `PGSSLROOTCERT`, `PGSSLCERT` or `PGSSLKEY` is set. Not chosen: a warning only.
3. **The parent EPIC, 2026-12-14.** The EPIC issue was created as #3286 and this issue is its
   subissue. This decision reached this specification through the session that wrote the audit,
   not in this session.
4. **The specification, 2026-12-25.** Approved as written, which allowed creating issue #3356.
5. **One certificate in `ca_cert_path` (D7), 2026-12-28.** The tracker keeps `sqlx` 0.8.6 with
   `native-tls` and refuses a file that does not hold exactly one certificate, as a temporary
   limit. When a `sqlx` release loads every certificate of the file, the tracker upgrades and
   removes the check in the same change. Given in the agent session that wrote the
   [research](../../../research/20261228-database-tls-ca-certificates/README.md) and confirmed on the same day in the session that wrote this specification.
   Not chosen: moving `sqlx` to `rustls` now, which also needs `sqlx` 0.9. An earlier version of
   this specification named a third option, splitting the file in the tracker; the research
   showed that it cannot work with `sqlx` 0.8.6.

## Open Questions

None. The question about one certificate in `ca_cert_path` is answered by decision 5.

## Risks and Trade-offs

- **It breaks existing MySQL and PostgreSQL installations on purpose.** They do not start until
  the operator adds one line. Mitigation: the error message is complete, and the migration guide
  and the documentation page say it.
- **Assumption: the URL can carry everything.** Read in the source, not run. T2 proves it with
  the driver's own parser before anything else is built on it. If it fails, the drivers take
  typed options and an ADR records the change.
- **Assumption: `verify_full` works with the OpenSSL backend as the source says.** Finding 01
  lists it as not verified. T5 verifies it; it is the first vertical slice.
- **TLS test containers are harder than plain ones.** PostgreSQL refuses a private key that is
  group- or world-readable or not owned by its user, and MySQL with TLS disabled needs a server
  flag that differs between 8.0 and 8.4. Mitigation: the design-review checkpoint after the
  first slice, and the cases run against the workflow's version matrix.
- **A new dev-dependency (`rcgen`).** The alternative is committed fixture certificates, which
  expire and put a private key in the repository. `rcgen` stays out of the shipped binary.
- **One CA certificate only.** An operator who rotates a CA, or whose database certificates
  come from two CAs, cannot list both, and a provider's CA bundle is refused. Mitigation: the
  error and the documentation give the two ways around it (D7), and the limit ends with the
  `sqlx` upgrade. Accepted in decision 5.
- **Refusing to start on PostgreSQL environment variables may surprise an operator** whose
  environment exports them for other tools. The error names the variable and the fix. Accepted in decision 2.
- **`required` gives a false sense of safety.** It encrypts but does not stop an active
  attacker. Mitigation: the startup warning and the mode table in the documentation.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated
assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: not needed; the progress log entry of 2026-12-28 14:15 UTC says why
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no
  material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as
  a JSON reply file in the `agent-replies/` folder of the specification, named
  `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Finding: [finding 01](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/01-database-tls-not-enforced.md)
- EPIC: [EPIC.md](../../open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md) (Release Plan,
  sources S9, S10, S12, S26)
- Related finding: [finding 04](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/04-database-driver-uses-openssl.md)
- Research: [database TLS with operator-supplied CA certificates](../../../research/20261228-database-tls-ca-certificates/README.md)
- Related PRs: #3217 (the audit draft)
- [`sqlx` 0.8.6, `MySqlSslMode`](https://docs.rs/sqlx/0.8.6/sqlx/mysql/enum.MySqlSslMode.html)
- [`sqlx` 0.8.6, `PgSslMode`](https://docs.rs/sqlx/0.8.6/sqlx/postgres/enum.PgSslMode.html)
- [PostgreSQL documentation, SSL Support](https://www.postgresql.org/docs/current/libpq-ssl.html)
