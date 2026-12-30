---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md
last-updated-utc: "2026-12-25 13:32"
---

<!-- cspell:ignore registerede -->

# Manual Verification Evidence

## Purpose

Reproduction of the bug before any fix, against a real tracker.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-25, 13:31, with the scripts of `evidence/` as they are now. Runs at 12:50 to 12:54 with
  earlier versions of the scripts gave the same results; those versions waited a fixed time for the row lock of V2.
- Artifact under test: `target/debug/torrust-tracker`, built with `cargo build --bin torrust-tracker` from
  `torrust/develop` at `bd8aebd1372a64b9107970f004d087870abf3a9c`.
- Toolchain: stable Rust, `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Operating system: Linux 7.0.0-56-generic.
- Configuration: `evidence/v1-tracker.toml` (private mode). The access token in it is the default one of the
  development configuration. The database password in the V2 script belongs to a throwaway container.
- V2 used the local images `postgres:16`
  (`sha256:dd2bf3ce2dc83a81674cf7f217fcfd8a5009a4b325dda5b843bfee82a06cff6f`) and `mysql:8.0`
  (`sha256:7dcddc01f13bab2f15cde676d44d01f61fc9f99fe7785e86196dfc07d358ae2b`).

## Verification Processes

Every script runs its steps one after another and prints the time of each. V1 and the two runs of V2 ran at the same
time, each with its own tracker, ports and database. An announce answered with `failure reason` was refused; one
answered with `interval` was accepted.

### V1 - The row is missing, or SQLite is locked

- Goal: see whether a key still works after a removal that did not succeed.
- Initial state: a new private tracker with an empty SQLite database.
- Status: `DONE` (before the fix)

#### Steps Performed

```bash
bash evidence/v1-sqlite.sh <path>/target/debug/torrust-tracker evidence/v1-tracker.toml <run directory>
```

The script first removes a key normally, as a control. In case A it deletes the row with `sqlite3` before it asks the
API to remove the key. In case B it holds a write lock on the database during the request.

#### Observed Result

```text
##### control: normal removal

[13:31:08.191] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:08.201] DELETE the key
{"status":"ok"}
HTTP 200 in 0.001809s

[13:31:08.211] announce again
d14:failure reason33:Authentication key not registerede

##### case A: the row is gone from the database

[13:31:08.237] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:08.245] delete the row outside the tracker
rows left for the key: 0

[13:31:08.252] DELETE the key
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: bbe7ce33-0312-45d6-b7da-261cc895c28a)" }
HTTP 500 in 0.000769s

[13:31:08.260] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:08.269] DELETE the key again
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: 7f5a0f38-adfa-4018-95aa-d01739222dff)" }
HTTP 500 in 0.000600s

[13:31:08.277] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:08.285] reload the keys
{"status":"ok"}

[13:31:08.292] announce after the reload
d14:failure reason33:Authentication key not registerede

##### case B: the database cannot be written

[13:31:08.315] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:08.325] take a write lock on the database
lock held

[13:31:08.383] DELETE the key

HTTP 408 in 5.001422s

[13:31:13.392] release the lock

[13:31:13.406] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:13.414] row still in the database
1
```

The log lines of the first failed removal of case A:

```json
{"timestamp":"2026-12-25T13:31:08.257553Z","level":"WARN","kind":"log","target":"torrust_tracker_core::databases::driver::sqlite::auth_key_store","message":"the delete did not remove exactly one row","driver":"Sqlite3","table":"keys","rows_deleted":0}
{"timestamp":"2026-12-25T13:31:08.257569Z","level":"ERROR","kind":"log","target":"API","message":"the request failed inside the tracker","request_id":"bbe7ce33-0312-45d6-b7da-261cc895c28a","operation":"delete key","error":"Failed to remove record from Sqlite3 database, error-code: 0"}
```

#### Conclusion

**Reproduced.** In both cases the tracker accepts the key after the removal request. In case A repeating the removal
does not help, and only the reload does. In case B the row is still in the database; repeating the removal was not run.

### V2 - The row is locked on PostgreSQL and MySQL

- Goal: see what a database slower than the 5 second limit of the REST API leaves behind.
- Initial state: a new private tracker with an empty database in a new container, one per database.
- Status: `DONE` (before the fix)

#### Steps Performed

```bash
bash evidence/v2-database-servers.sh postgresql <path>/target/debug/torrust-tracker evidence/v1-tracker.toml <run directory>
bash evidence/v2-database-servers.sh mysql <path>/target/debug/torrust-tracker evidence/v1-tracker.toml <run directory>
```

Another database session locks the row of the key for 8 seconds with `SELECT ... FOR UPDATE`. The script sends the
request to remove the key only after a third session, which asks for the same row with `NOWAIT`, gets a lock error. It
stops when that does not happen.

#### Observed Result

```text
##### postgresql (postgres:16)

[13:31:09.742] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:09.750] another session locks the row of the key for 8 s
lock held: could not obtain lock on row

[13:31:09.825] DELETE the key

HTTP 408 in 5.001516s

[13:31:14.834] wait for the lock to end
lock released

[13:31:18.833] rows left for the key
0

[13:31:18.915] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:18.925] DELETE the key again
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: d9f5aa50-10c8-4150-be52-7d0ebce9b73f)" }
HTTP 500 in 0.001109s

[13:31:18.933] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

##### mysql (mysql:8.0)

[13:31:15.294] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:15.302] another session locks the row of the key for 8 s
lock held: NOWAIT is set

[13:31:15.364] DELETE the key

HTTP 408 in 5.001604s

[13:31:20.373] wait for the lock to end
lock released

[13:31:24.365] rows left for the key
0

[13:31:24.431] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[13:31:24.439] DELETE the key again
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: 06729471-7cd6-4d91-9e60-0ae1ddfb9e56)" }
HTTP 500 in 0.001149s

[13:31:24.447] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
```

#### Conclusion

**Reproduced** on both databases. The request ends with `408`, the database deletes the row afterwards, and the tracker
goes on accepting the key. Repeating the removal answers `500` and changes nothing.

## Failures and Follow-up

None. The recheck after the fix repeats V1 and V2 with the same scripts.
