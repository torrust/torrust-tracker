---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3419-ignore-udp-receive-error-probe-lock-file/ISSUE.md
last-updated-utc: "2026-12-29 10:15"
---

# Manual Verification Evidence

## Purpose

Record the reproduction of the bug, and later the recheck of the fix.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29 10:13
- Artifact under test: `develop` at `06679ecaa`
- Operating system / environment: Linux; rustc 1.100.1, cargo 1.100.1, cargo-machete 0.9.1
- Prerequisites and setup performed: clean working tree; the probe folder has no `Cargo.lock`

## Verification Processes

### V1 - Reproduction

- Goal: show that the pre-commit machete step creates the lock file.
- Initial state: `Cargo.lock` absent in the probe folder.
- Status: `DONE`

#### Steps Performed

1. `cargo machete --with-metadata` at the repository root (10:13:13 to 10:13:21 UTC, exit 0).
2. `git status --short`.

#### Observed Result

```text
?? docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/Cargo.lock
```

#### Conclusion

Reproduced: the step created the untracked lock file. It was deleted afterwards.

## Failures and Follow-up

None.
