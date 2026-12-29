---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3353-3286-security-guide-for-operators/ISSUE.md
last-updated-utc: "2026-12-29 14:29"
---

# Manual Verification Evidence

## Purpose

Record the checks of the page `docs/security/operator-guide.md` against the code, the audit files
and the state of `develop`.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-25, 20:40 to 20:51; V1 was repeated for the corrected statements at 20:57.
- Artifact under test: the page `docs/security/operator-guide.md` as added by the commit
  "docs(security): [#3353] add the security guide for operators" and corrected by the commits
  "docs(security): [#3353] correct the statements of the security guide that the task review
  found unsupported" and "docs(security): [#3353] name the certificate that finding 06 leaves
  open", on a branch cut from `develop` at commit `c56dcdcf5`.
- Operating system / environment: Linux 7.0.0-56-generic, x86_64. Commands ran from the root of
  the repository checkout.
- Prerequisites and setup performed: none. No tracker was started: the page is documentation and
  the checks read files.

## Verification Processes

### V1 - Every claim has evidence

- Goal: no statement of the page without a link, and no link that does not support its statement.
- Initial state: the branch at the commit named above.
- Status: `DONE`

#### Steps Performed

The page was read statement by statement. For each statement the linked file was opened or
searched with `grep -n`. The table gives the statement, where it was checked and what was found
there.

| Statement of the page | Checked in | Found |
| --- | --- | --- |
| TLS only when a listener has a `tls_config` table | `packages/configuration/src/v3_0_0/http_tracker.rs`, `tracker_api.rs` | `tls_config: Option<TlsConfig>`; `default_tls_config()` returns `None` in both |
| TLS 1.2 and 1.3 are accepted | `packages/axum-server/src/tls.rs`, finding 03 | `RustlsConfig::from_pem_file(cert, key)` with no version setting; finding 03 says both versions are accepted by default |
| The time of the token comparison does not depend on the content; the length can be observed | `packages/axum-rest-api-server/src/v1/middlewares/auth.rs`, the cryptography inventory | `authenticate` folds `ct_eq` of `subtle` over every configured token; the inventory says "The token length is observable" |
| The token is accepted in the header and in `?token=` | the same file | `QueryParams { token }`; the header wins when both are present |
| All tokens have the same permissions | the same file | the module documentation says the label only identifies the token |
| The UDP connection ID is encrypted, depends on the address and the time, lasts 120 seconds, and its key is random on every start | `packages/udp-core/src/connection_cookie.rs`, `packages/configuration/src/v3_0_0/udp_tracker.rs` | the module documentation describes the fingerprint, the issue time and a cipher "with a random key created once per composition root"; `default_cookie_lifetime()` is `Duration::from_secs(120)` |
| A private tracker key has 32 letters and digits; random when the tracker generates it, not checked when the operator supplies it | `packages/tracker-core/src/authentication/key/peer_key.rs`, finding 08 | "A `Key` is a 32-character alphanumeric token"; `Key::random()` uses `Alphanumeric`; finding 08 says `Key::new` "checks only the length and the characters, so a supplied key can have low entropy" |
| The logs show `***` for the key in the path and for `token` | `packages/axum-server/src/request_log.rs` | `REDACTED = "***"`, `SECRET_QUERY_PARAMS = ["token"]`, and a test expects `/announce/***?...` |
| With `private = true` the UDP trackers do not start | `src/app.rs` | `should_start_udp_tracker_services` returns `!config.core.private && ...`, and a warning says UDP trackers could not start in private mode |
| The health check API has no TLS option, defaults to `127.0.0.1:1313` and repeats `public_url` | `packages/configuration/src/v3_0_0/health_check_api.rs`, finding 11 | the default address is `Ipv4Addr::LOCALHOST`, port 1313; the file has no TLS field; finding 11 says the response includes the configured `public_url` |
| The container health check calls `localhost` | `Containerfile` | `CMD /usr/bin/http_health_check http://localhost:${HEALTH_CHECK_API_PORT}/health_check` |
| Database connections: no TLS setting; TLS only when offered, plain-text fallback, no certificate check | `packages/configuration/src/v3_0_0/database.rs`, finding 01 | see V3 for the configuration; finding 01 states the driver defaults (MySQL `Preferred`, PostgreSQL `Prefer`) with S9 and S10 |
| `verify_full` is the mode that protects against someone in the middle | finding 01 | finding 01 recommends `verify_full` and cites S12 |
| Private tracker keys are stored as they are and travel in the URL path; a database leak, with dumps and backups, is an access leak | finding 08 | "they travel in the URL path"; "Anyone who can read the database, a backup or a dump can use every key"; "A database leak becomes an access leak" |
| Release images and crates are not signed | finding 10 | "Nothing is signed" |
| `on_reverse_proxy` is set per listener in `[http_trackers.network]` and takes the right-most `X-Forwarded-For` value | `packages/configuration/src/v3_0_0/http_tracker.rs`, `network.rs`, `mod.rs`, `packages/http-protocol/src/v1/services/peer_ip_resolver.rs` | `HttpTracker` has `network: Network`, which has `on_reverse_proxy: bool`; the documentation of `mod.rs` names `http_trackers.network.on_reverse_proxy`; the resolver uses `right_most_x_forwarded_for` |
| The connection from the proxy to the tracker is plain HTTP unless the listener has a `tls_config` | finding 03 | "A proxy that forwards plain HTTP to the tracker is not affected"; the tracker side uses TLS "only if the tracker listener has a `tls_config`" |
| The UDP connection ID exists against spoofed addresses and has no integrity check | finding 09 | "it exists so that a client with a spoofed" address cannot use the tracker (S14); "There is no integrity check (MAC)" |
| One example configuration binds the health check API to `0.0.0.0:1313` | `share/default/config/tracker.container.no-persistence.toml` | line 40: `bind_address = "0.0.0.0:1313"` |
| RSA and elliptic-curve certificates: deprecated after 2030, disallowed after 2035; no replacement recommended; S3 names RSA 3072 and P-384 for root certificates | finding 06 | finding 06 quotes S1 table 2 with both dates, and says that whether the S3 advice fits a self-signed test certificate is not settled |
| Example token `MyAccessToken`, example address `0.0.0.0:1212`, default address `127.0.0.1:1212` | `share/default/config/tracker.development.sqlite3.toml`, `tracker_api.rs` | the example file has both values; the default in code is `Ipv4Addr::LOCALHOST`, port 1212 |
| A token of 16 bytes or more | finding 07 | finding 07 asks for "16 bytes or more (128 bits)" and cites S18 |
| The environment variable for the token | `README.md` | `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN` is in the README |
| `connection_id_validation = "strict"` is the default; `disabled` removes the protection | `packages/configuration/src/v3_0_0/udp_tracker_server.rs` | `#[default] Strict`; the documentation of `Disabled` says it removes the timestamp window |
| The four planned changes and the gaps left for after 4.0.0 | the Release Plan of the audit EPIC | findings 01, 03 and 07, the security section and the installer pin are before the release; the other findings after it |
| The hybrid group is chosen when the client offers it, since `rustls` 0.23.49, and it was observed on a running tracker | `docs/issues/closed/3326-rustls-deprecated-apis/ISSUE.md`, finding 02, `Cargo.lock` | `Cargo.lock` has `rustls` 0.23.49; the specification of issue #3326 describes the ranking and its scenarios M2 and M3 are `DONE`; the update of 2026-12-22 in finding 02 says the preference is a default of the library version and not pinned |
| TLS 1.2 cannot use the hybrid group | finding 03 | "TLS 1.2 cannot carry the post-quantum hybrid key exchange" |
| Database connections use OpenSSL | finding 04 | "`native-tls`, which is OpenSSL on Linux" |
| Symmetric ciphers and hashes of 128 bits or more are not broken | the cryptography inventory | "not for symmetric ciphers and hashes of 128 bits or more" |
| The NIST dates, and NIST saying on 2026-12-03 that a revised timeline comes soon | the audit EPIC | "deprecate ... after 2030 and disallow them after 2035 (S1)"; "soon release a revised and more aggressive deprecation timeline (S2)" |

#### Observed Result

After the corrections recorded in "Failures and Follow-up", every statement of the page has a
link, and each link supports its statement.

Two statements of the first version of the page were out of date and were corrected before the
commit:

- The page said the tracker lists the hybrid group last and that this was not tested. Since the
  update to `rustls` 0.23.49 the server prefers it, and issue #3326 observed it.
- The page said the audit has no source for a replacement key type. Finding 06 now cites S3.

Limit of this check: the statements that cite a source of the audit (S1, S2, S3, S4, S9, S10,
S12, S14, S18) were checked against what the audit files say about that source. The external
documents were not opened again.

#### Conclusion

Met, with the limit stated above.

### V2 - Links resolve

- Goal: every relative link of the page has a target at the head of the branch.
- Initial state: the same as V1.
- Status: `DONE`

#### Steps Performed

1. From `docs/security/`, this command listed the targets of the inline links and of the
   reference definitions of the page, without fragments, and tested each with `[ -e ]`:

   ```sh
   grep -oE '\]\(([^)#]+)[^)]*\)|^\[[^]]+\]: [^ #]+' operator-guide.md \
     | sed -E 's/^\]\(//; s/\)$//; s/^\[[^]]+\]: //; s/#.*//' | sort -u \
     | while read f; do [ -e "$f" ] && echo "OK $f" || echo "MISSING $f"; done
   ```

2. `grep -n -E "^#+ .*(SSL Certificates|Caddy|Sockets)" docs/containers.md` checked the three
   headings of `containers.md` that the page links with a fragment.

#### Observed Result

Step 1 printed 33 lines, all starting with `OK`, and none with `MISSING` (run again at 21:02, on the corrected page; the first version of the page gave 31). Step 2:

```text
286:### Sockets
315:#### Caddy example
619:### SSL Certificates
```

The pre-commit gate also ran the link checker of `linter all` on the page, and it passed.

#### Conclusion

Met.

### V3 - Merged versus planned matches `develop`

- Goal: the page describes each of the four planned changes as it is at the head of `develop`.
- Initial state: `develop` at commit `c56dcdcf5` (2026-12-25), which is the base of the branch.
- Status: `DONE`

#### Steps Performed

1. `grep -n -iE "ssl|tls|mode" packages/configuration/src/v3_0_0/database.rs`
2. `grep -rn -A8 "pub struct TlsConfig" packages/configuration/src/` and
   `grep -n -iE "version|TLS1" packages/axum-server/src/tls.rs`
3. `grep -n -E "token|Query" packages/axum-rest-api-server/src/v1/middlewares/auth.rs`
4. `grep -n -i "binstall" Containerfile`

#### Observed Result

Step 1 printed nothing and exited 1: `[core.database]` has no TLS field.

Step 2: the structure has two fields, and the second command printed nothing and exited 1:

```text
packages/configuration/src/v3_0_0/tls.rs:13:pub struct TlsConfig {
packages/configuration/src/v3_0_0/tls.rs-14-    /// Path to the TLS certificate file.
packages/configuration/src/v3_0_0/tls.rs-15-    #[serde(default = "TlsConfig::default_ssl_cert_path")]
packages/configuration/src/v3_0_0/tls.rs-16-    pub ssl_cert_path: Utf8PathBuf,
packages/configuration/src/v3_0_0/tls.rs-17-
packages/configuration/src/v3_0_0/tls.rs-18-    /// Path to the TLS private key file.
packages/configuration/src/v3_0_0/tls.rs-19-    #[serde(default = "TlsConfig::default_ssl_key_path")]
packages/configuration/src/v3_0_0/tls.rs-20-    pub ssl_key_path: Utf8PathBuf,
packages/configuration/src/v3_0_0/tls.rs-21-}
```

Step 3, the relevant lines: the query parameter is still read.

```text
65:pub struct QueryParams {
66:    pub token: Option<String>,
88:    let token_from_get_param = params.token.clone();
95:        (None, Some(token_from_get_param)) => token_from_get_param,
```

Step 4: both downloads take the installer from the `main` branch, not from a release.

```text
27:RUN curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
28:RUN cargo binstall --no-confirm --locked torrust-cargo-chef@0.1.79 cargo-nextest@0.9.140
39:# `tester` does not derive from `chef`, but `cargo binstall` below can fall back to compiling
46: && curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
47: && cargo binstall --no-confirm --locked cargo-nextest@0.9.140 \
```

#### Conclusion

Met. None of the four changes is merged at that commit, and the page marks the four as planned
and states that commit.

#### Repeated at `51cbcb139` (2026-12-29)

`develop` moved after the run above: the installer pin of finding 10 was merged with pull
request #3391. Steps 1, 3 and 4 were repeated at commit `51cbcb139`, and `tls.rs` was searched again. The
database configuration has no TLS field, `TlsConfig` holds only the two paths, and the `token`
query parameter is still read. The `Containerfile` now downloads a `cargo-binstall` release
archive of the version in `ARG CARGO_BINSTALL_VERSION` and checks it with `sha256sum -c`. The
page was changed to describe the pin as merged and the other three changes as planned.

## Failures and Follow-up

The first run of V1 (20:40 to 20:51) concluded "Met" and was wrong. The task review of round 1
(`agent-replies/task-reviewer-t1-r1.json`) found statements that their links did not support.
Each was checked again, confirmed and corrected in the page, and V1 was repeated for them at
20:57; the table above has the corrected statements.

- The page named the setting `core.net.on_reverse_proxy`, which schema 3.0.0 does not have. The
  setting is `on_reverse_proxy` in `[http_trackers.network]`. The first run had checked only that
  a field of that name exists in `network.rs`, not where the configuration puts it.
- "32 random letters and digits" was true only for a key the tracker generates.
- Two sentences that cited finding 08 gave advice that its file does not give (use only HTTPS
  announce URLs; restrict who can read the database). They now state the facts of the file.
- The token comparison, the UDP connection ID and the NIST announcement were stated more
  strongly than the audit files state them.
- Two statements had no link: the example address `0.0.0.0:1212` and the plain HTTP connection
  from the proxy to the tracker.

The task review of round 2 (`agent-replies/task-reviewer-t1-r2.json`) passed and left one more
statement to correct: the page said it is not settled whether the advice of S3 fits "the
certificate of a tracker", but finding 06 says that only of the self-signed test certificate of
the documentation example. The page now names that certificate.

The note of the Caddy example in `docs/containers.md`, which the page links, named the same
removed setting; it is corrected in its own commit, "docs(containers): [#3353] name the
per-listener reverse proxy setting in the Caddy example". The documentation of `src/lib.rs`
still shows `[core.net]` with `on_reverse_proxy` and is not corrected here: it is outside the
scope of this issue.
