# Finding 01 - Database connections do not require or verify TLS

| Field           | Value                                                      |
| --------------- | ---------------------------------------------------------- |
| Priority        | High (author's proposal)                                   |
| Type of fix     | Our change: configuration and connection URL               |
| Quantum-related | No. It is a classical gap                                  |
| Status          | Specified, not implemented: [issue #3356](https://github.com/torrust/torrust-tracker/issues/3356), [specification](../../3356-3286-database-tls-mode/ISSUE.md). Scheduled before the release |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The tracker builds the MySQL and PostgreSQL connection URL with no TLS setting, and the
configuration has no field for one. The driver then uses its default mode: TLS only when the
server offers it, with a fallback to plain text, and without verifying the server certificate.

## Where

- `packages/configuration/src/v3_0_0/database.rs:74-87`: `network_connection_url` sets user,
  password, host, port and database name. Nothing else.
- `packages/tracker-core/src/databases/driver/mysql/mod.rs:34`: the driver parses that URL with
  `MySqlConnectOptions::from_str`.
- Driver defaults: MySQL `Preferred`, PostgreSQL `Prefer` (S9, S10).

## Risk

Someone on the network path between the tracker and the database can read or change the
traffic, including the password exchange. It applies when the database is on another host or on
a network shared with other machines. The default driver is SQLite, which has no network
connection, so only operators who chose MySQL or PostgreSQL are affected.

## Decided

- **Handled in public, as hardening** (maintainer, 2026-12-10). The tracker code is public and
  the gap is evident from reading it. The maintainer's criterion: only vulnerabilities that are
  not easy to detect by asking an AI model to analyse the code are kept confidential. The
  [vulnerability-remediation process](../../../../security/vulnerability-remediation.md)
  states its own scope differently: a vulnerability received through the coordinated-disclosure
  channel when the finding is not already public. This finding did not arrive through that
  channel. See the [release plan](../EPIC.md#release-plan) for where the decisions were given.
- **`mode` is mandatory, with no default** (maintainer, 2026-12-10). Nobody is insecure by
  accident, and nobody is forced into certificates: the operator must choose. `verify_full` as
  the default was considered and not chosen, because it forces a certificate setup on every
  operator at upgrade time; keeping `preferred` was rejected because the insecure choice stays
  silent. The maintainer also notes that setting up database TLS is easier than it used to be,
  now that an AI assistant can guide the operator through it.
- **The change goes into configuration schema 3.0.0, before the next major tracker release**
  (maintainer, 2026-12-10). The configuration schema and the tracker have separate version
  numbers: the schema is `3.0.0` (`packages/configuration/src/lib.rs:41`), and the maintainer
  says the next major tracker version is 4.0.0, which runs with schema 3.0.0. Operators then
  break once, when they move from schema 2.0.0. Only those already running a pre-release with
  MySQL or PostgreSQL see a second break. Note: at commit `5664eb176` `Cargo.toml` says
  `3.0.0-develop` and the last tag is `v3.0.0-rc.1`.
- **It is done before the release** (maintainer, 2026-12-10); the EPIC's release plan lists
  what else is. The other findings wait for the
  following releases, so the release is not delayed. This one goes first because a mandatory
  field is a breaking configuration change and could not be added in a minor schema version
  later.

## Ideas for the fix

1. Add a `tls` table to `[core.database]`, required for MySQL and PostgreSQL:

   ```toml
   [core.database.tls]
   mode = "verify_full"
   ca_cert_path = "/etc/torrust/tracker/db-ca.pem"
   ```

   - Modes: `disabled`, `preferred`, `required`, `verify_ca`, `verify_full`. One set of names
     for both drivers, mapped to each driver's own modes.
   - `mode` is mandatory. `ca_cert_path` is optional. Without it the system trust store is used with
     the current `native-tls` backend; [finding 04](04-database-driver-uses-openssl.md) explains
     how that changes with `rustls`.
   - A `tls` table with the SQLite driver is a configuration error.

2. Pass it through the connection URL, so the configuration package stays free of `sqlx`. The
   parameter names were read in the `sqlx` 0.8.6 source (`src/options/parse.rs` of each driver):
   `ssl-mode` and `ssl-ca` for MySQL, `sslmode` and `sslrootcert` for PostgreSQL.

3. No default mode: see [Decided](#decided). The tracker refuses to start with MySQL or
   PostgreSQL until the operator writes a `mode`.
   - The error message must say what is missing, list the modes, recommend `verify_full`, and
     link to the documentation section.
   - Log a warning at startup when the chosen mode does not verify the server.
   - It is a breaking configuration change: existing MySQL and PostgreSQL setups do not start
     until the line is added. The upgrade notes of the release that carries it must say so.
   - Our compose examples, default configurations and test containers each get an explicit
     mode. The specification of issue #3356 decides differently for the two packaged container
     configurations: they carry no `tls` table, so a container user also chooses a mode (its
     decision 1, maintainer, 2026-12-25).

4. Tests:
   - Unit tests for the URL of each mode.
   - An integration test with a TLS-enabled database container: `verify_full` connects with the
     right CA, and fails with a wrong CA or a wrong host name.
   - `required` fails against a server without TLS, which proves there is no fallback.

5. Documentation: a section on database TLS in the configuration reference and the container
   guide.

Left out on purpose: client certificates (mutual TLS), and the move to `rustls`
([finding 04](04-database-driver-uses-openssl.md)), which does not block this fix.

## Evidence

- S10: `Prefer` is the PostgreSQL default in `sqlx`. S9: `Preferred` is the MySQL default and
  falls back to plain text.
- S12, table 32.1: `prefer` gives no protection against a man in the middle; `verify-full` is
  the recommended mode.
- S26, section 2.1, tenet 2: all communication is secured regardless of network location, and
  network location alone does not imply trust. This is the reason not to treat a private or
  container network as safe by default.

## Not verified

- Whether `verify_full` behaves the same with the current OpenSSL backend and with `rustls`.
- How loopback, private and container networks differ in practice is the author's reasoning,
  not taken from a source: on loopback an attacker who can read the traffic already controls
  the host, so TLS adds little there.
