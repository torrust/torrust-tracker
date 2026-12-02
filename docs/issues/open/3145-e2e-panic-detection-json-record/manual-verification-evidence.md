---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3145-e2e-panic-detection-json-record/ISSUE.md
last-updated-utc: "2026-12-02 18:10"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-02 18:05 to 18:10
- Artifact under test: the PR commit `fix(e2e): [#3145] detect the JSON panic record in the tracker logs`
- Operating system / environment: Linux, stable Rust toolchain, no Docker needed (the check is a pure function over the log text)
- Setup: two temporary tests, removed afterwards (`git status` showed only the intended changes). The first installed the real `panic_record` of `src/bootstrap/logging/report.rs` as the panic hook and wrote the record of a real panic to a file. The second fed that file to the old text check and to the new check.

## Verification Processes

### V1 - Real panic record caught (M1)

The record written by the real panic hook (stable Rust toolchain):

```json
{"timestamp":"2026-12-02T18:05:49.628232Z","level":"ERROR","kind":"panic","target":"torrust_tracker","message":"manual verification panic","location":"src/bootstrap/logging/report.rs:170","thread":"bootstrap::logging::report::tests::tmp_capture_real_panic_record"}
```

Result:

```text
OLD check on panic record says panic: false
NEW check on panic record says panic: true
```

The old check does not see the panic (the bug); the new one does. Status: DONE.

### V2 - Clean run passes (M2)

Logs with one `log` record (`Started on: http://0.0.0.0:7070`):

```text
NEW check on clean run says panic: false
```

Status: DONE.

### Regression test, red then green

`cargo test --lib -p torrust-tracker tracker_container` with the decision extracted but still the old text check: `3 passed; 3 failed` (the three tests that feed a `{"kind":"panic"}` record, with the kind first, last and behind a collector prefix). With the fix: `6 passed; 0 failed`.
