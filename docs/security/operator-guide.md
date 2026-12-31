---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/security/README.md
    - docs/containers.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md
    - docs/issues/closed/3326-rustls-deprecated-apis/ISSUE.md
    - SECURITY.md
---

# Security Guide for Operators

This page is for the person who runs a tracker. It says what the tracker protects with
cryptography, what it does not protect, how to set it up securely, and which gaps are known and
not fixed yet.

It comes from the [cryptography audit][audit] of December 2026. Every statement links to the
code, to a finding of that audit, or to one of the audit's [sources][sources] (cited as S1, S2
and so on).

> **State of this page:** it describes the `develop` branch at commit `494ee26ed` (2026-12-30),
> and the TLS version of the listeners at commit `ecf0d677d` (2026-12-30).
> One change is decided for the next major release (4.0.0) and is **not merged yet**. It
> is marked "Planned before 4.0.0" and listed in [Planned before 4.0.0](#planned-before-400).

To report a vulnerability, follow [`SECURITY.md`](../../SECURITY.md). Do not open a public issue.

## What the Tracker Protects

| What                          | How                                                                                                                                                   | Evidence                                                                                                                                              |
| ----------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| HTTP tracker traffic          | TLS, only when the listener has a `tls_config` table. Only TLS 1.3 is accepted, unless `min_tls_version = "1.2"` allows TLS 1.2 too                                                                    | [`tls.rs`][code-tls], [`http_tracker.rs`][code-http-tracker], [finding 03][f03]                                                                       |
| REST API traffic              | TLS, only when `[http_api]` has a `tls_config` table, with the same minimum version                                                                                                 | [`tracker_api.rs`][code-tracker-api]                                                                                                                  |
| REST API access               | An access token that the operator defines. The time of the comparison does not depend on the content of the token; its length can still be observed                                     | [`auth.rs`][code-auth], [inventory][inventory]                                                                                                        |
| UDP tracker, spoofed sources | Endpoint-bound 64-bit connection IDs, strict by default, with bounded key rotation | [ID service][code-cookie], [finding 09][f09], S14 |
| Access to a private tracker   | With `private = true`, an HTTP announce needs a key of 32 letters and digits. A key that the tracker generates is random; a key that the operator supplies is not checked for randomness ([finding 08][f08]) | [`peer_key.rs`][code-peer-key]                                                                                                                        |
| Secrets in the request logs   | The logs show `***` in place of the key in the path and of the `token` query parameter                                                                | [`request_log.rs`][code-request-log]                                                                                                                  |

## What the Tracker Does Not Protect

- **Announces and scrapes over UDP are not encrypted.** The UDP tracker protocol defines no
  encryption (S14). Anyone on the network path can read the info-hashes and the addresses of the
  peers.
- **Announces and scrapes over plain HTTP are not encrypted.** An HTTP tracker listener has no
  TLS unless you add a `tls_config` table ([`http_tracker.rs`][code-http-tracker]).
- **A private tracker has no UDP.** With `private = true` the UDP trackers do not start: the
  UDP tracker does not support private access ([`src/app.rs`][code-app]).
- **The health check API has no TLS option** ([finding 11][f11]). Its response includes the
  `public_url` of each service.
- **A database connection is protected only as far as the TLS mode you choose.** For MySQL and
  PostgreSQL only `verify_full` verifies both the certificate chain and the host name of the server
  ([database-tls.md](../database-tls.md), [finding 01][f01]). SQLite, the default driver, has no
  network connection.
- **The keys of a private tracker are stored as they are** in the database, and they travel in
  the path of the announce URL ([finding 08][f08]). Anyone who can read the database or a backup
  can use every key.
- **All REST API tokens have the same permissions** ([`auth.rs`][code-auth]). The token is also
  accepted in the URL (`?token=`), where it can end up in the logs of proxies and browsers
  ([finding 07][f07]).
- **Release images and crates are not signed** ([finding 10][f10]).

## How to Set It Up Securely

### 1. Serve the HTTP Tracker and the REST API over HTTPS

There are two ways:

- **TLS in the tracker.** Add a `tls_config` table with `ssl_cert_path` and `ssl_key_path` to
  each `[[http_trackers]]` listener and to `[http_api]`. The steps are in
  [containers.md, SSL Certificates](../containers.md#ssl-certificates). A client that offers only
  TLS 1.2 is refused. If you need those clients, set `min_tls_version = "1.2"` in the `tls_config`
  of that listener; the tracker then logs a warning at startup ([`tls.rs`][code-tls-config]).
- **TLS in a reverse proxy.** The proxy holds the certificate and forwards the requests to the
  tracker. An example is in
  [containers.md, Caddy example](../containers.md#caddy-example). Two things to know:
  - Set `on_reverse_proxy = true` in the `network` table of an HTTP tracker listener
    (`[http_trackers.network]`) only when that listener really is behind a proxy
    ([`http_tracker.rs`][code-http-tracker], [`network.rs`][code-network]). With it, the tracker
    takes the peer address from the right-most value of the `X-Forwarded-For` header
    ([`peer_ip_resolver.rs`][code-peer-ip]). The tracker does not check that the request came
    from the proxy, so a client that reaches the listener directly could write that header itself
    and announce any address as a peer. Before you enable the setting, make the port of that
    listener reachable only from the proxy: bind or publish it on a private interface, not on
    `0.0.0.0`. The setting is per listener: schema 3.0.0 has no `core.net.on_reverse_proxy`.
  - The connection from the proxy to the tracker is plain HTTP, unless that listener also has a
    `tls_config`. With one, the proxy must offer TLS 1.3 to the tracker, or the connection is
    refused by default ([finding 03][f03]).

About the certificate:

- The tracker loads the certificate you give it. The key type is your choice.
- RSA and elliptic-curve certificates are deprecated after 2030 and disallowed after 2035 by
  NIST (S1, table 2). The audit does not recommend a replacement key type yet. The NSA advisory
  names RSA 3072 and P-384 for root certificates (S3); whether that advice fits the self-signed
  test certificate of the documentation example is not settled ([finding 06][f06]).

On a private tracker the key is part of the announce URL ([finding 08][f08]). Over plain HTTP,
anyone on the network path can read it.

### 2. Protect the REST API

- **Replace the example token.** The example configurations use `MyAccessToken`. Create a random
  token of 16 bytes or more ([finding 07][f07], S18):

  ```sh
  gpg --armor --gen-random 1 16
  ```

- **Keep the token out of the configuration file.** Pass it with the environment variable
  `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN`, as the
  [README](../../README.md) shows.
- **Send the token in the `Authorization` header, never in the URL** ([`auth.rs`][code-auth],
  [finding 07][f07]):

  ```sh
  curl -H "Authorization: Bearer <token>" https://<host>:1212/api/v1/stats
  ```

- **Bind the API to a private interface.** Every token gives full access. The default address
  in the code is `127.0.0.1:1212` ([`tracker_api.rs`][code-tracker-api]), but the example
  configurations use `0.0.0.0:1212`
  ([`tracker.development.sqlite3.toml`](../../share/default/config/tracker.development.sqlite3.toml)). In a container, publish the port on a private host address,
  for example `--publish 127.0.0.1:1212:1212/tcp`
  ([containers.md, Sockets](../containers.md#sockets)).

### 3. Keep the Health Check API Private

- Leave it on its default address, `127.0.0.1:1313`
  ([`health_check_api.rs`][code-health-check]), and do not publish its port. The health check of
  the container image calls it on `localhost` inside the container
  ([`Containerfile`](../../Containerfile)). One example configuration,
  [`tracker.container.no-persistence.toml`](../../share/default/config/tracker.container.no-persistence.toml),
  binds it to `0.0.0.0:1313`.
- Do not put a key in the `public_url` of a service. The health check response repeats that URL
  ([finding 11][f11]).

### 4. Protect the Database

- **SQLite:** there is no network connection. Protect the database file and its backups.
- **MySQL and PostgreSQL:** set `mode` in the `[core.database.tls]` table. It is mandatory and has
  no default ([finding 01][f01]). Use `verify_full`: it is the only mode that protects against
  someone in the middle (S12). `preferred` can fall back to plain text, and `required` encrypts but
  does not verify the server. The modes, the CA file and worked examples are in
  [database-tls.md](../database-tls.md).
- **Private trackers:** the keys are stored as they are, so a leak of the database is a leak of
  the access to the tracker ([finding 08][f08]). That includes its dumps and its backups.

### 5. Keep UDP Connection ID Validation On

Leave `connection_id_validation = "strict"`, which is the default
([`udp_tracker_server.rs`][code-udp-server]). A connect reply carries an opaque 64-bit ID
bound to the client IP address and UDP source port. A change of endpoint requires a new
connect. Strict validation refuses invalid IDs on announce and scrape. Disabled validation
still records failures and permits the action. Both modes drop requests on local overload
without sending a reply or charging the client an invalid ID.

Set [`cookie_lifetime`][code-udp-tracker] on each UDP listener. Its existing duration format stays the same.
The minimum is one second and the largest supported duration is 335,533 seconds.
The fixed quantum is one second. The default of 120 seconds gives more than 120 and at most 121 seconds of validity.
For a fractional lifetime, round up to seconds and add one second for the upper bound.
The refusal reads `Invalid or expired connection id: send a new connect request`. Restarting the process invalidates outstanding IDs.

Keep connect, announce and scrape on the same process behind a load balancer.
Listeners in one process share keys and one monotonic clock. The receiving listener
applies its own lifetime. Use a consistent policy if traffic moves between sockets.

The tracker rounds the longest lifetime up to seconds and adds one second for key
retirement. Call that duration G. Each active key rotates after 33,554,432 operations
or the greater of one hour and G, whichever comes first. The retiring key can still
verify outstanding IDs through their original window. The process prepares the next
key in the background.

The process admits a burst of 1,024 UDP ID operations. Its refill rate is
33,553,407 divided by the longest lifetime rounded up to seconds plus one,
rounded down to whole operations per second. The default 120 seconds gives
277,300/s. One listener at 3,600 seconds limits every listener to 9,317/s.
Startup warns below the default rate. Check all listener settings before
upgrading. Lifetimes outside 1 to 335,533 seconds fail configuration so
the service can sustain at least 100 operations per second. Bound incoming traffic upstream. Budget exhaustion can look like packet loss.

Enable `tracker_usage_statistics = true` on each UDP listener you want to monitor.
Statistics are off by default. Watch `udp_tracker_server_requests_discarded_total`
for local drops, including ID service refusals and packets from port zero.
The UDP debug log records the reason and request ID. Rate limits clear as credit
returns. A standby key warning includes the cause and starts background retries.
If rotation falls due before a replacement is ready, the tracker drops every UDP
request. The worker reports this outage at error level within a minute, at its
next retry. Check system randomness. Rotation resumes automatically when the key
becomes available. A maintenance stop requires a restart.

The tracker uses LRW with Blowfish and HMAC-SHA-256 over the endpoint. Its table lookups can
leak timing to a local observer. The package also offers MAC constructions for
applications that require them ([finding 09][f09]).

## Planned Before 4.0.0

Decided by the maintainer on 2026-12-10 ([release plan][release-plan]). **Not merged at the
commit this page describes.** The details can change until it is merged.

| Change                                                                                             | What it means for you                                                                                    | Finding           |
| -------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- | ----------------- |
| The REST API stops accepting the token in the `token` query parameter                              | Only the `Authorization` header works                                                                    | [finding 07][f07] |

Three other changes of the release plan are already merged:

- The database TLS `mode` is mandatory for MySQL and PostgreSQL
  ([Protect the Database](#4-protect-the-database)). An installation that uses one of those drivers
  must choose a mode before it upgrades
  ([migration guide](../../packages/configuration/docs/migrate-v2-to-v3.md)).
- TLS 1.3 is the default minimum version of the HTTP tracker and REST API listeners
  ([Serve the HTTP Tracker and the REST API over HTTPS](#1-serve-the-http-tracker-and-the-rest-api-over-https)).
  Before you upgrade, decide for each listener whether it must still accept TLS 1.2
  ([migration guide](../../packages/configuration/docs/migrate-v2-to-v3.md)).
- The container build installs a fixed version of the `cargo-binstall` installer and checks its
  SHA-256 checksum ([`Containerfile`][code-containerfile], [finding 10][f10]). It protects the build
  of the release image, and you have nothing to do.

## Known Gaps

These wait until after 4.0.0 ([release plan][release-plan]). The audit judged that none can be
used remotely against a default installation: each one needs a position on the network path,
read access to the database, a compromised third-party repository, or a future quantum computer.
That judgement is the audit author's, from reading the code.

| Gap                                                                                                    | Finding           |
| ------------------------------------------------------------------------------------------------------ | ----------------- |
| The post-quantum hybrid key exchange is preferred only by a default of the TLS library, not by the tracker's code | [finding 02][f02] |
| Database connections use a second TLS library (OpenSSL), with its own settings                          | [finding 04][f04] |
| MySQL without TLS protects the password only with RSA                                                   | [finding 05][f05] |
| The documentation examples create RSA-2048 certificates                                                 | [finding 06][f06] |
| The keys of a private tracker are stored as they are                                                    | [finding 08][f08] |
| Base images and GitHub Actions are referenced by tag, and releases are not signed                       | [finding 10][f10] |
| The health check API has no TLS option                                                                  | [finding 11][f11] |

## Post-Quantum Position

A quantum computer that is large enough breaks RSA and elliptic-curve cryptography. It does not
break the symmetric ciphers and hashes of 128 bits or more (S1, section 4.1.3). For the tracker
this means:

- **TLS key exchange (the urgent part).** Traffic recorded today can be decrypted later (S1).
  The tracker's TLS library supports the hybrid group `X25519MLKEM768` (S4), which adds a
  post-quantum algorithm to a classical one. Since the update of the library to `rustls`
  0.23.49, the tracker chooses that group whenever the client offers it, and a classical group
  for the other clients. This was observed on a running tracker ([issue #3326][i3326]). The
  preference is a default of the library version and the tracker has no setting for it, so a
  later change of the dependency could undo it ([finding 02][f02]).
- **TLS 1.2.** A TLS 1.2 connection cannot use the hybrid group, which exists only for TLS 1.3
  (S4, [finding 03][f03]). The listeners refuse TLS 1.2 by default.
- **Certificates.** They are still classical (RSA or elliptic curves). A forged certificate needs
  a quantum computer at the time of the connection, so this is less urgent than key exchange.
  The audit did not verify that any public certificate authority issues post-quantum
  certificates, or that the tracker can load one ([finding 06][f06]).
- **Database connections.** Their post-quantum behaviour depends on the OpenSSL version in the
  container image, not on the tracker ([finding 04][f04]).
- **UDP connection IDs, API tokens and tracker keys.** They use no RSA and no elliptic curves,
  so nothing changes for them ([inventory][inventory]).

The dates in use are those of NIST IR 8547: quantum-vulnerable algorithms are deprecated after
2030 and disallowed after 2035 (S1). On 2026-12-03 NIST said it will soon release a revised
and more aggressive timeline (S2). What the project waits for is in the audit's [watch list][watch-list].

[audit]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
[sources]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md#sources
[release-plan]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md#release-plan
[watch-list]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md#watch-list
[inventory]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md
[f01]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/01-database-tls-not-enforced.md
[f02]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md
[f03]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/03-minimum-tls-version-not-decided.md
[f04]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/04-database-driver-uses-openssl.md
[f05]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/05-database-authentication-pulls-rsa-and-md5.md
[f06]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/06-documentation-recommends-rsa-2048-certificates.md
[f07]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/07-rest-api-token-recommendations.md
[f08]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/08-http-tracker-keys-stored-in-plain-text.md
[f09]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md
[f10]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/10-build-and-release-supply-chain.md
[f11]: ../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/11-health-check-api-has-no-tls.md
[i3326]: ../issues/closed/3326-rustls-deprecated-apis/ISSUE.md
[code-tls]: ../../packages/axum-server/src/tls.rs
[code-tls-config]: ../../packages/configuration/src/v3_0_0/tls.rs
[code-http-tracker]: ../../packages/configuration/src/v3_0_0/http_tracker.rs
[code-tracker-api]: ../../packages/configuration/src/v3_0_0/tracker_api.rs
[code-health-check]: ../../packages/configuration/src/v3_0_0/health_check_api.rs
[code-network]: ../../packages/configuration/src/v3_0_0/network.rs
[code-udp-tracker]: ../../packages/configuration/src/v3_0_0/udp_tracker.rs
[code-udp-server]: ../../packages/configuration/src/v3_0_0/udp_tracker_server.rs
[code-auth]: ../../packages/axum-rest-api-server/src/v1/middlewares/auth.rs
[code-request-log]: ../../packages/axum-server/src/request_log.rs
[code-containerfile]: ../../Containerfile
[code-cookie]: ../../packages/udp-connection-id/README.md
[code-peer-key]: ../../packages/tracker-core/src/authentication/key/peer_key.rs
[code-peer-ip]: ../../packages/http-protocol/src/v1/services/peer_ip_resolver.rs
[code-app]: ../../src/app.rs
