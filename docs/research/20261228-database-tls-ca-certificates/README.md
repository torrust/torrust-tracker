<!-- cspell:ignore abonander atuinsh Atuin Greptime Quickwit Lemmy pgcat Vaultwarden libpq Meilisearch launchbadge mywire pgwire libmysqlclient mysqlclient Supavisor Codezup -->

# Database TLS with operator-supplied CA certificates

Research for [issue #3356](https://github.com/torrust/torrust-tracker/issues/3356), done on
2026-12-28. The question: what should the tracker do when `ca_cert_path` holds more than one CA
certificate (a bundle, for example during a CA rotation)?

- **Design A:** keep `native-tls` and refuse to start unless the file holds exactly one certificate.
- **Design B:** move `sqlx` to `rustls`, so that bundles work.

Nothing here was run. No database was started and nothing was built. "Code" means the source was
read at the linked commit or tag; "docs" means only documentation, an issue or a pull request was
read.

## Decision

Maintainer, 2026-12-28, given in the research session after reading the
[alternatives](#alternatives-compared): **alternative A now, upgrade later.** The tracker keeps
`sqlx` 0.8.6 with `native-tls` and refuses a `ca_cert_path` file that does not hold exactly one
certificate. When a `sqlx` release loads every certificate of the file, the tracker upgrades and
removes that check in the same change.

What followed from it for the
[specification of issue #3356](../../issues/closed/3356-3286-database-tls-mode/ISSUE.md), which
now records the decision (its decision 5) and has all of these points:

- Open question 1 is answered: one certificate, as a temporary limit.
- The alternative named in that question, splitting the file in the tracker, is not available
  with `sqlx` 0.8.6 and should not be listed as an option.
- The operator documentation should give the two ways around the limit for provider bundles: keep
  only the CA the server uses, or leave `ca_cert_path` unset and add the CAs to the system trust
  store.
- The documentation should say that an explicit CA file is added to the system roots today and
  will replace them after the `sqlx` upgrade.
- The upgrade itself needs its own tracked work, so the limit is not forgotten.

## Conclusion

**The evidence supports design A, as a temporary limit. It does not support B as a way to get
bundle support.** The limit has a real cost: managed database providers tell clients to use CA
bundles (see [Provider guidance](#managed-database-providers-expect-bundles)).

- The truncation is a defect of `sqlx`'s `native-tls` backend, not a limit of `native-tls`. It is
  fixed on the `sqlx` main branch ([PR 4553](https://github.com/transact-rs/sqlx/pull/4553), merged
  2026-12-17) and is in no release yet. The latest release, 0.9.1, still reads one certificate.
- Every client read here that parses the operator's CA file itself loads every certificate in it.
  The one exception found, the Atuin server, inherits the `sqlx` defect. A permanent
  one-certificate rule would be unusual. It is reasonable only until the tracker takes a `sqlx`
  release with the fix.
- B is not a small switch today. With the tracker's `sqlx` 0.8.6 and its `rustls` version,
  `verify_ca` would fail on a host name mismatch (see [`verify_ca`](#verify-ca-without-the-host-name)).
  B therefore also needs an upgrade to `sqlx` 0.9, and `rustls` rejects some certificates that
  OpenSSL accepts.
- Design A has no working variant that accepts bundles on `sqlx` 0.8.6. Both drivers take one CA
  input and call `from_pem` once, so splitting the file in the tracker would not help: the driver
  API cannot receive a second certificate.

Two points affected the specification whichever design was chosen; it now has both:

1. The fixed `sqlx` also changes the trust rule: an explicit CA file will **replace** the built-in
   roots instead of being added to them, for both backends. The specification says "adds". The
   documentation should say that this changes on the next `sqlx` upgrade.
2. The alternative in the specification's former open question 1 ("split the file in the tracker
   and add every CA") is not available with `sqlx` 0.8.6, for the reason above. The question is
   closed and the alternative removed.

## Comparison

| Project (source)                  | TLS backend for the database                     | CA input                                      | Several certificates in the input           | Custom CA versus default roots                  | Modes and default                                              | Evidence |
| --------------------------------- | ------------------------------------------------ | --------------------------------------------- | ------------------------------------------- | ----------------------------------------------- | -------------------------------------------------------------- | -------- |
| [`sqlx` 0.8.6 and 0.9.1][sx-old]  | `native-tls` or `rustls`, by Cargo feature       | One path or one PEM blob                      | `native-tls`: first only. `rustls`: all     | Added                                           | `sslmode` / `ssl-mode`; default `prefer`[^defaults]            | Code     |
| [`sqlx` main, unreleased][sx-new] | Same, plus a custom `rustls::ClientConfig`       | Same                                          | All, both backends                          | Replaces (opt in to keep built-in roots)        | Same; `require` verifies when a CA is set                      | Code     |
| [`mysql_async`][ma]               | `native-tls` or `rustls`, by Cargo feature       | List of paths or buffers, PEM or DER          | All, both backends                          | Added; `built_in_roots=false` replaces          | Flags: require, verify CA, verify identity. No TLS by default  | Code     |
| [Vector, common TLS][vec]         | OpenSSL                                          | `ca_file`, path or inline PEM                 | All                                         | Replaces (some clients opt in to system roots)  | `verify_certificate`, `verify_hostname`; both on               | Code     |
| [Vector, `postgres` sink][vecs]   | `sqlx` 0.8.6 with `rustls` (`ring`)              | `sslrootcert` in the connection string        | All (`sqlx` `rustls` rule)                  | Added                                           | `sslmode` in the connection string                             | Code     |
| [Materialize][mz]                 | OpenSSL, moving to `rustls` for PostgreSQL       | Inline PEM (`sslrootcert` bytes)              | All, both connectors                        | OpenSSL: added. `rustls`: replaces              | PostgreSQL `sslmode`                                           | Code     |
| [PgDog][pgd]                      | `rustls`                                         | One path, global or per database              | All; any unusable certificate is an error   | Replaces system roots                           | `disabled`, `prefer`, `verify_ca`, `verify_full`; `prefer`     | Code     |
| [GreptimeDB, PostgreSQL][gt]      | `rustls` (`tokio-postgres`)                      | One `ca_cert_path`                            | All                                         | Added to system roots                           | `disable`, `prefer`, `require`, `verify_ca`, `verify_full`; `prefer` | Code |
| [Atuin server][at]                | `sqlx` 0.9 with `native-tls`                     | `sslrootcert` in the database URL             | First only (`sqlx` 0.9.x rule)              | Added                                           | `sslmode` in the URL                                           | Code     |
| [Quickwit metastore][qw]          | `sqlx` 0.8 with `rustls`                         | `sslrootcert` in the metastore URI            | All (`sqlx` `rustls` rule)                  | Added                                           | `sslmode` in the URI                                           | Code     |
| [Lemmy][lm]                       | `rustls` (`diesel-async`, `tokio-postgres`)      | None                                          | Not applicable                              | Bundled `webpki-roots` only                     | TLS only when the URL has `sslmode=require`                    | Code     |
| [pgcat][pc]                       | `rustls`                                         | None ([requested][pc-issue])                  | Not applicable                              | Bundled `webpki-roots` only                     | Booleans `server_tls`, `verify_server_certificate`; both off   | Code     |
| [`postgres-native-tls`][pnt]      | `native-tls`                                     | The caller builds the connector               | The caller's choice (`from_pem` reads one)  | The caller's choice                             | `disable`, `prefer`, `require`                                 | Code     |
| [Vaultwarden][vw]                 | The C client libraries, through Diesel           | URL parameters of `libpq` / `libmysqlclient`  | All, by the [`libpq`][libpq] and [MySQL][mysql-ca] docs | The C library's rule                   | The C library's modes                                          | Docs     |

[^defaults]: `prefer` and `preferred` are the drivers' defaults in `sqlx`'s `options` modules.

Notes on the table:

- `libpq` itself documents "one or more root certificates" in `root.crt`, and MySQL documents that
  `--ssl-ca` "contains a list of trusted SSL Certificate Authorities". Bundles are what operators
  of these databases expect.
- Vector's [`postgresql_metrics` source](https://github.com/vectordotdev/vector/blob/a95afb8c281820c77e3fb974d17041442ac321dd/src/sources/postgresql_metrics.rs#L300-L310)
  is a separate OpenSSL path that uses `set_ca_file`.

### Projects not included

- **Meilisearch:** no external database.
- **SurrealDB, RisingWave, Neon:** they contain TLS code, but for their own servers, internal
  links or other services. Their database-client configuration was not read.
- **SeaORM:** a library; TLS is whatever `sqlx` does.
- **`diesel-async`:** no TLS of its own; Lemmy shows the usual pattern.
- **`tokio-postgres-rustls`:** the caller supplies the root store, so it has no rule of its own.
- **Supavisor:** written in Elixir. **Deno, InfluxDB 3, TiKV tooling, Grafana, Cloudflare:** not
  read.

## Migrations between backends

| Project     | Direction               | Reason given                                                                     | Link |
| ----------- | ----------------------- | -------------------------------------------------------------------------------- | ---- |
| Atuin       | `rustls` to `native-tls` | Fixes reports about self-signed servers, system CA loading and platform failures | [PR 3807](https://github.com/atuinsh/atuin/pull/3807), merged 2026-07-30 |
| Materialize | OpenSSL to `rustls`     | "Part of removing OpenSSL from the dependency tree"                              | [PR 40147](https://github.com/MaterializeInc/materialize/pull/40147), merged 2026-12-04; [PR 40146](https://github.com/MaterializeInc/materialize/pull/40146), open |

Atuin's PR body lists only issue numbers; the reason above is read from the titles of those
issues. Materialize's PR descriptions record the differences they measured between the two
connectors: with `sslrootcert` only those CAs are trusted, and a certificate that names the host
only in its Common Name needed a special fallback.

## The `sqlx` first-certificate defect

- **Released versions.** [0.8.6][sx-old], 0.9.0 and [0.9.1](https://github.com/transact-rs/sqlx/blob/v0.9.1/sqlx-core/src/net/tls/tls_native_tls.rs#L56)
  call `native_tls::Certificate::from_pem` once. `from_pem` reads one certificate.
- **Fix.** [PR 4553, "refactor: overhaul TLS"](https://github.com/transact-rs/sqlx/pull/4553),
  merged 2026-12-17 as [`c9fdac4`][sx-new]. It uses `Certificate::stack_from_pem` and states
  "`native-tls` now loads all certificates from an explicit root CA bundle, not just the first".
- **Release.** No release contains it: the newest tag is `v0.9.1` (2026-11-17). No release date was
  found. **Not verified:** whether it will ship as 0.9.2 or 0.10.
- **Trust change in the same PR.** An explicit root certificate now replaces the built-in roots by
  default, for both backends, to match `libpq` and `libmysqlclient`
  ([issue 4492](https://github.com/transact-rs/sqlx/issues/4492)). `sslmode=require` no longer
  ignores a configured CA.
- **`rust-native-tls`.** `stack_from_pem` exists since [0.2.16](https://github.com/sfackler/rust-native-tls/blob/master/CHANGELOG.md)
  (not on iOS), so the fix needs nothing new from that crate. The tracker already locks 0.2.18.
- The `sqlx` repository has moved to `transact-rs/sqlx`; `launchbadge/sqlx` redirects there.

A search of the `sqlx` issues and pull requests found no report of the truncation on its own; the
fix arrived with the trust-store work. **Not verified:** that no such report exists.

## Costs of `rustls` for database clients

### Protocol versions and certificate rules

- No TLS 1.0 or 1.1, and only forward-secret suites
  ([manual](https://docs.rs/rustls/0.23.46/rustls/manual/_04_features/index.html), docs).
- A self-signed certificate used both as the CA and as the server certificate is not supported by
  the default verifier (same manual). `rustls-webpki` returns
  [`CaUsedAsEndEntity`](https://github.com/rustls/webpki/blob/v/0.103.17/src/verify_cert.rs#L462)
  for a server certificate marked as a CA (code, the version the tracker locks). A user in
  [webpki issue 205](https://github.com/rustls/webpki/issues/205#issuecomment-3816413162) reports
  that a self-signed certificate marked `cA: false` verifies; not tested here.
- The Common Name is not used as a fallback for the host name; a subject alternative name is
  required (no such code found in `rustls-webpki` 0.103.13; also measured by
  [Materialize](https://github.com/MaterializeInc/materialize/pull/40146)).
  `libpq` [does fall back](https://www.postgresql.org/docs/current/libpq-ssl.html).
- Materialize reports that X.509 v1 intermediates are rejected by both libraries, and that
  v1 or SHA-1 self-signed roots are accepted by both (docs, their test, not repeated here).
- **Not verified:** whether the certificates that MySQL generates automatically pass `rustls`.
  They are [self-signed](https://dev.mysql.com/doc/refman/8.4/en/creating-ssl-rsa-files-using-mysql.html);
  the page does not settle their X.509 version or names. This needs a test before any move to
  `rustls`, because `verify_ca` and `verify_full` against a stock MySQL container depend on it.

### Root store

- With `sqlx` 0.8.6, `tls-rustls-aws-lc-rs` uses the bundled `webpki-roots`, not the system store.
  A CA installed in the system would no longer be trusted without `ca_cert_path`.
  [`sqlx` 0.9.1](https://github.com/transact-rs/sqlx/blob/v0.9.1/Cargo.toml#L105-L106) adds
  `tls-rustls-aws-lc-rs-native-roots` (system store through `rustls-native-certs`).
- `webpki-roots` is compiled in: it changes only with a new build.
- [`rustls-platform-verifier`](https://docs.rs/rustls-platform-verifier/latest/rustls_platform_verifier/)
  uses the operating system's verifier, with revocation checks. `sqlx` does not offer it as a
  feature; the author of PR 4553 explains why. It can be injected through the new
  `rustls::ClientConfig` setter.

### Crypto provider

`rustls` uses [`aws-lc-rs` by default, with `ring` as the other supported
provider](https://github.com/rustls/rustls/blob/v/0.23.46/README.md#cryptography-providers).
`sqlx`'s `tls-rustls` and `runtime-tokio-rustls` select `ring`. The tracker's servers already use
`aws-lc-rs`, so B should name `tls-rustls-aws-lc-rs`.
[Finding 04](../../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/04-database-driver-uses-openssl.md)
records this.

### Verify CA without the host name

`rustls` has no such mode. Each client writes its own verifier:

- [`sqlx` 0.8.6](https://github.com/launchbadge/sqlx/blob/v0.8.6/sqlx-core/src/net/tls/tls_rustls.rs#L293-L314)
  ignores only `CertificateError::NotValidForName`. Since `rustls` 0.23.24, a name mismatch is
  reported as `NotValidForNameContext`
  ([mapping](https://github.com/rustls/rustls/blob/v/0.23.46/rustls/src/webpki/mod.rs)), so
  `verify_ca` rejects a host name mismatch. The tracker locks `rustls` 0.23.49. The fix,
  [PR 3861](https://github.com/transact-rs/sqlx/pull/3861), is in 0.9.0 and later. Read in the
  code, not run.
- [PgDog](https://github.com/pgdogdev/pgdog/blob/78896d29b6da5ffc1241908b8d5d205553907b8f/pgdog/src/net/tls.rs),
  [GreptimeDB][gt] and [Materialize][mz] each carry their own verifier. This is code where a
  mistake silently weakens or breaks verification.

## Related reading: Sylvain Kerkour's blog

Read on 2026-12-28, chosen by title from the [blog](https://kerkour.com/blog). Opinion articles by
one author, not primary evidence. None of the five read discusses TLS to a database, operator CA
files or CA bundles, so they do not change the conclusion. What bears on design B:

- [Cryptographic Right Answers: Post-Quantum Edition](https://kerkour.com/post-quantum-cryptography-recommendations-rust)
  (2026-04-22) recommends `aws-lc-rs` for servers and notes that, as a `rustls` provider, it
  supports the hybrid key exchange `X25519MLKEM768`.
- [State of the Rust cryptography ecosystem in 2026](https://kerkour.com/rust-cryptography-ecosystem-2026)
  (2026-01-14) recommends `aws-lc-rs` for Linux servers and advises against relying on `ring`,
  citing its maintenance history. This supports naming `tls-rustls-aws-lc-rs` in B.
- [Building scalable backend services with Rust and PostgreSQL](https://kerkour.com/rust-scalable-backend-services)
  (2026-08-12) and [Docker images for Rust](https://kerkour.com/rust-docker) (2026-09-23) prefer
  `rustls` over OpenSSL for static linking, deployment and cross-compiling. The backend article
  discusses the server side of TLS.
- [Rust service hardening and production checklist](https://kerkour.com/rust-service-hardening-and-production-checklist)
  (2026-07-22) has nothing on database TLS; its images install the system `ca-certificates`.

## Managed database providers expect bundles

Official documentation, read on 2026-12-28.

- **Amazon RDS:** clients download [a PEM certificate bundle](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.SSL.html),
  global or per region, and register root CAs only. During a
  [CA rotation](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.SSL-certificate-rotation.html)
  the bundle holds both the old and the new CA, so that clients stay connected.
- **Azure Database for PostgreSQL:** clients that do not use the system store, and Linux clients,
  [combine root CA certificates into one PEM file](https://learn.microsoft.com/en-us/azure/postgresql/security/security-tls-how-to-connect),
  with at least two roots. For
  [Azure Database for MySQL](https://learn.microsoft.com/en-us/azure/mysql/flexible-server/security-tls-root-certificate-rotation)
  the combined file has three.
- **Google Cloud SQL:** with a per-instance CA, rotation
  [replaces `server-ca.pem` on each client](https://docs.cloud.google.com/sql/docs/postgres/manage-ssl-instance);
  with a shared CA there is a [regional CA bundle](https://docs.cloud.google.com/sql/docs/postgres/authorize-ssl).
  **Not verified:** how many certificates each downloaded file holds.

Under design A, an operator who follows the AWS or Azure instructions and sets `ca_cert_path` to the
provider's file is refused. The options are to cut the file down to the one CA their server uses,
or to leave `ca_cert_path` unset and add the CAs to the system trust store (in a container, a
change to the image or its mounts). The documentation of the feature should describe both.

## The crate repositories

Checked on 2026-12-28.

| Crate (locked version)            | Repository                                                                 | Finding |
| --------------------------------- | -------------------------------------------------------------------------- | ------- |
| `sqlx-core` 0.8.6                 | [`transact-rs/sqlx`](https://github.com/transact-rs/sqlx)                  | The fix is on `main`, 13 commits after `v0.9.1` including other work. No TLS regression report found in issues opened since 2026-12-10. |
| `native-tls` 0.2.18               | [`rust-native-tls/rust-native-tls`](https://github.com/rust-native-tls/rust-native-tls) | Offers `stack_from_pem`; nothing is missing for a bundle. |
| `openssl` 0.10.83                 | [`rust-openssl/rust-openssl`](https://github.com/rust-openssl/rust-openssl) | No related issue found. |
| `rustls` 0.23.49                  | [`rustls/rustls`](https://github.com/rustls/rustls)                        | Ships no root certificates by itself; the application chooses them. |
| `rustls-webpki` 0.103.17          | [`rustls/webpki`](https://github.com/rustls/webpki)                        | [Issue 205](https://github.com/rustls/webpki/issues/205) on self-signed server certificates is closed without that support. |

A query of the GitHub advisory database for these five locked versions returned no advisory.

## Other sources

Tutorials, not primary evidence. None discusses CA bundles for a database connection, so they do
not change the conclusion.

- [Software Patterns Lexicon: network security and TLS](https://softwarepatternslexicon.com/rust/networking-and-i-o-patterns/network-security-and-tls/)
  calls `rustls` the usual default for new services and `native-tls` the choice for platform
  integration.
- [Codezup: Rust TLS with rustls](https://codezup.com/rust-ssl-tls-encryption/), reached from its
  Rust category page, loads every certificate of a CA file into the `rustls` root store.
- [Rust FAQ: TLS in Rust](https://www.rustfaq.org/en/how-to-use-tlsssl-in-rust-rustls-native-tls/)
  says `rustls` bundles Mozilla's roots. That is inaccurate: roots come from a separate crate such
  as `webpki-roots`, chosen by the application or by a crate feature.

## Alternatives compared

| Alternative | Bundles | Released `sqlx` | Cost and risk |
| ----------- | ------- | --------------- | ------------- |
| **A.** `sqlx` 0.8.6, `native-tls`, refuse all but one certificate | No | Yes | Smallest change. Refuses AWS and Azure CA files. |
| **A2.** As A, but accept the file and warn | No, first certificate only | Yes | Accepts a file it does not honour; a warning is easy to miss. |
| **B.** `sqlx` 0.8.6 with `rustls` | Yes | Yes | `verify_ca` fails on a host name mismatch. Not viable. |
| **C.** `sqlx` 0.9.1 with `rustls` (`tls-rustls-aws-lc-rs-native-roots`) | Yes | Yes | `sqlx` upgrade and backend change together; stricter certificate rules; MySQL certificates untested. |
| **D.** `sqlx` git `main`, `native-tls` | Yes | No | Unreleased code. Crates published to crates.io cannot depend on it. |
| **E.** A fork of `sqlx` 0.8.6 with the fix, through `[patch.crates-io]` | Yes, in the tracker's own build | No | A fork to maintain; users of the published crates do not get the patch. |
| **F.** Wait for the `sqlx` release, then implement the issue | Yes | Yes, later | No date known. Database connections stay without an explicit TLS mode meanwhile. |

Notes:

- **D and E.** `tracker-core` inherits `publish = true` from the workspace, and
  [crates.io does not allow](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations)
  published crates to depend on code outside it. A `git` dependency needs a registry `version`,
  and the published crate uses that version, which lacks the fix.
- **C, upgrade cost.** `sqlx` 0.9 removes the `runtime-tokio-native-tls` style features (five
  packages declare one), and `query*()` takes `SqlSafeStr`, so queries built at run time need
  `AssertSqlSafe` ([changelog](https://github.com/transact-rs/sqlx/blob/v0.9.1/CHANGELOG.md)).
  `tracker-core` has two such queries in production code: `bootstrap_legacy_schema` in
  `src/databases/driver/mysql/schema_migrator.rs` and in `sqlite/schema_migrator.rs` builds
  `count_query` with `format!` and passes it to `sqlx::query_scalar`. The tests of the SQLite
  stores also build `INSERT` statements with `format!`. A text search found none in
  `persistence-benchmark`. Its minimum
  Rust version, 1.94, is below the tracker's 1.98. **Not verified:** nothing was compiled.
- **C, what it also delivers.** It would settle finding 04 (one TLS library). That is a reason to
  do it on its own merits, with tests against stock MySQL and PostgreSQL certificates first.

**Recommendation.** A now, then upgrade when a `sqlx` release has the fix and remove the check in
the same change. Choose C instead if provider bundles must work in the first release of the
feature; it is the only released route to that, apart from F.

## What remains uncertain

- When `sqlx` releases the fix, and what else that release changes.
- Whether real MySQL and PostgreSQL certificates used by operators pass `rustls`.
- Whether operators of the tracker use bundles at all. Under A they get a clear startup error.
  For a CA rotation they can leave `ca_cert_path` unset and install both CAs in the system trust
  store, which the `native-tls` backend uses (read in the code and the specification, not run).
- The behaviour of every client above was read, not run.

[sx-old]: https://github.com/launchbadge/sqlx/blob/v0.8.6/sqlx-core/src/net/tls/tls_native_tls.rs#L51-L54
[sx-new]: https://github.com/transact-rs/sqlx/blob/c9fdac4208b3dbee6fe5f35f9fa18f9f169211ca/sqlx-core/src/net/tls/mod.rs#L79-L89
[ma]: https://github.com/blackbeam/mysql_async/blob/f5fe460cc6cc29538077ca94261935ee077d069a/src/io/tls/native_tls_io.rs
[vec]: https://github.com/vectordotdev/vector/blob/a95afb8c281820c77e3fb974d17041442ac321dd/lib/vector-core/src/tls/settings.rs
[vecs]: https://github.com/vectordotdev/vector/blob/a95afb8c281820c77e3fb974d17041442ac321dd/Cargo.toml#L499
[mz]: https://github.com/MaterializeInc/materialize/blob/8a5905bce1a02fa53e73af74060f7b6e932a1d35/src/tls-util/src/lib.rs
[pgd]: https://github.com/pgdogdev/pgdog/blob/78896d29b6da5ffc1241908b8d5d205553907b8f/pgdog/src/net/tls.rs
[gt]: https://github.com/GreptimeTeam/greptimedb/blob/5d5357ea3146067c89f22289607e856bced49864/src/common/meta/src/kv_backend/rds/postgres.rs
[at]: https://github.com/atuinsh/atuin/blob/1c0ee691f91544d0debcaef1bf234ca9e5eb602d/crates/atuin-server/Cargo.toml#L58
[qw]: https://github.com/quickwit-oss/quickwit/blob/fa65761370c61d5a5ebb51a6f6d0641ef03e644c/quickwit/quickwit-metastore/src/metastore/postgres/utils.rs
[lm]: https://github.com/LemmyNet/lemmy/blob/367901fb922ecde0a38dfafa8b8e3655feed2506/crates/diesel_utils/src/connection.rs
[pc]: https://github.com/postgresml/pgcat/blob/5b038813eb14f181434ab7b5509e74d9b1fe123b/src/server.rs#L383-L425
[pc-issue]: https://github.com/postgresml/pgcat/issues/838
[pnt]: https://github.com/sfackler/rust-postgres/blob/fba8a4ba40e3bda6cdee5b821c7ebc4e4e5e5d33/postgres-native-tls/src/lib.rs
[vw]: https://github.com/dani-garcia/vaultwarden/blob/967a1c785fe1afd841329199d1ac460645185caf/Cargo.toml#L32-L33
[libpq]: https://www.postgresql.org/docs/current/libpq-ssl.html
[mysql-ca]: https://dev.mysql.com/doc/refman/8.4/en/connection-options.html#option_general_ssl-ca
