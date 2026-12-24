---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3326-rustls-deprecated-apis/ISSUE.md
last-updated-utc: "2026-12-23 17:53"
---

# Manual Verification Evidence

## Purpose

Record what a running tracker negotiates in a TLS handshake before and after the `rustls` update of
issue #3326, and that an HTTPS announce still works.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-22, 16:53 (V1 and V2), 17:29 (V3) and 18:54 (V4).
- Artifacts under test: two debug builds of the `torrust-tracker` binary (`cargo build --bin
  torrust-tracker`, stable Rust toolchain, `rustc 1.100.1`), from the branch of this issue:
  - `tracker-0.23.47`: the tree of the commit "test(axum-server): [#3326] use aws-lc-rs as the rustls
    provider in tests", where `Cargo.lock` has `rustls` 0.23.47.
  - `tracker-0.23.49`: the tree of the commit "chore(deps): [#3326] update rustls from 0.23.47 to
    0.23.49".
- Operating system / environment: Linux 7.0.0-48-generic, x86_64. Client tools: OpenSSL 3.5.5 and
  curl 8.18.0 (built with OpenSSL 3.5.5).
- Prerequisites and setup performed: the script [probe-tls-handshake.sh](probe-tls-handshake.sh)
  in this folder, and the configuration below. The certificate and key are the test fixtures of
  `packages/axum-rest-api-server`. In this document `<repo>` is the repository checkout and
  `<scratch>` a temporary directory outside it. The database file was deleted before each run.

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"

[core]
listed = false
private = false

[core.database]
driver = "sqlite3"
path = "<scratch>/db/sqlite3.db"

[[http_trackers]]
bind_address = "127.0.0.1:27582"

[http_trackers.tls_config]
ssl_cert_path = "<repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem"
ssl_key_path = "<repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-key.pem"

[http_api]
bind_address = "127.0.0.1:27583"

[http_api.access_tokens]
admin = "MyAccessToken"

[health_check_api]
bind_address = "127.0.0.1:27584"
```

## Verification Processes

One run of the script per binary, one after the other. Each line carries the wall-clock time and the
seconds of `/proc/uptime`, which is monotonic; the script also prints which binary the process runs
and which process listens on the HTTPS port.

V1 and V2 ran the first version of the script, which makes three handshakes and one announce. V3
ran the second version, which adds probes P5 to P7 and the count of `ClientHello` messages. V4 ran
the third version, which also has time limits and stops on a failure. The script changed again after
V4; [Failures and Follow-up](#failures-and-follow-up) records each change and its runs. The part
that makes the handshakes did not change. The probes are:

- P1: the client offers `X25519` first and `X25519MLKEM768` second.
- P2: the client offers `X25519` only.
- P3: the client offers the OpenSSL 3.5.5 defaults.
- P4: an HTTPS announce with `curl`.
- P5: the client offers `X25519`, `P-256` and `P-384` (`secp384r1`), in that order.
- P6: the same as P5, in TLS 1.2.
- P7: the client offers `X25519` and `P-256`.

`openssl s_client` prints `Negotiated TLS1.3 group` for the hybrid group and `Peer Temp Key` for a
classical one. Two `ClientHello` messages in one handshake mean that the server answered the first
with a `HelloRetryRequest`, one extra round trip.

### V1 - A TLS tracker still serves after the update (M1)

- Goal: the handshake succeeds and the tracker answers an HTTPS announce with `rustls` 0.23.49.
- Initial state: no tracker running; the three ports free.
- Status: `DONE`

#### Steps Performed

1. `probe-tls-handshake.sh <scratch>/tracker-0.23.49 <scratch>/tracker.toml <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem 27582 27584`

#### Observed Result

```text
== tracker-0.23.49 started 16:53:30.863, uptime 31982.77 s
   pid 1100357 runs tracker-0.23.49
   listener on 27582: pid=1100357
-- P1 classical first, hybrid offered (16:53:31.164, uptime 31983.07 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:X25519MLKEM768
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
-- P2 classical only (16:53:31.172, uptime 31983.08 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
-- P3 OpenSSL defaults (16:53:31.181, uptime 31983.09 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
-- P4 announce (16:53:31.189, uptime 31983.10 s): curl --cacert <ca-cert> https://127.0.0.1:27582/announce?...
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
http_code=200
== stopped 16:53:31.249, uptime 31983.16 s
```

The tracker log of this run has one `ERROR` record, also present in the run with 0.23.47: `failed
to verify TLS certificate: invalid peer certificate: UnknownIssuer`. It comes from the tracker's
own health check of its HTTPS tracker, which does not trust the self-signed test certificate.

#### Conclusion

Met. The certificate verified (`Verify return code: 0 (ok)`) in the three handshakes, and the
announce returned HTTP 200 with a bencoded response.

### V2 - The negotiated group before and after the update (M2)

- Goal: with `rustls` 0.23.49 the server chooses `X25519MLKEM768` when the client offers it after
  `X25519`, and `X25519` when the client offers nothing else.
- Initial state: no tracker running; the three ports free.
- Status: `DONE`

#### Steps Performed

1. Baseline: `probe-tls-handshake.sh <scratch>/tracker-0.23.47 <scratch>/tracker.toml <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem 27582 27584`
2. `sleep 1`
3. The run of V1, with `tracker-0.23.49`.

#### Observed Result

Baseline, `rustls` 0.23.47:

```text
== tracker-0.23.47 started 16:53:29.461, uptime 31981.37 s
   pid 1100060 runs tracker-0.23.47
   listener on 27582: pid=1100060
-- P1 classical first, hybrid offered (16:53:29.761, uptime 31981.67 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
-- P2 classical only (16:53:29.770, uptime 31981.68 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
-- P3 OpenSSL defaults (16:53:29.779, uptime 31981.69 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
-- P4 announce (16:53:29.788, uptime 31981.70 s): curl --cacert <ca-cert> https://127.0.0.1:27582/announce?...
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
http_code=200
== stopped 16:53:29.849, uptime 31981.76 s
```

After the update: the output in V1.

| Probe                                  | `rustls` 0.23.47 | `rustls` 0.23.49 |
| -------------------------------------- | ---------------- | ---------------- |
| P1: `X25519` first, then the hybrid    | `X25519`         | `X25519MLKEM768` |
| P2: `X25519` only                      | `X25519`         | `X25519`         |
| P3: OpenSSL defaults                   | `X25519MLKEM768` | `X25519MLKEM768` |

#### Conclusion

Met. Of these three probes only P1 changes: the server now prefers the hybrid group over the
client's order. No probe here offers `secp384r1` without the hybrid group, so V2 does not show the
second tier of the `rustls` ranking; V3 does.

### V3 - The negotiated group without the hybrid group (M3)

- Goal: with `rustls` 0.23.49 the server chooses `secp384r1` for a client that lists it after
  `X25519` and does not offer the hybrid group, and `X25519` for a client that lists neither.
- Initial state: no tracker running; the three ports free (`ss -ltnH`). The same two binaries,
  configuration and ports as V1 and V2.
- Status: `DONE`

#### Steps Performed

1. `probe-tls-handshake.sh <scratch>/tracker-0.23.47 <scratch>/tracker.toml <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem 27582 27584`
2. `sleep 1`
3. `probe-tls-handshake.sh <scratch>/tracker-0.23.49 <scratch>/tracker.toml <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem 27582 27584`

#### Observed Result

`rustls` 0.23.47:

```text
== tracker-0.23.47 started 17:29:51.213, uptime 34163.12 s
   pid 1497695 runs tracker-0.23.47
   listener on 27582: pid=1497695
-- P1 classical first, hybrid offered (17:29:51.536, uptime 34163.45 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P2 classical only (17:29:51.560, uptime 34163.47 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P3 OpenSSL defaults (17:29:51.575, uptime 34163.49 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P5 no hybrid, secp384r1 last (17:29:51.589, uptime 34163.50 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256:P-384
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P6 no hybrid, secp384r1 last, TLS 1.2 (17:29:51.603, uptime 34163.51 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_2 -groups X25519:P-256:P-384
New, TLSv1.2, Cipher is ECDHE-RSA-AES256-GCM-SHA384
Peer Temp Key: X25519, 253 bits
ClientHello messages sent: 1
-- P7 no hybrid, no secp384r1 (17:29:51.616, uptime 34163.53 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P4 announce (17:29:51.629, uptime 34163.54 s): curl --cacert <ca-cert> https://127.0.0.1:27582/announce?...
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
http_code=200
== stopped 17:29:51.692, uptime 34163.60 s
```

`rustls` 0.23.49:

```text
== tracker-0.23.49 started 17:29:52.705, uptime 34164.62 s
   pid 1498295 runs tracker-0.23.49
   listener on 27582: pid=1498295
-- P1 classical first, hybrid offered (17:29:53.163, uptime 34164.93 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:X25519MLKEM768
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
ClientHello messages sent: 2
-- P2 classical only (17:29:53.309, uptime 34164.94 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P3 OpenSSL defaults (17:29:53.449, uptime 34164.95 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P5 no hybrid, secp384r1 last (17:29:53.598, uptime 34164.97 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256:P-384
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: ECDH, secp384r1, 384 bits
Verify return code: 0 (ok)
ClientHello messages sent: 2
-- P6 no hybrid, secp384r1 last, TLS 1.2 (17:29:53.751, uptime 34164.98 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_2 -groups X25519:P-256:P-384
New, TLSv1.2, Cipher is ECDHE-RSA-AES256-GCM-SHA384
Peer Temp Key: ECDH, secp384r1, 384 bits
ClientHello messages sent: 1
-- P7 no hybrid, no secp384r1 (17:29:53.896, uptime 34165.00 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P4 announce (17:29:53.105, uptime 34165.02 s): curl --cacert <ca-cert> https://127.0.0.1:27582/announce?...
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
http_code=200
== stopped 17:29:53.169, uptime 34165.08 s
```

| Probe                                            | `rustls` 0.23.47               | `rustls` 0.23.49                       |
| ------------------------------------------------ | ------------------------------ | -------------------------------------- |
| P1: `X25519`, then the hybrid                    | `X25519`, 1 `ClientHello`      | `X25519MLKEM768`, 2 `ClientHello`      |
| P2: `X25519` only                                | `X25519`, 1 `ClientHello`      | `X25519`, 1 `ClientHello`              |
| P3: OpenSSL defaults                             | `X25519MLKEM768`, 1 `ClientHello` | `X25519MLKEM768`, 1 `ClientHello`   |
| P5: `X25519`, `P-256`, `P-384`                   | `X25519`, 1 `ClientHello`      | `secp384r1`, 2 `ClientHello`           |
| P6: as P5, in TLS 1.2                            | `X25519`, 1 `ClientHello`      | `secp384r1`, 1 `ClientHello`           |
| P7: `X25519`, `P-256`                            | `X25519`, 1 `ClientHello`      | `X25519`, 1 `ClientHello`              |

#### Conclusion

Met. P1, P5 and P6 change. The three tiers of the `rustls` ranking match the groups chosen: the
hybrid group first, then `secp384r1`, then `X25519`. In TLS 1.3 the clients of P1 and P5 pay one
extra round trip that they did not pay before. Some wall-clock times of the 0.23.49 run are out of
order; the uptime values, which are monotonic, are in order.

### V4 - The same probes with the third version of the script

- Goal: repeat V3 with the version of the script that the review of pull request #3327 hardened,
  and keep a transcript whose two clocks agree.
- Initial state: no tracker running; the three ports free (`ss -ltnH`). The same two binaries,
  configuration and ports as V1 to V3.
- Status: `DONE`

#### Steps Performed

1. `probe-tls-handshake.sh <scratch>/tracker-0.23.47 <scratch>/tracker.toml <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem 27582 27584`
2. `probe-tls-handshake.sh <scratch>/tracker-0.23.49 <scratch>/tracker.toml <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem 27582 27584`

#### Observed Result

`rustls` 0.23.47:

```text
== tracker-0.23.47 started 18:54:59.312, uptime 39271.22 s
   pid 2185414 runs tracker-0.23.47
   listener on 27582: pid=2185414
-- P1 classical first, hybrid offered (18:54:59.661, uptime 39271.57 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P2 classical only (18:54:59.684, uptime 39271.59 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P3 OpenSSL defaults (18:54:59.702, uptime 39271.61 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P5 no hybrid, secp384r1 last (18:54:59.725, uptime 39271.64 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256:P-384
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P6 no hybrid, secp384r1 last, TLS 1.2 (18:54:59.742, uptime 39271.65 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_2 -groups X25519:P-256:P-384
New, TLSv1.2, Cipher is ECDHE-RSA-AES256-GCM-SHA384
Peer Temp Key: X25519, 253 bits
ClientHello messages sent: 1
-- P7 no hybrid, no secp384r1 (18:54:59.761, uptime 39271.67 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P4 announce (18:54:59.779, uptime 39271.69 s): curl --cacert <ca-cert> https://127.0.0.1:27582/announce?...
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
http_code=200
== stopped 18:54:59.844, uptime 39271.75 s
```

`rustls` 0.23.49:

```text
== tracker-0.23.49 started 18:54:59.858, uptime 39271.77 s
   pid 2186200 runs tracker-0.23.49
   listener on 27582: pid=2186200
-- P1 classical first, hybrid offered (18:55:00.176, uptime 39272.09 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:X25519MLKEM768
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
ClientHello messages sent: 2
-- P2 classical only (18:55:00.194, uptime 39272.10 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P3 OpenSSL defaults (18:55:00.210, uptime 39272.12 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P5 no hybrid, secp384r1 last (18:55:00.228, uptime 39272.14 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256:P-384
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: ECDH, secp384r1, 384 bits
Verify return code: 0 (ok)
ClientHello messages sent: 2
-- P6 no hybrid, secp384r1 last, TLS 1.2 (18:55:00.254, uptime 39272.16 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_2 -groups X25519:P-256:P-384
New, TLSv1.2, Cipher is ECDHE-RSA-AES256-GCM-SHA384
Peer Temp Key: ECDH, secp384r1, 384 bits
ClientHello messages sent: 1
-- P7 no hybrid, no secp384r1 (18:55:00.270, uptime 39272.18 s): openssl s_client -connect 127.0.0.1:27582 -CAfile <repo>/packages/axum-rest-api-server/tests/fixtures/https-health-check-cert.pem -tls1_3 -groups X25519:P-256
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Peer Temp Key: X25519, 253 bits
Verify return code: 0 (ok)
ClientHello messages sent: 1
-- P4 announce (18:55:00.286, uptime 39272.20 s): curl --cacert <ca-cert> https://127.0.0.1:27582/announce?...
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
http_code=200
== stopped 18:55:00.346, uptime 39272.26 s
```

#### Conclusion

Met. Every probe gives the group and the `ClientHello` count of the table in V3. In both runs the
wall clock and the uptime agree within 0.02 s.

## Failures and Follow-up

- The first runs used the fixed port 27070 and no listener check. Two of them printed wall-clock
  times out of order, and in a later one both binaries failed to start with `Address already in
  use (os error 98)`. Another process on the machine probably used that port at times; this was not
  confirmed. Those runs were discarded. The script now takes the ports as arguments, prints the
  process that listens on the HTTPS port, and prints a monotonic clock. The runs above used ports
  that were free before each run (`ss -ltnH`).
- After V3, the review of pull request #3327 found that the script went on probing when the tracker
  did not start, and left the tracker running when a signal cancelled it. The script now stops with
  exit code 1 in the first case and stops the tracker in the second. The new version was run on
  2026-12-22 at 17:56 UTC with both binaries: probes P1 to P7 gave the groups and `ClientHello`
  counts of V3. A run with a missing configuration file exited with 1 before any probe, and a run
  cancelled with `SIGTERM` exited with 143 and left no tracker process.
- A second review round of pull request #3327 found more gaps in the script: no time limit on its
  network commands, a failed probe or announce that did not stop it, and no check that the tracker
  is the process that listens on the HTTPS port. The script now has all three. The new version was
  run on 2026-12-22 at 18:54 UTC with both binaries: probes P1 to P7 gave the groups and
  `ClientHello` counts of V3. Four more runs with `rustls` 0.23.49 checked the failures: a probe
  with an unknown group, an announce to a closed port and a wrong HTTPS port each exited with 1,
  and a run cancelled with `SIGTERM` exited with 143. No run left a tracker process.
- During those runs, a tracker started on the ports of an earlier run within a few seconds failed
  with `Address already in use (os error 98)`, while `ss` showed connections of the earlier run in
  the `TIME-WAIT` state on the HTTPS port and no listener. This may be the cause of the failure in
  the first item of this list; it was not investigated further. The failure runs above used
  separate ports for each run.
- In the `rustls` 0.23.49 run of V3 the wall clock gains up to 0.81 s on the uptime during the six
  handshakes and agrees with it again at the announce. The cause is not known. A check on
  2026-12-22 at 19:06 UTC read both clocks 300 times in a row and they stayed within 0.007 s of
  each other. V4 repeats the probes with clocks that agree. The output of the run of 17:56 was not
  kept: the run of V4 overwrote its files.
- A third review round of pull request #3327 found that an announce answered with an HTTP error
  status did not stop the script, because `curl` exits with 0 for any HTTP answer, and that a
  failed probe did not say why. The announce now uses `--fail-with-body`, and a failed probe prints
  the last lines of the error output of `openssl` and names the time limit when it runs out. A
  `failure reason` in an HTTP 200 answer still does not stop the script; the body is printed. The
  new version was run on 2026-12-22 at 19:40 UTC with both binaries: the groups, the `ClientHello`
  counts and the HTTP codes are those of V4. An announce to a path that the tracker answers with
  HTTP 404 exited with 1, a probe with an unknown group exited with 1 and printed the message of
  `openssl`, and a run cancelled with `SIGTERM` exited with 143.
- Review 6468277031 of pull request #3327 (finding `review-finding:pr-3327-f22`) found that
  the readiness wait took an HTTP error answer of the health check for readiness. The health
  request now uses `--fail`. The change was made and run before the merge, which did not include
  it, and was brought in by pull request #3344. The new version was run on 2026-12-22
  at 20:56 UTC with both binaries, with the groups, `ClientHello` counts and HTTP codes of V4. A
  copy that asks a path that the health check API answers with HTTP 404 exited with 1 before any
  probe. The output of this run was not kept.
- Not measured: the size and the latency of the handshakes, and the server CPU cost of a
  `secp384r1` key exchange.
