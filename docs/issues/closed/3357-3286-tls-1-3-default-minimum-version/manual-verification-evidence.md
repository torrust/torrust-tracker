---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3357-3286-tls-1-3-default-minimum-version/ISSUE.md
last-updated-utc: "2026-12-30 11:50"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is
evidence from commands actually performed against the tracker binary.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28, 17:22 to 17:24.
- Artifact under test: the debug build of `torrust-tracker` (`cargo build --bin torrust-tracker`,
  rustc 1.100.1) of the implementation branch at the commit
  `feat(tracker): [#3357] warn at startup when a TLS listener accepts TLS 1.2`.
- Operating system / environment: Ubuntu 26.04.1 LTS, Linux 7.0.0-56-generic.
- Clients: OpenSSL 3.5.5 (`openssl s_client`) and curl 8.18.0 built with OpenSSL 3.5.5.
- Prerequisites and setup performed: a self-signed certificate for `localhost` and `127.0.0.1`, made
  with the `openssl req -x509` command of the `run-tracker-locally` skill, and the two configuration
  files below. All files were under the git-ignored `.tmp/3357/`. The tracker was started with
  `./target/debug/torrust-tracker --config-toml-path <file> 2> <log>` and stopped with `SIGINT`.

Configuration A, the default (no `min_tls_version`):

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
path = ".tmp/3357/db/sqlite3.db"

[[http_trackers]]
bind_address = "127.0.0.1:37070"

[http_trackers.tls_config]
ssl_cert_path = ".tmp/3357/localhost.crt"
ssl_key_path = ".tmp/3357/localhost.key"

[http_api]
bind_address = "127.0.0.1:31212"

[http_api.tls_config]
ssl_cert_path = ".tmp/3357/localhost.crt"
ssl_key_path = ".tmp/3357/localhost.key"

[http_api.access_tokens]
admin = "MyAccessToken"

[health_check_api]
bind_address = "127.0.0.1:31313"
```

Configuration B is configuration A with `min_tls_version = "1.2"` added as the last line of both
`tls_config` tables, and with the ports 27071 (HTTP tracker), 21213 (REST API) and 21314 (health
check API). The reason for the other ports is in [Failures and Follow-up](#failures-and-follow-up).

The tracker started with configuration A logged:

```text
INFO HTTP TRACKER: Started on: https://127.0.0.1:37070
INFO API: Started on: https://127.0.0.1:31212
INFO HEALTH CHECK API: Started on: http://127.0.0.1:31313
```

## Verification Processes

### V1 - HTTP tracker, default, TLS 1.2 client (M1)

- Goal: a client that offers only TLS 1.2 is refused by an HTTP tracker with the default.
- Initial state: the tracker runs with configuration A.
- Status: `DONE`

#### Steps Performed

1. 17:22:02.973 to 17:22:02.983: `openssl s_client -connect 127.0.0.1:37070 -tls1_2 </dev/null`

#### Observed Result

```text
40E7A7FDEB7A0000:error:0A00042E:SSL routines:ssl3_read_bytes:tlsv1 alert protocol version:../ssl/record/rec_layer_s3.c:918:SSL alert number 70
SSL handshake has read 7 bytes and written 191 bytes
New, (NONE), Cipher is (NONE)
```

#### Conclusion

The handshake failed with alert 70, `protocol_version`, as M1 expects.

### V2 - HTTP tracker and REST API, default, TLS 1.3 client (M2)

- Goal: a TLS 1.3 client connects to both listeners, an announce is answered, and the tracker logs
  no TLS 1.2 warning.
- Initial state: the tracker of V1, still running.
- Status: `DONE`

#### Steps Performed

1. 17:22:11.461: `openssl s_client -connect 127.0.0.1:37070 -tls1_3 </dev/null`
2. 17:22:11.495: `openssl s_client -connect 127.0.0.1:31212 -tls1_3 </dev/null`
3. 17:22:11.506: `curl --tlsv1.3 -k -sS` on
   `https://127.0.0.1:37070/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EA%6A%6B%F4%5A%EE%1B%C0&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&compact=1`
4. 17:22:11.558: counted the `WARN` records of the tracker log with
   `jq -rR 'fromjson? | select(.level=="WARN") | .message' <log> | wc -l`, and the lines that
   contain `TLS 1.2` with `grep -c`.

#### Observed Result

```text
port 37070:
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Protocol: TLSv1.3

port 31212:
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384
Protocol: TLSv1.3

announce (HTTP 200):
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

WARN records: 0
lines with "TLS 1.2": 0
```

#### Conclusion

Both listeners negotiated TLS 1.3, the announce was answered, and the log has no warning, as M2
expects. The group line is what this OpenSSL client and the tracker agreed on in this run; choosing
the group is finding 02 of the audit and is not part of this issue.

### V3 - REST API, default, TLS 1.2 client (M3)

- Goal: a client limited to TLS 1.2 gets a TLS alert and no HTTP response from the REST API.
- Initial state: the tracker of V1, still running.
- Status: `DONE`

#### Steps Performed

1. 17:22:11.565: `curl --tls-max 1.2 -k -sS -w 'http_code=%{http_code}\n' https://127.0.0.1:31212/api/health_check`
2. 17:22:11.572, a control with the same URL: `curl --tlsv1.3 -k -sS -w 'http_code=%{http_code}\n' https://127.0.0.1:31212/api/health_check`
3. Stopped the tracker with `SIGINT`; its last log line was `Torrust tracker successfully shutdown.`

#### Observed Result

```text
step 1:
curl: (35) TLS connect error: error:0A00042E:SSL routines::tlsv1 alert protocol version
http_code=000
(curl exit code 35)

step 2:
{"status":"Ok"}
http_code=200
```

#### Conclusion

curl reported the `protocol version` alert and got no HTTP response, as M3 expects. The same request
over TLS 1.3 was answered.

### V4 - Both listeners with `min_tls_version = "1.2"` (M4)

- Goal: both listeners accept a TLS 1.2 client, and the tracker logs one warning for each listener
  with its `service_role` and `instance_index` (AC7).
- Initial state: the tracker started with configuration B at 17:23:18.
- Status: `DONE`

#### Steps Performed

1. 17:23:27.349: printed the `WARN` records of the tracker log with
   `jq -cR 'fromjson? | select(.level=="WARN")' <log>`.
2. 17:23:27.353: `openssl s_client -connect 127.0.0.1:27071 -tls1_2 </dev/null`
3. 17:23:27.443, a control: `openssl s_client -connect 127.0.0.1:27071 </dev/null` (the client offers
   TLS 1.2 and TLS 1.3).
4. 17:23:33.196: `curl --tls-max 1.2 -k -sS -v https://127.0.0.1:21213/api/health_check`
5. Stopped the tracker with `SIGINT`; its last log line was `Torrust tracker successfully shutdown.`

#### Observed Result

```text
step 1 (the only two WARN records of the log):
{"timestamp":"2026-12-28T17:23:18.977814Z","level":"WARN","kind":"log","target":"HTTP TRACKER","message":"TLS 1.2 connections are accepted on this listener because its min_tls_version is \"1.2\". They cannot use post-quantum key exchange. Remove min_tls_version from its tls_config to require TLS 1.3.","service_role":"http_tracker","instance_index":0,"min_tls_version":"1.2"}
{"timestamp":"2026-12-28T17:23:18.978268Z","level":"WARN","kind":"log","target":"API","message":"TLS 1.2 connections are accepted on this listener because its min_tls_version is \"1.2\". They cannot use post-quantum key exchange. Remove min_tls_version from its tls_config to require TLS 1.3.","service_role":"tracker_rest_api","instance_index":0,"min_tls_version":"1.2"}

step 2:
New, TLSv1.2, Cipher is ECDHE-RSA-AES256-GCM-SHA384
Protocol: TLSv1.2

step 3:
Protocol: TLSv1.3

step 4:
* SSL connection using TLSv1.2 / ECDHE-RSA-AES256-GCM-SHA384 / secp384r1 / RSASSA-PSS
< HTTP/2 200
{"status":"Ok"}
```

#### Conclusion

Both listeners completed a TLS 1.2 handshake, a client that offers both versions still got TLS 1.3,
and the log has one warning per listener; the two warnings differ in `target` and `service_role`,
and both carry `instance_index`. This is what M4 and AC7 expect.

## Failures and Follow-up

- Three attempts to start the tracker on the ports of configuration A failed, less than a minute
  after the tracker of V1 to V3 was stopped. Two were for V4, with `min_tls_version = "1.2"` on
  those ports, at 17:22:22 and 17:22:46. The third, at 17:23:00, was a check with configuration A
  itself, so the failure does not depend on `min_tls_version`. All three ended with
  `could not bind HTTP tracker listener: Address already in use (os error 98)`. The first attempt
  had already logged the warning of the HTTP tracker, so the failure came after the TLS
  configuration was built. V4 was then run on other ports (configuration B) and passed. Right
  after V4 its tracker was started once more on the ports of configuration B and bound them, and
  at 17:23:54 the tracker started again on the ports of configuration A. The failed bind is not
  part of this issue: the listener is bound by `packages/axum-http-server/src/server.rs`, which
  this change does not touch. One more probe looked for the cause; it is not recorded here,
  because the cause belongs to that other code. The failure was reported to the maintainer on
  2026-12-28 in the Claude Code session that did this work, and it is now issue #3403.
- The first run of step 4 of V4 (17:23:27.391) used a filter that printed none of the lines of
  interest; the step was run again at 17:23:33.196 with the filter shown above, and that run is the
  one recorded.
- The `curl` commands of V2 and V3 first had `tls=%{ssl_version}` in their `-w` format; this curl
  does not know that variable and printed a notice. The HTTP code and the body are from those runs.
