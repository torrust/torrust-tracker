---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - packages/configuration/src/v3_0_0/tls.rs
    - packages/axum-server/src/tls.rs
    - src/bootstrap/jobs/min_tls_version.rs
    - docs/logging.md
    - packages/configuration/docs/migrate-v2-to-v3.md
    - "issue #3357"
---

<!-- skill-link: create-adr -->

# Require TLS 1.3 by Default on the Tracker's TLS Listeners

> Amended: see [Amendments](#amendments).

## Scope

This is a repository-level decision. It changes the configuration schema (the configuration
package), the TLS setup shared by the HTTP servers (the `axum-server` package), the startup of the
application and what operators must do when they upgrade.

## Description

The HTTP tracker and the REST API can serve TLS themselves, when their listener has a `tls_config`.
Until this decision nobody had chosen which TLS versions such a listener accepts. It accepted TLS
1.2 and TLS 1.3 because of two defaults in dependencies: `axum-server` built the `rustls`
configuration with the default protocol versions, and the `tls12` feature of `rustls` was turned
on by another dependency. The cryptography audit of the tracker (EPIC #3286, finding 03) found this
by reading the sources. A test of issue #3357 then showed it at runtime: a client that offered only
TLS 1.2 completed the handshake.

It matters for two reasons:

- TLS 1.2 cannot carry the post-quantum hybrid key exchange, which is defined for TLS 1.3 only.
  Every TLS 1.2 connection stays classical, and nothing told the operator.
- Raising the minimum later would break operators' clients with no configuration change on their
  side. A major version (tracker 4.0.0, configuration schema 3.0.0) is the place for it.

## Agreement

1. **TLS 1.3 is the minimum by default.** A listener with a `tls_config` refuses a client that
   offers only TLS 1.2, during the handshake. The maintainer decided this on 2026-12-10.
2. **An operator can allow TLS 1.2 again, per listener**, with the optional field
   `min_tls_version = "1.2"` in that listener's `tls_config`. The valid values are the strings
   `"1.3"` (the default) and `"1.2"`; any other value is a configuration error. `"1.2"` means TLS
   1.2 and TLS 1.3.
3. **The option is a minimum, in each listener's `tls_config`.** It is per listener because schema
   v3 configures TLS per listener, the two listeners have different clients (BitTorrent clients the
   operator does not control, and the operator's own tools), and the reverse-proxy case concerns
   one listener. It is a minimum and not a list because `rustls` implements TLS 1.2 and TLS 1.3
   only: a minimum has exactly two values and cannot express "TLS 1.2 only".
4. **The tracker builds the final `rustls` server configuration itself.** `make_rust_tls` still
   loads the PEM files through `axum-server`. It then builds a second configuration with the chosen
   protocol versions and takes the crypto provider, the certificate resolver and the ALPN protocols
   from the first one. `rustls` fixes the protocol versions when a configuration is built, so the
   loaded one cannot be changed. The `axum-server` package declares `rustls` itself with the
   `tls12` feature, so the opt-in does not depend on another crate turning that feature on.
5. **A listener that allows TLS 1.2 says so at startup**, with one `WARN` line that carries
   `service_role`, `instance_index` and `min_tls_version`. The bootstrap job of the listener logs
   it, because the shared TLS function does not know which listener it serves.

### Alternatives Considered

- **Keep accepting TLS 1.2 by default and offer an option to refuse it.** Rejected: the default
  would stay the one that cannot use post-quantum key exchange, and most operators keep defaults.
- **Remove TLS 1.2 completely** (turn off the `tls12` feature). Rejected: some clients cannot offer
  TLS 1.3 (see the evidence below), an operator must be able to serve them, and another dependency
  turns the feature on anyway.
- **One global option for all listeners.** Rejected for the reasons of point 3.
- **A list of versions**, as `ssl_protocols` of nginx. Rejected: it allows "TLS 1.2 only", which
  nobody should configure, and gains nothing.
- **Ask `axum-server` for a loader that takes protocol versions.** Rejected for now: it depends on
  an upstream release before tracker 4.0.0, and `RustlsConfig::from_config` already is the
  supported way to pass a configuration.
- **Parse the PEM files in first-party code.** Rejected: the tracker would own code that reads the
  private key, and the builder call that needs no provider is deprecated in `rustls` 0.23.49.
- **Select the crypto provider in the same change.** Not done: it is finding 02 of the audit. The
  provider is read back from the configuration `axum-server` builds, so its selection is unchanged.

### Consequences

- Clients that cannot offer TLS 1.3 are refused until the operator sets the option. The known ones
  are the official Windows builds of aria2, clients that use the Windows system TLS on Windows 10 or
  Windows Server 2016 and 2019, clients linked against OpenSSL older than 1.1.1, and libtorrent 1.2
  built with Boost older than 1.64. Several clients are unknown, and nobody measured how much
  tracker traffic uses TLS 1.2. The evidence, with its sources and its gaps, is in
  [tls-1-3-client-support.md](../issues/closed/3357-3286-tls-1-3-default-minimum-version/tls-1-3-client-support.md)
  (the folder moves to `docs/issues/closed/` when the issue closes).
- A reverse proxy that talks TLS to the tracker must offer TLS 1.3, or the listener must allow TLS
  1.2. A proxy that talks plain HTTP to the tracker is not affected.
- No configuration file that was valid becomes invalid: the field is optional. Only the behaviour
  changes, so the migration guide has an upgrade step for it.
- There is one place where the tracker builds a `rustls` server configuration. A later change that
  selects the crypto provider or the key exchange groups is made there.
- The default goes further than RFC 9325 (BCP 195). Its section 3.1.1 says that implementations
  must support TLS 1.2, should support TLS 1.3 and, if they implement it, must prefer it. The
  tracker still supports TLS 1.2, behind the option, but does not accept it by default. This
  difference is known and wanted: it is the decision of point 1.
- A clean start may log a new warning; `docs/logging.md` lists it.

### Affected Code

- `packages/configuration/src/v3_0_0/tls.rs`: `TlsConfig::min_tls_version` and `MinTlsVersion`.
- `packages/axum-server/src/tls.rs`: `make_rust_tls`.
- `src/bootstrap/jobs/min_tls_version.rs`, used by `http_tracker.rs` and `tracker_apis.rs` in the
  same folder: the startup warning.
- `packages/axum-server/tests/tls_minimum_version.rs`: the handshake tests.

## Date

2026-12-28

## Amendments

- 2026-12-30, [issue #3357](https://github.com/torrust/torrust-tracker/issues/3357): the links to the
  specification and to its client evidence point to `docs/issues/closed/`, because the issue is done and
  its specification was archived. The decision is unchanged.

## References

- [Issue #3357](https://github.com/torrust/torrust-tracker/issues/3357) and its
  [specification](../issues/closed/3357-3286-tls-1-3-default-minimum-version/ISSUE.md).
- [EPIC #3286](https://github.com/torrust/torrust-tracker/issues/3286), the cryptography audit, and
  its [finding 03](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/03-minimum-tls-version-not-decided.md).
- [Place Process-Wide Settings in the Application Configuration Section](20261027145429_place_process_wide_settings_in_the_application_configuration_section.md):
  this setting is per listener, so it does not go in `[application]`.
- [Define the lifecycle logging convention](20261214173840_define_the_lifecycle_logging_convention.md).
- [RFC 9325](https://www.rfc-editor.org/rfc/rfc9325.html) (BCP 195), section 3.1.1.
