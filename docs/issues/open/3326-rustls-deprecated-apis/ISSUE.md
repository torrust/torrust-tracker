---
schema-version: 1
doc-type: issue
issue-type: task
status: in-review
priority: p2
epic: null
github-issue: 3326
spec-path: docs/issues/open/3326-rustls-deprecated-apis/ISSUE.md
branch: "3326-rustls-deprecated-apis"
related-pr: null
last-updated-utc: "2026-12-22 16:54"
semantic-links:
  skill-links:
    - create-issue
    - add-rust-dependency
    - update-dependencies
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/drafts/cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md
---

<!-- skill-link: create-issue -->

# Issue #3326 - Move off the deprecated `rustls` APIs

## Goal

The workspace builds under `-D warnings` with the latest `rustls`, and the tests of the Axum
server crates use the same TLS crypto provider as the shipped binary.

## Background

- `rustls` 0.23.48 deprecates `rustls::crypto::ring::default_provider` ("no support for
  post-quantum algorithms").
- `rustls` 0.23.49 also deprecates `ClientConfig::builder` in favour of
  `builder_with_provider()`.

The dependency update in pull request #3319 keeps `rustls` at 0.23.47 in `Cargo.lock` for this
reason. The manifests are not pinned, so every `cargo update` moves it again.

All the deprecated calls are in test code. The shipped binary already uses `aws-lc-rs`: `reqwest`
enables that feature of `rustls`, and no production code selects a provider. Only the
`[dev-dependencies]` of the four Axum server crates enable `ring`.

The lockfile update also changes how the shipped server negotiates TLS. In `rustls` 0.23.47 the
server takes the first group of the client's list that it supports. In 0.23.49 it prefers a
post-quantum hybrid group (`X25519MLKEM768`) whenever the client offers one, and the hybrid group
is first in the `aws-lc-rs` default list. This comes from reading the `rustls` source
(`src/server/hs.rs`, `NamedGroup::rank`), and manual verification M2 confirmed it on a running
tracker. Clients that offer
the hybrid group may now negotiate it where they got a classical group before.

This task is related to
[finding 02](../../drafts/cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md)
of the cryptography audit EPIC (#3286) and does not close it. The new preference comes from a
transitive default in `Cargo.lock`: nothing pins it and no test checks it. Finding 02 still has to
select the provider in production code, pin the preference and test it.

This task is classified as `task`: nothing behaves wrongly today.

## Scope

### In Scope

- `[dev-dependencies]` of `packages/axum-server`, `packages/axum-http-server`,
  `packages/axum-rest-api-server` and `packages/axum-health-check-api-server`: replace the `ring`
  feature of `rustls` and `tokio-rustls` with `aws-lc-rs`.
- Test code that installs a provider or builds a client configuration: use `aws-lc-rs` and
  `builder_with_provider()`.
- Update `rustls` in `Cargo.lock` to the latest compatible release.

### Out of Scope

- Selecting the provider in production code, pinning the preferred group and testing both
  (finding 02 of the cryptography audit EPIC).
- The minimum TLS version (finding 03 of the same draft).
- Removing `ring` from `Cargo.lock` where third-party crates require it.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none. This aligns the tests with the provider the binary already uses. The
  decision on how production selects a provider belongs to finding 02.

Pure-Rust providers were considered, after Sylvain Kerkour's article
[Modern cryptography is fast](https://kerkour.com/rust-fast-cryptography) (2026-11-18), which
argues for them on memory-safety grounds. `rustls-graviola` offers `X25519MLKEM768` and needs no C
compiler. It is not proposed here: its README calls the project very new, it includes assembly, it
targets only `x86_64` and `aarch64` CPUs with recent features, and using it in the tests only would
make them differ from the binary. It is an option to evaluate under finding 02.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                              | Notes / Expected Output                                              |
| --- | ------ | --------------------------------- | -------------------------------------------------------------------- |
| T1  | DONE   | Move the test code to `aws-lc-rs` | No deprecated `rustls` call is left; tests pass on the current lock  |
| T2  | DONE   | Update `rustls` in `Cargo.lock`   | `cargo check --workspace --all-targets` passes with `-D warnings`    |

## Commit Points

| Task | Coherent change set               | Commit policy                  |
| ---- | --------------------------------- | ------------------------------ |
| T1   | Dev-dependencies and test code    | Commit after the tests pass.   |
| T2   | `Cargo.lock` only                 | Commit after the check passes. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3326-rustls-deprecated-apis/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Implementation completed
- [x] Automatic verification completed
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-22 13:40 UTC - Claude Code (Claude Sonnet 5.6) - Drafted the spec after updating
  `rustls` to 0.23.49 locally: `cargo check --workspace --all-targets` failed on the two
  deprecations in `packages/axum-server/tests/idle_connections.rs`.
- 2026-12-22 16:40 UTC - Claude Code (Claude Sonnet 5.6) - Recorded that `rustls` 0.23.49 changes the
  preferred key exchange group of the server, read from the `rustls` source.
- 2026-12-22 16:43 UTC - Claude Code (Claude Sonnet 5.6) - Filed as a standalone task related to finding 02,
  not as a subissue of #3286, on the advice of the session that coordinates that EPIC.
- 2026-12-22 16:44 UTC - Claude Code (Claude Sonnet 5.6) - The maintainer approved the spec and decided that it
  lands before 4.0.0. Created issue #3326.
- 2026-12-22 16:54 UTC - Claude Code (Claude Fable 5.2) - Implemented T1 and T2. The tests of the four Axum
  server crates pass with `rustls` 0.23.49. Ran M1 and M2: the server chooses `X25519MLKEM768` when
  the client offers it after `X25519`, which it did not with 0.23.47. No retrospective: see
  [Implementation Completion Review](#implementation-completion-review). -
  [manual-verification-evidence.md](manual-verification-evidence.md)

## Acceptance Criteria

- [ ] AC1: No first-party code calls a deprecated `rustls` API.
- [ ] AC2: `Cargo.lock` has the latest `rustls` 0.23 release.
- [ ] AC3: No first-party manifest enables the `ring` feature of `rustls` or `tokio-rustls`.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo check --workspace --all-targets`
- `cargo test` for the four Axum server packages, then the workspace tests
- Pre-push checks

### Manual Verification Scenarios

| ID  | Scenario                                  | Human-oriented command/steps                                                                 | Expected Result                        | Status | Evidence                                     |
| --- | ----------------------------------------- | -------------------------------------------------------------------------------------------- | -------------------------------------- | ------ | -------------------------------------------- |
| M1  | A TLS tracker still serves after the update | Run the tracker with a TLS certificate and send an HTTPS announce to the HTTP tracker | The handshake succeeds and the tracker answers | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | The negotiated group after the update     | Connect with `openssl s_client` (OpenSSL 3.5 or later), offering `X25519:X25519MLKEM768`, then `X25519` only | `X25519MLKEM768`, then `X25519`         | DONE   | `manual-verification-evidence.md` section V2 |

### Disposable Verification Scripts

[probe-tls-handshake.sh](probe-tls-handshake.sh) starts a tracker binary, records the key exchange
group of three handshakes and sends one HTTPS announce. It automates M1 and M2 so the same steps
run against the binary before and after the update. It is not a maintained test: the maintained
test of the preferred group belongs to finding 02, which also pins it. It is Bash because it only
drives `openssl` and `curl`. It stays in this folder with the evidence and is never run by CI.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | `cargo check --workspace --all-targets` (stable Rust toolchain, `rustc 1.100.1`) finished with no warning; a search of the Rust sources for `crypto::ring`, `ClientConfig::builder()` and `ServerConfig::builder()` found nothing |
| AC2   | DONE                   | `Cargo.lock` has `rustls` 0.23.49, the latest 0.23 release on 2026-12-22 |
| AC3   | DONE                   | No `Cargo.toml` in the workspace has a `rustls` or `tokio-rustls` line with the `ring` feature |

## Risks and Trade-offs

- The new `rustls` release changes the TLS library of the shipped binary too, not only the tests.
  It also changes the preferred key exchange group. A hybrid handshake is larger, and a client
  that offers the hybrid group without sending its key share pays one extra round trip. M1 and M2
  cover the behaviour; the cost is not measured.
- `ring` stays in the dependency graph through third-party crates, so `rustls` may still have both
  providers enabled in a workspace test build. The tests keep installing a provider explicitly.

## Implementation Completion Review

- Retrospective: not needed. The implementation followed the plan. The one discovery, that the
  update changes the preferred key exchange group, was made while drafting and is in
  [Background](#background); the verification problems are in the evidence file.

## References

- Related issues: #3286
- Related PRs: #3319, and #3280 (Dependabot, the same `rustls` bump, to be closed once this lands)
