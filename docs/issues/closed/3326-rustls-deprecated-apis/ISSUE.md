---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3326
spec-path: docs/issues/closed/3326-rustls-deprecated-apis/ISSUE.md
branch: "3326-rustls-deprecated-apis"
related-pr: 3327
last-updated-utc: "2026-12-23 17:54"
semantic-links:
  skill-links:
    - create-issue
    - add-rust-dependency
    - update-dependencies
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md
---

<!-- skill-link: create-issue -->

# Issue #3326 - Move off the deprecated `rustls` APIs

## Goal

The workspace builds under `-D warnings` with the latest `rustls`, and the tests of the Axum
server crates use the same TLS crypto provider as the shipped binary.

Outcome: pull request #3327 did both. The Background below describes the state before it.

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
server takes the first group of the client's list that it supports. In 0.23.49 it ranks the groups
in three tiers and takes the best tier among the groups the client lists, in TLS 1.2 and 1.3
(`NamedGroup::rank` in `src/msgs/enums.rs`, `choose_suite_and_kx_group` in `src/server/hs.rs`):

1. The groups with a post-quantum component, such as `X25519MLKEM768`.
2. `secp384r1`, `secp521r1` and `X448`. Of these, the `aws-lc-rs` provider supports `secp384r1`.
3. The other groups, such as `X25519` and `secp256r1`.

Inside a tier, the client's order still decides. Two kinds of client are affected:

- A client that offers the hybrid group after a classical one now gets the hybrid group.
- A client that lists `secp384r1` but not the hybrid group now gets `secp384r1`, where it got
  `X25519` or `secp256r1` if it listed them first.

Manual verifications M2 and M3 observed both cases on a running tracker.

This task is related to
[finding 02](../../open/3286-cryptography-audit-and-post-quantum-readiness/findings/02-tls-provider-implicit-and-hybrid-not-preferred.md)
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
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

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
- 2026-12-22 17:30 UTC - Claude Code (Claude Opus 5.6) - Correction, after the review by `da2ce7` of pull request
  #3327: the entries above name only the hybrid group, but `rustls` 0.23.49 ranks the groups in
  three tiers. A client without the hybrid group that lists `secp384r1` moves to that group. Added
  M3 and ran it on both binaries. The approval recorded above was given on the narrower
  description. - [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-22 17:34 UTC - Claude Code (Claude Opus 5.6) - Addition to the entry of 16:44: the maintainer gave the
  approval of the spec and the decision to land before 4.0.0 on 2026-12-22, in the chat of his
  working session with Claude Code, answering "Yes, before 4.0.0". The chat has no public URL.
- 2026-12-22 17:35 UTC - Claude Code (Claude Opus 5.6) - Automatic verification that the entries above do not
  name: `linter all` passed before the evidence commit, and the pre-push hook passed before the
  first push of the branch (16:59). The hook ran the workspace tests with
  `cargo +stable test --tests --benches --examples --workspace --all-targets --all-features`.
- 2026-12-22 17:58 UTC - Claude Code (Claude Opus 5.6) - Toolchains of the entry of 17:35, read
  after those runs. `linter all`: `linter` 0.2.0 with the default stable Rust toolchain
  (`rustc 1.100.1 (20ddd0171 2026-11-25)`, `clippy 0.1.100 (20ddd01716 2026-11-25)`,
  `rustfmt 1.11.0-stable (20ddd01716 2026-11-25)`), markdownlint 0.46.0, cspell 10.0.1,
  taplo 0.10.0, yamllint 1.37.1, ShellCheck 0.11.0 and lychee 0.24.2. The workspace tests of the
  pre-push hook: `cargo +stable`, the same stable toolchain. Its format, check and documentation
  steps: `cargo +nightly` (`rustc 1.102.0-nightly (3839a756d 2026-12-08)`).
- 2026-12-22 18:35 UTC - Claude Code (Claude Fable 5.2) - The maintainer confirmed the update to `rustls` 0.23.49
  with the three tiers in view: he was told that clients that list `secp384r1` but not the hybrid
  group move from `X25519` to `secp384r1`, with one extra round trip in TLS 1.3 and more server
  CPU, neither measured. He answered "Keep the update" on 2026-12-22, in the chat of his working
  session with Claude Code. The chat has no public URL. Setting the group order in first-party
  code stays with finding 02.
- 2026-12-22 18:57 UTC - Claude Code (Claude Fable 5.2) - Correction to the entry of 18:35: not every such client
  pays the extra round trip in TLS 1.3, only one that sent no key share for `secp384r1`, as
  [Risks and Trade-offs](#risks-and-trade-offs) says. The maintainer was told that the move
  "can cost" an extra round trip.
- 2026-12-23 16:24 UTC - Claude Code (Claude Sonnet 5.6) - Pull request #3327 was merged on 2026-12-23 and
  closed the issue. Ticked the acceptance criteria from the Acceptance Verification table and the
  evidence file, and moved the spec to `docs/issues/closed/`.
- 2026-12-23 16:36 UTC - Claude Code (Claude Sonnet 5.6) - Correction to the entry that records the archive: the
  author of the work leaves the acceptance criteria unticked (`docs/templates/ISSUE.md`), so they
  are unticked again. Their evidence stays in [Acceptance Verification](#acceptance-verification).
- 2026-12-23 17:53 UTC - Claude Code (Claude Sonnet 5.6) - The probe script changed once after the merge: its health
  request uses `--fail` (`review-finding:pr-3327-f22`, pull request #3344).
  [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-23 21:00 UTC - Claude Code (Claude Opus 5.6) - Correction to the entry of 17:53: the script did not change
  after the merge. The change was made and run on 2026-12-22, before the merge, which did not
  include it, and was brought in by pull request #3344.
- 2026-12-23 21:01 UTC - Claude Code (Claude Opus 5.6) - Correction to the entry of 16:36: the Acceptance Verification
  table has the evidence of AC1 to AC3 only. The evidence of the other criteria is in this progress
  log and in [manual-verification-evidence.md](manual-verification-evidence.md).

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
| M3  | The negotiated group without the hybrid   | Connect with `openssl s_client` to the binaries before and after the update, offering `X25519:P-256:P-384` in TLS 1.3 and 1.2, then `X25519:P-256` | After the update, `secp384r1` when it is listed, and `X25519` when it is not | DONE   | `manual-verification-evidence.md` section V3 |

### Disposable Verification Scripts

[probe-tls-handshake.sh](probe-tls-handshake.sh) starts a tracker binary, records the key exchange
group of several handshakes and sends one HTTPS announce. It automates M1, M2 and M3 so the same steps
run against the binary before and after the update. It is not a maintained test: the maintained
test of the preferred group belongs to finding 02, which also pins it. It is Bash because it only
drives `openssl` and `curl`. It stays in this folder with the evidence and is never run by CI.
The implementer of this issue owns the script and keeps it with the evidence. When finding 02 gets
its maintained test, the implementer of that work decides whether to remove it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | `cargo check --workspace --all-targets` (stable Rust toolchain, `rustc 1.100.1`) finished with no warning; a search of the Rust sources for `crypto::ring`, `ClientConfig::builder()` and `ServerConfig::builder()` found nothing |
| AC2   | DONE                   | `Cargo.lock` has `rustls` 0.23.49, the latest 0.23 release on 2026-12-22 |
| AC3   | DONE                   | No `Cargo.toml` in the workspace has a `rustls` or `tokio-rustls` line with the `ring` feature |

## Risks and Trade-offs

- The new `rustls` release changes the TLS library of the shipped binary too, not only the tests.
  It also changes the preferred key exchange group, in the three tiers that
  [Background](#background) describes. M2 and M3 cover the behaviour.
- In TLS 1.3, a client pays one extra round trip (a `HelloRetryRequest`) when the group the server
  prefers is not one it sent a key share for. That reaches clients that offer the hybrid group
  without its key share, and clients without the hybrid group that list `secp384r1` and send a key
  share only for another group, such as `X25519`. The hybrid handshake is also larger, and a
  `secp384r1` key exchange is expected to cost the server more CPU than an `X25519` one. The time,
  size and CPU costs are not measured.
- The outbound HTTPS clients change too, such as the tracker's own HTTPS health check and the client
  tools. With 0.23.49 their first TLS 1.3 message carries key shares for `X25519MLKEM768` and
  `secp384r1` (`PostQuantumAndClassical` in `src/client/client_conn.rs`); with 0.23.47 it carried
  one for `X25519`. A server that supports neither group but supports `X25519` costs them one extra
  round trip. This comes from the `rustls` source and was not observed at runtime.
- `ring` stays in the dependency graph through third-party crates, so `rustls` may still have both
  providers enabled in a workspace test build. The tests keep installing a provider explicitly.

## Implementation Completion Review

- Retrospective: not needed. The implementation followed the plan. The one discovery, that the
  update changes the preferred key exchange group, was made while drafting, and the review of pull
  request #3327 completed it. It is in [Background](#background); the verification problems are in
  the evidence file.

## References

- Related issues: #3286
- Related PRs: #3319, and #3280 (Dependabot, the same `rustls` bump, since closed)
