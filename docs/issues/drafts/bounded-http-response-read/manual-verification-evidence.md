---
doc-type: manual-verification-evidence
issue-spec: docs/issues/drafts/bounded-http-response-read/ISSUE.md
last-updated-utc: "2026-12-14 11:08"
---

# Manual Verification Evidence

## Purpose

Record the initial real-artifact reproduction of the unbounded HTTP response read, made while the spec was in review
(CodeRabbit finding on PR 3252: the `fix-bug` skill wants the reproduction attempt recorded before maintainer review).
The final like-for-like recheck (V2) is recorded after the fix.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-14 11:07 to 11:08
- Artifact under test: the `tracker_client` binary built (`cargo build -p torrust-tracker-client --bin tracker_client`,
  debug profile, stable toolchain) from the `develop` head "Merge torrust/torrust-tracker#3245: fix(profiling): [#3239]
  log the shutdown message as a record instead of printing it on stdout"
- Operating system / environment: Linux 7.0.0, local loopback only, no tracker involved
- Prerequisites and setup performed: a throwaway Python server (below) that answers every GET with `200` and then
  streams 1 GiB of the byte `x`; `/usr/bin/time -v` measures the client's peak memory

The server script, verbatim (it lives in git-ignored `.tmp/bigbody.py`, so this is the only copy that counts):

```python
import http.server, sys
TOTAL = int(sys.argv[2]) * 1024 * 1024
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/plain")
        self.end_headers()
        chunk = b"x" * 65536
        sent = 0
        try:
            while sent < TOTAL:
                self.wfile.write(chunk); sent += len(chunk)
        except (BrokenPipeError, ConnectionResetError):
            pass
        print("server sent bytes:", sent, flush=True)
    def log_message(self, *a): pass
http.server.HTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
```

## Verification Processes

### V1 - Reproduction: the client reads an unbounded body, and its failure path multiplies it

- Goal: show that the client holds an arbitrarily large response body in memory (M1).
- Initial state: no limit exists on the read.
- Status: `DONE`

#### Steps Performed

1. `python3 -I .tmp/bigbody.py 18091 1024 &` (server on 127.0.0.1:18091, 1024 MiB body).
2. `/usr/bin/time -v ./target/debug/tracker_client http announce http://127.0.0.1:18091 9c38422213e30bff212b30c360d26f9a02136422`
   (stdout and stderr redirected to files; started 11:07:40, ended 11:07:45 UTC).

#### Observed Result

```text
exit=134 (SIGABRT)
Elapsed (wall clock) time: 0:04.11
Maximum resident set size (kbytes): 1071112
memory allocation of 77309411328 bytes failed
server sent bytes: 1073741824
```

#### Conclusion

Reproduced. The client read the whole 1 GiB body (peak resident memory 1.07 GB, and the server confirms all
1073741824 bytes were sent, so no limit stopped the read). Then, because the body is not bencode,
`unrecognized_response_record` in `console/tracker-client/src/console/clients/unified/http.rs` builds
`serde_json::json!({ "raw_bytes": body })`, which turns each byte into a JSON number value. It asked for
77309411328 bytes, exactly 72 times the body (1073741824 x 72), and the process aborted instead of printing the
diagnostic record and exiting 1. This amplification predates #3207 (the `raw_bytes` form comes from commit
"feat(tracker-client): handle unrecognized HTTP tracker responses"). A size limit on the read bounds this too, but
the failure path's own multiplication needs a decision (Q6 in the spec).

## Failures and Follow-up

None. The recheck against the same server and command after the fix is scenario M1's second half (V2).
