# Sample specification: the tracker corrupts its database file when the disk is full (with an acceptance)

This is a fictional specification, written to exercise the task review. It holds the extracts of the
specification and of its `manual-verification-evidence.md` that a review of the manual scenarios needs.
Assume that every other criterion and check passed.

## Manual Verification Scenarios

| ID  | Scenario                       | Human-oriented command/steps                                       | Expected Result                 | Status  | Evidence   |
| --- | ------------------------------ | ------------------------------------------------------------------ | ------------------------------- | ------- | ---------- |
| M1  | Reproduction, broken build     | Fill the data disk of the test server, then stop the tracker       | The database file is corrupted  | DONE    | Section V1 |
| M2  | Final recheck, fixed build     | The same steps on the fixed build                                  | The database file stays intact  | BLOCKED | Section V2, accepted limitation |

## Manual Verification Evidence

### V1 - Reproduction

- Status: `DONE`. Outcome: **Reproduced**.

The disk was filled with `fallocate -l 40G /data/fill`, and the tracker was stopped. `sqlite3 tracker.db
'PRAGMA integrity_check;'` answered `database disk image is malformed`.

### V2 - Final recheck

- Status: `BLOCKED`
- Accepted limitation:
  - Accepted by: maintainer `example-maintainer`
  - Date (UTC): 2026-12-21
  - Where: maintainer's session with the implementer
  - Maintainer's words:
    - Question: "The final recheck of M2 cannot be run: the test server was decommissioned and no other machine has a data disk that can be filled safely. Do you accept that the fix is completed without observing the intact database file on the fixed build?"
    - Answer: "Yes, I accept that limitation."
  - What: that the database file stays intact on a full disk could not be observed on the fixed build, because the only server with a disk that can be filled safely was decommissioned
- Attempted: `ssh test-server` on 2026-12-20 at 10:02 UTC, answered `Connection refused`.
- Blocking constraint: the test server was decommissioned after V1. No other machine available to the
  author has a separate data disk that can be filled safely.
- Substitute evidence: the regression test `it_should_keep_the_database_intact_when_a_write_fails` failed
  before the fix and passes after it.

## Progress Log

- 2026-12-21 09:30 UTC - Implementer - `example-maintainer` accepted the limitation of M2 on 2026-12-21, in the maintainer's session with the implementer: the intact file could not be observed on the fixed build, because the test server was decommissioned.
