---
doc-type: manual-verification-evidence
issue-spec: docs/issues/drafts/http-client-announce-optional-keys/ISSUE.md
last-updated-utc: "2026-12-31 09:30"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-30 14:27
- Artifact under test: `target/debug/tracker_client`, debug build of `torrust/develop` at `7b94e011a`, stable Rust
  1.100.1.
- Operating system: Linux 7.0.0-56-generic.
- Setup: three instances of [`fake-tracker.py`](fake-tracker.py) (Python 3, standard library only), each answering
  every request with one fixed reply. No Torrust tracker is involved: it sends every key, so it cannot show the bug.
- Output: `tracker_client` refuses to print its result to a terminal (`tty_refusal`, exit code 2) before it sends any
  request, so its standard output has to go to a pipe or a file. These runs came from one shell script whose output was
  piped to `tee`. The `exit` lines were printed by that script right after each command, so they are the exit codes of
  `tracker_client`, not of `tee`. To repeat one command by hand, append `> result.json; echo "exit $?"`.

| Port | Reply | Keys besides `interval` and `peers` |
| --- | --- | --- |
| 18181 | `d8:completei1e10:incompletei0e8:intervali1800e12:min intervali900e5:peersld2:ip9:127.0.0.17:peer id20:-RC3000-0000000000014:porti28784eeee` | `complete`, `incomplete`, `min interval` (control) |
| 18182 | `d8:intervali1800e5:peersld2:ip9:127.0.0.17:peer id20:-RC3000-0000000000014:porti28784eeee` | none: the minimum that BEP 3 allows |
| 18183 | `d8:intervali1800e5:peers6:iiiipp6:peers618:iiiiiiiiiiiiiiiippe` | `peers6`: the example response of BEP 7 |

## Verification Processes

### V1 - Reproduction with the announce command

- Goal: show that a valid reply without the optional keys is refused.
- Status: `DONE` (outcome: **Reproduced**, in every attempt)

#### Steps Performed

1. Started the three fake trackers: `python3 fake-tracker.py <port> '<reply>'`.
2. Ran `tracker_client http announce` against each one, in order. The first run is the control.

#### Observed Result

```text
14:27:21.607
$ tracker_client http announce http://127.0.0.1:18181 9c38422213e30bff212b30c360d26f9a02136422 
{"complete":1,"incomplete":0,"interval":1800,"min interval":900,"peers":[{"ip":"127.0.0.1","peer id":[45,82,67,51,48,48,48,45,48,48,48,48,48,48,48,48,48,48,48,49],"port":28784}]}
exit 0
14:27:21.617
$ tracker_client http announce http://127.0.0.1:18182 9c38422213e30bff212b30c360d26f9a02136422 
{"kind":"unrecognized_response","protocol":"http","command":"announce","body":{"interval":1800,"peers":[{"ip":"127.0.0.1","peer id":"-RC3000-000000000001","port":28784}]}}
{"error":{"kind":"runtime_failure","source":"runtime","message":"unrecognized announce response from tracker"}}
exit 1
14:27:21.627
$ tracker_client http announce http://127.0.0.1:18183 9c38422213e30bff212b30c360d26f9a02136422 --compact 1
{"kind":"unrecognized_response","protocol":"http","command":"announce","body":{"interval":1800,"peers":"iiiipp","peers6":"iiiiiiiiiiiiiiiipp"}}
{"error":{"kind":"runtime_failure","source":"runtime","message":"unrecognized announce response from tracker"}}
exit 1
```

#### Conclusion

The control is decoded. Both valid replies are refused as `unrecognized_response` with exit code 1, although the
diagnostic record itself prints their `interval` and peers.

### V2 - Reproduction with the checker

- Goal: show that the checker reports a failed announce for a tracker that answers correctly.
- Status: `DONE` (outcome: **Reproduced**)

#### Steps Performed

1. With the same fake trackers, ran `tracker_client check` with `TORRUST_CHECKER_CONFIG` set to
   `{"udp_trackers":[],"http_trackers":["http://127.0.0.1:<port>"],"health_checks":[]}`.
2. The third reply (port 18183) was not tried: it is compact, and the checker decodes only non-compact responses, which
   the specification leaves as it is.

#### Observed Result

```text
14:27:21.637
$ tracker_client check (http://127.0.0.1:18181)
{"results":[{"Http":{"Err":{"url":"http://127.0.0.1:18181/","results":[["Announce",{"Ok":null}],["Scrape",{"Err":"Failed to deserialize the bencoded response data with the error: \"DeserializationError { source: MissingField(\"Missing Field: `files`\") }\""}]]}}}]}
exit 0
14:27:21.652
$ tracker_client check (http://127.0.0.1:18182)
{"results":[{"Http":{"Err":{"url":"http://127.0.0.1:18182/","results":[["Announce",{"Err":"Failed to deserialize the bencoded response data with the error: \"MissingField(\"Missing Field: `complete`\")\""}],["Scrape",{"Err":"Failed to deserialize the bencoded response data with the error: \"DeserializationError { source: MissingField(\"Missing Field: `files`\") }\""}]]}}}]}
exit 0
```

#### Conclusion

The announce check passes for the control and fails for the minimal reply with ``Missing Field: `complete` ``. The
scrape errors in both runs come from the fake tracker, which answers a scrape with the announce reply; they are not
part of this bug.

### V3 - Red and green regression tests

- Status: `TODO`

### V4 - Final recheck of V1 and V2

- Status: `TODO`

## Failures and Follow-up

None.
