---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3365-http-health-probes-without-a-time-limit/ISSUE.md
last-updated-utc: "2026-12-25 12:55"
---

# Manual Verification Evidence

## Purpose

Reproduction of the bug before any fix, against a real tracker.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-25, 12:53 to 12:54. The first runs were at 12:50 to 12:52 with earlier versions of the
  same scripts and gave the same results.
- Artifact under test: `target/debug/torrust-tracker`, built with `cargo build --bin torrust-tracker` from
  `torrust/develop` at `bd8aebd1372a64b9107970f004d087870abf3a9c`.
- Toolchain: stable Rust, `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Operating system: Linux 7.0.0-56-generic.
- Configuration: `evidence/v1-tracker.toml` (one HTTP tracker, the REST API and the health check API). The access token
  in it is the default one of the development configuration.
- The script runs in its own network namespace (`unshare -rn`), so its network rule cannot affect the machine.

## Verification Processes

### V1 - The HTTP tracker accepts the probe and stays silent

- Goal: see what the health check does when a service accepts the connection and never replies.
- Initial state: a new tracker with every service working.
- Status: `DONE` (before the fix)

#### Steps Performed

```bash
unshare -rn bash evidence/v1-stuck-service.sh <path>/target/debug/torrust-tracker evidence/v1-tracker.toml <run directory>
```

The tracker itself cannot easily be made to hang in one service only. So the script starts a listener that accepts
connections and never answers, and a network rule sends the new connections for port 17070 to it. The probe then sees
what it would see from a stuck HTTP tracker. The last step sends them to a closed port instead, as a control.

#### Observed Result

```text
[12:53:23.324] control: every service answers
{"status":"Ok","message":"","details":[{"service_binding":"http://127.0.0.1:11212/","binding":"127.0.0.1:11212","service_type":"tracker_rest_api","public_url":null,"info":"checking api health check at: http://127.0.0.1:11212/api/health_check","result":{"Ok":"200 OK"}},{"service_binding":"http://127.0.0.1:17070/","binding":"127.0.0.1:17070","service_type":"http_tracker","public_url":null,"info":"checking http tracker health check at: http://127.0.0.1:17070/health_check","result":{"Ok":"200 OK"}}]}
curl exit 0, HTTP 200, 0.004883s

[12:53:23.335] start a listener that accepts and never answers on 127.0.0.1:19999

[12:53:23.839] send new connections for the HTTP tracker (17070) to that listener

[12:53:23.846] health check, client gives up after 30 s

curl exit 28, HTTP 000, 30.002326s

[12:53:53.856] tracker log lines written since the redirect
{"timestamp":"2026-12-25T12:53:23.850562Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"request","method":"GET","uri":"/health_check","request_id":"d263af1c-05c9-48fb-85e1-1c411e9978e9"}
{"timestamp":"2026-12-25T12:53:23.854951Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","method":"GET","uri":"/api/health_check","request_id":"4df9c06d-5004-4e95-a029-63702cfe1fe9"}
{"timestamp":"2026-12-25T12:53:23.854982Z","level":"INFO","kind":"log","target":"API","message":"response","latency_ms":"0","status_code":"200 OK","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","request_id":"4df9c06d-5004-4e95-a029-63702cfe1fe9"}
{"timestamp":"2026-12-25T12:53:38.083004Z","level":"INFO","kind":"log","target":"torrust_tracker_swarm_coordination_registry::swarm::registry","message":"","active_peers_total":0,"inactive_peers_total":0,"active_torrents_total":0,"inactive_torrents_total":0}
{"timestamp":"2026-12-25T12:53:53.082980Z","level":"INFO","kind":"log","target":"torrust_tracker_swarm_coordination_registry::swarm::registry","message":"","active_peers_total":0,"inactive_peers_total":0,"active_torrents_total":0,"inactive_torrents_total":0}
(end)

[12:53:53.860] tracker connections to the stuck service still open
1

[12:53:53.899] poll six times, each client gives up after 2 s
poll 1: curl exit 28
poll 2: curl exit 28
poll 3: curl exit 28
poll 4: curl exit 28
poll 5: curl exit 28
poll 6: curl exit 28

[12:54:05.946] tracker connections to the stuck service still open
7

[12:54:16.136] the same, 10 s later
7

[12:54:16.107] control: a refused connection instead
{"status":"Error","message":"health check failed","details":[{"service_binding":"http://127.0.0.1:11212/","binding":"127.0.0.1:11212","service_type":"tracker_rest_api","public_url":null,"info":"checking api health check at: http://127.0.0.1:11212/api/health_check","result":{"Ok":"200 OK"}},{"service_binding":"http://127.0.0.1:17070/","binding":"127.0.0.1:17070","service_type":"http_tracker","public_url":null,"info":"checking http tracker health check at: http://127.0.0.1:17070/health_check","result":{"Err":"the service did not answer"}}]}
curl exit 0, HTTP 200, 0.017189s
{"timestamp":"2026-12-25T12:54:16.162080Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"request","method":"GET","uri":"/health_check","request_id":"f4d6d4b9-191a-4ed9-906b-00025d2b4c0b"}
{"timestamp":"2026-12-25T12:54:16.176177Z","level":"WARN","kind":"log","target":"torrust_tracker_axum_http_server::server","message":"the health check could not reach the service","error":"error sending request for url (http://127.0.0.1:17070/health_check): client error (Connect): tcp connect error: Connection refused (os error 111)"}
{"timestamp":"2026-12-25T12:54:16.176333Z","level":"INFO","kind":"log","target":"API","message":"request","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","method":"GET","uri":"/api/health_check","request_id":"da0e42dc-6698-4d64-990c-751baa3c64cf"}
{"timestamp":"2026-12-25T12:54:16.176373Z","level":"INFO","kind":"log","target":"API","message":"response","latency_ms":"0","status_code":"200 OK","server_socket_addr":"127.0.0.1:11212","service_binding":"http://127.0.0.1:11212/","request_id":"da0e42dc-6698-4d64-990c-751baa3c64cf"}
{"timestamp":"2026-12-25T12:54:16.176525Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"response","latency_ms":"14","status_code":"200 OK","request_id":"f4d6d4b9-191a-4ed9-906b-00025d2b4c0b"}
```

The script takes its steps in the order shown. The clock of the machine went back about 30 ms between the last two
steps, so their times are not in order. The reason was not investigated; the result does not depend on it.

#### Conclusion

**Reproduced.** The client got no answer in 30 seconds. The log has no line that names the silent service, although the
REST API answered its own probe at once. Each abandoned health check left one connection open: one after the first, and
seven after six more. A refused connection gives a failed check and a `WARN` instead.

## Failures and Follow-up

None. The recheck after the fix repeats V1 with the same script, and M2 runs it for the REST API.
