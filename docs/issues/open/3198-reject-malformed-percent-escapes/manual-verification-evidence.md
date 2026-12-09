---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3198-reject-malformed-percent-escapes/ISSUE.md
last-updated-utc: "2026-12-08 19:30"
---

# Manual Verification Evidence

## Purpose

Real reproduction of the bug before the fix, recorded while drafting the specification. The final
like-for-like recheck (V2) is added after the fix.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-08 19:02 to 19:03
- Artifact under test: the `torrust-tracker` binary built from `develop` at `eb9439295` (Merge of
  PR #3150), no local changes to Rust code.
- Operating system / environment: Linux 7.0.0-44-generic, `rustc 1.100.0 (0ef1bc386 2026-11-09)`,
  `cargo build` (dev profile), `curl`.
- Prerequisites and setup performed: the tracker ran on loopback only, with the no-persistence
  container configuration and three addresses changed so it cannot collide with another tracker:

  ```bash
  sed -e 's/0.0.0.0:6969/127.0.0.1:16969/;s/0.0.0.0:7070/127.0.0.1:17070/;s/0.0.0.0:1313/127.0.0.1:11313/' \
    share/default/config/tracker.container.no-persistence.toml > tracker.toml
  target/debug/torrust-tracker --config-toml-path tracker.toml
  ```

  The HTTP tracker listened on `http://127.0.0.1:17070`. The tracker was stopped with `SIGINT` after
  the run.

## Verification Processes

### V1 - A malformed percent escape is accepted and changes the swarm (before the fix)

- Goal: show the wrong outcome from a client's point of view: a request with an unescaped `%` is
  answered as a success instead of a `failure reason`, and it is filed under a different info-hash.
- Initial state: a tracker with no torrents.
- Status: `DONE`. Outcome: **Reproduced** (the wrong outcome itself was observed).

#### Steps Performed

The steps are dependent, so they ran one at a time, in this order. `$B` is `http://127.0.0.1:17070`
and `$PA` is `-qB00000000000000001`.

1. Announce with `info_hash=%zz` followed by 17 `a` (a `%` that is not followed by two hexadecimal
   digits), as a seeder (`left=0`):

   ```bash
   curl -s -i --path-as-is "$B/announce?info_hash=%zzaaaaaaaaaaaaaaaaa&peer_id=$PA&port=6881&uploaded=0&downloaded=0&left=0&compact=0"
   ```

2. Scrape the **correctly** escaped form of the 20 bytes `25 7a 7a` + 17 x `a`, that is `%25zz` followed
   by 17 `a`. Nobody has announced that info-hash with a correct request:

   ```bash
   curl -s "$B/scrape?info_hash=%25zzaaaaaaaaaaaaaaaaa"
   ```

3. Announce with a `peer_id` of 19 `a` and a bare `%` at the end, and a valid info-hash:

   ```bash
   curl -s "$B/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=aaaaaaaaaaaaaaaaaaa%&port=6881&uploaded=0&downloaded=0&left=0&compact=0"
   ```

4. Control: the `ip` parameter with a malformed escape (this one is strict):

   ```bash
   curl -s "$B/announce?info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=$PA&port=6881&uploaded=0&downloaded=0&left=0&compact=0&ip=%zz"
   ```

5. Scrape with the malformed form of step 1:

   ```bash
   curl -s "$B/scrape?info_hash=%zzaaaaaaaaaaaaaaaaa"
   ```

#### Observed Result

Step 1 (headers kept, `?` stands for a non-printable byte of the binary body):

```text
HTTP/1.1 200 OK
content-type: application/octet-stream
content-length: 75

d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 2 (the key of the `files` dictionary is the 20 raw bytes `25 7a 7a` and 17 x `61`, printed as
text `%zzaaaaaaaaaaaaaaaaa`):

```text
d5:filesd20:%zzaaaaaaaaaaaaaaaaad8:completei1e10:downloadedi0e10:incompletei0eeee
```

Step 3:

```text
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 4:

```text
d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
```

Step 5 (same swarm as step 2):

```text
d5:filesd20:%zzaaaaaaaaaaaaaaaaad8:completei1e10:downloadedi0e10:incompletei0eeee
```

#### Conclusion

- Step 1 answered `200` with a normal announce response, not a `failure reason`: the malformed `info_hash`
  was accepted.
- Step 2 shows the consequence: the seeder of step 1 is counted under the info-hash whose first bytes are
  `25 7a 7a` (`complete` is `1`), a torrent the client never named. The client meant something else, and
  nothing told it so.
- Step 3 was accepted as well (`200`, no `failure reason`): the peer id ended with the byte `0x25`.
  Only its acceptance was observed through the public surface; the stored byte was confirmed by the
  throwaway unit probe of the F1 finding in the
  http-protocol tests specification (finding F1 of `docs/issues/drafts/1347-add-tests-http-protocol/ISSUE.md`, PR #3161).
- Step 4 is the control: the same kind of malformed escape in `ip` is refused with a `failure reason`.
- Step 5: a scrape with a malformed escape is accepted and answered for the same wrong info-hash.

The bug is reproduced for announce (`info_hash`, `peer_id`) and scrape (`info_hash`). The bug is real and
visible to clients, with no server log needed.

---

### V2 - Final like-for-like recheck (after the fix)

- Status: `TODO`. The steps of V1 are repeated unchanged against the fixed build. Expected: steps 1, 3 and
  5 answer a `failure reason` that names the parameter and says the percent encoding is malformed, step 2
  answers an entry for that info-hash with `complete` `0` (the scrape handler adds a zeroed entry for an
  unknown requested hash, so a response with no entry for it is a failure of the recheck), and step 4 is
  unchanged.
