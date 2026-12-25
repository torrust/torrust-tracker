---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md
last-updated-utc: "2026-12-25 12:55"
---

<!-- cspell:ignore registerede -->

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

[12:53:23.337] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:23.343] DELETE the key
{"status":"ok"}
HTTP 200 in 0.000667s

[12:53:23.350] announce again
d14:failure reason33:Authentication key not registerede

##### case A: the row is gone from the database

[12:53:23.371] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:23.378] delete the row outside the tracker
rows left for the key: 0

[12:53:23.381] DELETE the key
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: 2e595be6-df29-4192-8325-045c7ad2a6d1)" }
HTTP 500 in 0.000478s

[12:53:23.388] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:23.394] DELETE the key again
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: da4f38e5-850f-482f-869d-686b3d546696)" }
HTTP 500 in 0.000403s

[12:53:23.400] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:23.407] reload the keys
{"status":"ok"}

[12:53:23.414] announce after the reload
d14:failure reason33:Authentication key not registerede

##### case B: the database cannot be written

[12:53:23.433] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:23.440] take a write lock on the database

[12:53:23.494] DELETE the key

HTTP 408 in 5.001800s

[12:53:28.503] release the lock

[12:53:28.513] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:28.521] row still in the database
1
```

The log lines of the first failed removal of case A:

```json
{"timestamp":"2026-12-25T12:53:23.385845Z","level":"WARN","kind":"log","target":"torrust_tracker_core::databases::driver::sqlite::auth_key_store","message":"the delete did not remove exactly one row","driver":"Sqlite3","table":"keys","rows_deleted":0}
{"timestamp":"2026-12-25T12:53:23.385858Z","level":"ERROR","kind":"log","target":"API","message":"the request failed inside the tracker","request_id":"2e595be6-df29-4192-8325-045c7ad2a6d1","operation":"delete key","error":"Failed to remove record from Sqlite3 database, error-code: 0"}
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

Another database session locks the row of the key for 8 seconds with `SELECT ... FOR UPDATE`. The request to remove the
key arrives during that time.

#### Observed Result

```text
##### postgresql (postgres:16)

[12:53:24.642] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:24.648] another session locks the row of the key for 8 s

[12:53:26.152] DELETE the key

HTTP 408 in 5.001600s

[12:53:31.161] wait for the lock to end
lock released

[12:53:33.732] rows left for the key
0

[12:53:33.801] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:33.809] DELETE the key again
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: 3c28be6a-a153-4856-ac69-5a481517e99e)" }
HTTP 500 in 0.001043s

[12:53:33.817] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

##### mysql (mysql:8.0)

[12:53:28.508] announce with a new key
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:28.514] another session locks the row of the key for 8 s

[12:53:30.187] DELETE the key

HTTP 408 in 5.000695s

[12:53:35.261] wait for the lock to end
lock released

[12:53:37.582] rows left for the key
0

[12:53:37.653] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e

[12:53:37.661] DELETE the key again
Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: baaf4801-f531-473f-bca0-d8bf610f0b17)" }
HTTP 500 in 0.000889s

[12:53:37.668] announce again
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e
```

#### Conclusion

**Reproduced** on both databases. The request ends with `408`, the database deletes the row afterwards, and the tracker
goes on accepting the key. Repeating the removal answers `500` and changes nothing.

## Failures and Follow-up

None. The recheck after the fix repeats V1 and V2 with the same scripts.
