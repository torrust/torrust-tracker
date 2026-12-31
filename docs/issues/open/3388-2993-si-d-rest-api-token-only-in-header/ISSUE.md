---
schema-version: 1
doc-type: issue
issue-type: task
status: in-progress
priority: p2
epic: 2993
github-issue: 3388
spec-path: docs/issues/open/3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md
branch: "3388-si-d-rest-api-token-only-in-header"
related-pr: 3445
last-updated-utc: "2026-12-31 09:48"
semantic-links:
  skill-links:
    - create-issue
    - handle-secrets
    - use-rest-api
    - write-unit-test
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/handle-secrets/SKILL.md
    - .claude/skills/use-rest-api/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/issues/open/2993-secrets-and-client-error-text/EPIC.md
    - docs/issues/closed/2999-2993-si-a-keep-secrets-out-of-errors-and-logs/ISSUE.md
    - docs/issues/open/144-api-v2-correct-response-codes/EPIC.md
    - docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - packages/axum-rest-api-server/src/v1/middlewares/auth.rs
---

<!-- skill-link: create-issue -->

# Issue #3388 - SI-D The REST API accepts the admin token only in the `Authorization` header

Sub-issue of EPIC #2993 (Keep secrets out of errors, logs and client replies, and make client error text safe).

## Goal

The REST API server stops accepting the admin token in the `token` query parameter. The only accepted form is the header `Authorization: Bearer <token>`. A request that sends only `?token=` is refused with a text that tells the client to send the header.

This is a breaking change of the REST API v1. It lands before the next tracker release, which is a major version.

## Background

A URL, with its query, is written to proxy, browser and server logs. SI-A (#2999) dealt with the tracker's side of that: the REST client sends the token only in the header, the documentation and the skills teach the header, and the request logs of the three HTTP servers show `***` in place of the `token` value. The server still accepts the query form, so an old client, a script or a monitoring scrape can keep sending the token in the URL, where every proxy in front of the tracker can log it. The EPIC's Outcome says so: "The server still accepts both".

Finding 07 of the cryptography audit (EPIC #3286, `docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/07-rest-api-token-recommendations.md`) records the same gap. The maintainer decided on 2026-12-10, in the working session of that audit, that the server stops accepting the query form before the next tracker release, as a new sub-issue of this EPIC. The EPIC specification records it since 2026-12-17 as a planned sub-issue under "Left open", with the matching exception in its Out of Scope list.

The facts below were checked against `develop` `67aacb68e` on 2026-12-10 and again against `bd4d189bf` on 2026-12-28; the middleware did not change in between.

### The code today

`packages/axum-rest-api-server/src/v1/middlewares/auth.rs`:

- The middleware `auth` extracts `Query<QueryParams>`, where `QueryParams { token: Option<String> }` is a public type.
- It takes the token from the header when there is one, and falls back to the query parameter otherwise (the arm `(None, Some(token_from_get_param))`).
- A header that is present always wins: a valid header with a wrong query token is served, and a wrong or malformed header with a valid query token is refused.
- A duplicated `token` parameter (`?token=a&token=b`) is rejected by the `Query` extractor with `400` before authentication.

The replies of the middleware, all `500` in the v1 frame `Unhandled rejection: Err { reason: "<reason>" }` (rule 10 of the client error text ADR):

| Case | Reason today |
| --- | --- |
| No header and no `token` parameter | `unauthorized: send the header Authorization: Bearer <token>` |
| A token that is not configured (header or query) | `unauthorized: the token is not valid` |
| An `Authorization` header that is not `Bearer <token>` | `unauthorized: the Authorization header must be Bearer <token>` |

### Where `token=` still appears

Outside `docs/issues/` and `docs/pr-reviews/`, 41 lines in 14 files contain `token=` (`git grep -n "token="`). One of them is not about the admin token (`cancellation_token=` in the lifecycle logging ADR). Each one is listed in task T1 with what happens to it. In short:

| Group | Files | What happens |
| --- | --- | --- |
| The middleware and its unit tests | `packages/axum-rest-api-server/src/v1/middlewares/auth.rs` | The fallback and `QueryParams` are removed; the query cases become refusal cases |
| Tests that use the query form only as a convenient valid credential | `packages/axum-rest-api-server/src/routes.rs` (4 lines) | Move to the header |
| The contract test that pins the query form | `packages/axum-rest-api-server/tests/server/v1/contract/authentication.rs` (`it_should_allow_the_token_query_param_to_be_at_any_position_in_the_url_query`) | Becomes the refusal test at the server boundary |
| Tests of the log masking | `packages/axum-server/src/request_log.rs`, the `request_logging.rs` of the REST API and of the health-check API, `tests/http_health_check.rs` | Kept: an old client still sends the parameter and the log must still mask it |
| Tests that the REST client strips the URL from an error | `packages/rest-api-client/src/v1/client.rs` (2 lines) | Kept: a caller can still put anything in the URL it passes |
| Text that says the server accepts both forms | the module documentation of `auth.rs`, `packages/axum-rest-api-server/src/lib.rs`, `src/lib.rs`, `docs/containers.md`, the skills `use-rest-api` and `handle-secrets`, `packages/axum-server/src/request_log.rs`, the secrecy ADR | Rewritten: the server refuses the query form |

### Who still sends the query form

Read on GitHub on 2026-12-10; none of these is in this repository:

- **Torrust Index** (`torrust/torrust-index`, `src/tracker/api.rs`): its tracker API client adds the token as a query parameter to every request (`TOKEN_PARAM_NAME = "token"`, `.query(&self.token_param)`). It stops working against a tracker with this change until it sends the header.
- **Torrust Tracker Deployer** (`torrust/torrust-tracker-deployer`, `docs/e2e-testing/manual/prometheus-verification.md`): the Prometheus scrape configuration sends the token with `params: token: [...]`, and its documentation uses `?token=` in `curl` examples.
- `torrust/torrust-compose` and `torrust/torrust-demo` hold environment files with a token; whether their Prometheus configuration uses `params` was not read.

Read again on 2026-12-30, which corrects the two points above about Prometheus: the Deployer's template `templates/prometheus/prometheus.yml.tera` generates `params: token:`, so every deployment made with it sends the query form, and `torrust/torrust-demo` sends it in `share/container/default/config/prometheus.yml`. A code search of `torrust-compose` found no use.

Prometheus is the most likely use outside the project: a scrape of `/api/v1/metrics` or `/api/v1/stats?format=prometheus`. The header form in a scrape configuration is:

```yaml
scrape_configs:
  - job_name: tracker_metrics
    metrics_path: /api/v1/metrics
    params:
      format: [prometheus]
    authorization:
      type: Bearer
      credentials_file: /etc/prometheus/tracker_api_admin_token.secret
```

Work in those repositories is not part of this issue (see Out of Scope and decision D6).

## Maintainer Decisions

Decided on 2026-12-10: the query form is removed, not deprecated, and before the next tracker release.

Decided on 2026-12-28, when the maintainer approved this specification with the recommended option of every decision below:

| Decision | Approved |
| --- | --- |
| D1 | Option A: a text of its own, `unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>`, status `500` in the v1 frame |
| D2 | Option A: a request with a valid header is served and its `token` parameter is ignored |
| D3 | Option A: amend the secrecy ADR and the client error text ADR, and add one sentence to the Constraints of EPIC #144. No new ADR |
| D4 | The release-note line below, and option A: one sentence in the user documentation, with the Prometheus example in `docs/containers.md` |
| D5 | Option A: the README recipe changes in the implementation pull request, in a commit of its own, to 32 bytes |
| D6 | The author writes one brief per repository for the maintainer; this issue does not wait for them |

The options and their pros and cons are kept below as the record of what was weighed. The recommended option comes first in each table.

### D1. The reply to a request that sends only `?token=`

The client error text ADR classes a missing or wrong admin token as **Refused**: the text says what was refused and what the client can do about it. In every option the status stays `500` in the v1 frame (D3), and the server never compares the value of the parameter with the configured tokens, so the reply is the same for a valid and an invalid query token and tells nothing about it.

| Option | Reason sent | Pros | Cons |
| --- | --- | --- | --- |
| **A. A text of its own (recommended)** | `unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>` | The operator of an old client reads the exact cause: the token was sent, in a place the server refuses. It is the upgrade note delivered at the moment of failure | The middleware keeps looking for the name `token` in the query (its presence only). A little code that exists for old clients |
| B. The same reply as no credentials | `unauthorized: send the header Authorization: Bearer <token>` | The least code: the middleware no longer reads the query at all. The text already says what to do | The client did send a token and is told to send one. Someone who upgrades must connect "it worked yesterday" with the release notes |
| C. A `400` with the text of A | as A, status `400` | A status that says "your request is wrong" | Every other authentication failure of v1 is `500` (rule 10); one `400` among them is a new inconsistency. The right statuses are API v2 (EPIC #144) |

The text of A avoids "no longer": the sentence stays true in every later version.

### D2. A request with a valid header that also carries `?token=`

| Option | Pros | Cons |
| --- | --- | --- |
| **A. Serve it and ignore the parameter (recommended)** | It is what the server does today (the header wins) and what it does with any query parameter it does not know. Nothing breaks for a client that sends both | The token stays in the URL of that client and nobody is told. The request log still masks it |
| B. Refuse it with the text of D1 | It forces the client to stop putting the token in the URL | It breaks a request that is correctly authenticated, for a parameter the server does not use |

With D1 option A and D2 option A the rule is: the header decides; the `token` parameter is only looked at when there is no `Authorization` header. A duplicated `token` parameter then follows the same rule (today it is a `400` from the query extractor): refused with the D1 text without a header, ignored with one.

### D3. The status code and the v1 "additive-only" rule

Not a choice, but it needs the maintainer's eyes. EPIC #144 says "v1 stays additive-only", and rule 10 of the client error text ADR keeps v1 statuses and body shapes. This issue removes an accepted input of v1, which is a breaking change, on the maintainer's decision of 2026-12-10 and for a security reason: a secret must not travel in a URL. It changes no status and no body shape: the refusal is a `500` in the v1 frame like every other authentication failure, and becomes `401` in API v2.

Where to record the exception:

| Option | Pros | Cons |
| --- | --- | --- |
| **A. Amend the two ADRs that already hold the rule (recommended)** | The secrecy ADR (`20260822094338`) already has the SI-A rule "the token travels in the header; a client may put it in the query": it becomes "the server refuses the query form". The client error text ADR (`20261125175726`) gets one row in its REST API table for the new refusal. One sentence in the Constraints of EPIC #144 names the exception. No new document | The decision is spread over two ADRs and one EPIC |
| B. A new ADR "The REST API accepts the admin token only in the `Authorization` header" | One place for the decision, its alternatives (deprecate, a configuration switch) and the v1 exception | A whole ADR for a decision with one reason and no open alternative |

### D4. Release-note wording and upgrade note

The tracker keeps no changelog (rule 4 of the client error text ADR): the pull request description lists the change and the notes of the GitHub release summarize it. The EPIC's Outcome section "For the release notes" is where this EPIC collects them. Proposed line, replacing "The server still accepts both":

> **Breaking (REST API):** the server no longer accepts the admin token in the `token` query parameter (`?token=<token>`). Send it in the header `Authorization: Bearer <token>`. A request with only `?token=` is refused with `unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>` (status `500`, as every authentication failure of API v1). Update scripts, monitoring and clients before you upgrade: in `curl`, `-H "Authorization: Bearer <token>"`; in a Prometheus scrape configuration, replace `params: token: [...]` with an `authorization` block (`type: Bearer`, `credentials` or `credentials_file`). The REST client of this workspace (`torrust-tracker-rest-api-client`) already sends the header. In the crate `torrust-tracker-axum-rest-api-server`, the public type `v1::middlewares::auth::QueryParams` is removed.

Where the upgrade note lives. The repository has no general upgrade guide for 4.0.0; `docs/logging.md` has a section "Changes in 4.0.0" for the logging changes only, and `docs/containers.md` is where the REST API examples for operators are:

| Option | Pros | Cons |
| --- | --- | --- |
| **A. The release-note line above, plus one sentence where the user documentation says today that the server accepts both (recommended)** | `docs/containers.md`, the rustdoc of `src/lib.rs` and of the REST API server crate, and the skill `use-rest-api` say "the server does not accept `?token=`; send the header", with the Prometheus example in `docs/containers.md`. Someone who reads the documentation of the new version finds it without the release notes | A few more lines of documentation to keep |
| B. The release-note line only | Nothing to keep | The documentation of the new version is silent about a form that old guides on the web still teach |

### D5. The README token recipe (finding 07 of the cryptography audit)

`README.md` (line 172) creates the admin token with `gpg --armor --gen-random 1 10`: 10 random bytes, 80 bits. The audit recommends 128 bits or more.

| Option | Pros | Cons |
| --- | --- | --- |
| **A. Change it in the implementation pull request of this issue, in a commit of its own (recommended)** | One line, in the same release, next to the other token documentation this issue edits. The audit finding is then closed by a merged change and only links here | It is not part of "remove the query form"; the pull request carries two topics |
| B. Leave it to the cryptography audit EPIC | Each change stays with the issue that found it | Finding 07 has no sub-issue of its own in EPIC #3286, which sent its other half here; a one-line fix would need a new issue |

If A, the size: **32 bytes** (`gpg --armor --gen-random 1 32`, 256 bits, a 44-character token; recommended, the common size for a long-lived API token, and it costs nothing) or 16 bytes (128 bits, the audit's minimum). The token is base64 and may hold `+`, `/` and `=`; that is safe in a header, in TOML and in an environment variable, and with the query form gone it is never URL-encoded.

### D6. The other Torrust repositories

The Index and the Deployer (see "Who still sends the query form") break against a tracker with this change. This session works only in this repository. Proposed: the author writes one brief per repository (what to change, how to test it) and hands them to the maintainer, who decides who opens those issues and when. This issue does not wait for them: the tracker's `develop` is not what they run.

The alternative is to hold the implementation pull request until the Index sends the header. Recommended against: the Index's own tests run against a released tracker image, so nothing breaks there until it moves to the new version.

## Scope

### In Scope

- The authentication middleware of the REST API server reads the token only from the `Authorization` header. The fallback to the query parameter and the public type `QueryParams` are removed.
- The reply to a request that sends only `?token=`, as decided in D1 and D2.
- Every line outside `docs/issues/` and `docs/pr-reviews/` that contains `token=`, or that says the server accepts the query form, is moved to the header, rewritten, or kept with its reason (a test of the refusal, of the log masking or of the client's URL stripping).
- The ADR amendments of D3, the release-note line of D4 and the documentation sentence of D4.
- The EPIC specification: a row for SI-D in the Subissues table and the Outcome line "The server still accepts both".
- The README token recipe (D5): 32 random bytes.
- Manual evidence on a running tracker.

### Out of Scope

- **The request-log masking stays.** `redact_uri` and `RedactedMakeSpan` keep replacing the value of `token` with `***`: an old client still sends the parameter, and a refused request is logged like any other.
- Status codes and body shapes of API v1 (EPIC #144, API v2). The refusal stays a `500` in the v1 frame.
- The Torrust Index, the Deployer and the other repositories (D6).
- The other ideas of audit finding 07: refusing to start with the example token `MyAccessToken`, and anything about the development configurations.
- The REST client (`packages/rest-api-client`): it sends only the header since SI-A. Its generic `get_request` still accepts any path and query a caller builds; that is not an authentication form of the client.
- Token scopes, expiry or rotation.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md` (its SI-A amendment, "secrets wherever they travel", says a client may put the admin token in the query), `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md` (the class **Refused**, rule 4 on release notes, rule 10 on API v1, and the REST API table of texts), `docs/adrs/20260623200526_adopt_contract-first_architecture_for_rest_api.md`.
- ADRs to create: none. D3 option A amends the two ADRs above.
- The exception to "v1 stays additive-only" is recorded in those amendments and in one sentence of the Constraints of EPIC #144.

During implementation, stop and create an ADR when a decision this specification did not foresee affects the authentication contract.

## Design and Ownership Review

Not applicable. The change is inside one synchronous middleware function and its tests; it starts no process and owns no resource.

Design of the change (with D1 A and D2 A):

- `auth` no longer takes `extract::Query<QueryParams>`. The header is read as today.
- When there is no `Authorization` header, the middleware looks for a parameter named `token` in the query of the request URI, decoding names as a handler would (its presence only; the value is never compared) and picks between two refusals: the new one when it is there, `unauthorized: send the header ...` when it is not.
- `AuthError` gets one variant for the new refusal, and one response function beside the three that exist.
- A malformed query can no longer make the middleware answer `400`: the query is only searched for a name. A handler that reads its own query parameters still rejects them as before.

## Bug-Fix Process

Not applicable. The query form is documented behaviour that the maintainer decided to remove, not a defect.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T0  | DONE | Baseline on a running tracker | Before any change, run scenario M1 on `develop` and record that `?token=` is served today (`manual-verification-evidence.md`, section V0) |
| T1  | DONE | Re-run the inventory | `git grep -n "token="` and a search for the phrases "GET param", "query parameter" and "accepts" near "token", outside `docs/issues/` and `docs/pr-reviews/`. Record every line with its decision (move, rewrite, keep and why) in the evidence file. The table in Background is the starting point, not the result |
| T2  | DONE | The middleware refuses the query form | Unit tests of `auth.rs` first (red), then the change. Cases: only `?token=` with a configured token, with a wrong token, with an empty value, at any position, duplicated: all refused with the D1 text and the handler does not run; a valid header with `?token=` (any value): served (D2); a wrong or malformed header with a valid `?token=`: refused as today. `QueryParams` is removed |
| T3  | DONE | The tests that used the query form as a credential send the header | `packages/axum-rest-api-server/src/routes.rs`: the four requests with `?token=test-token` and the `a_wrong_token` case |
| T4  | DONE | The server-boundary test | `tests/server/v1/contract/authentication.rs`: `it_should_allow_the_token_query_param_to_be_at_any_position_in_the_url_query` becomes a test that a started server refuses a request whose only credential is `?token=<configured token>`, with the status and the D1 text |
| T5  | DONE | The log-masking tests still pass and still say why | `request_logging.rs` of the REST API and of the health-check API, `packages/axum-server/src/request_log.rs`, `tests/http_health_check.rs`: no assertion changes; their comments say the parameter comes from an old client, not that the server accepts it. Changed on 2026-12-31 (review-finding:pr-3445-f4): the REST API test sends the header with its two requests that carry the parameter, adds a request with the parameter only, and asserts that the first is served, the last refused and both logged with a redacted URI |
| T6  | DONE | Documentation, rustdoc and skills | The module documentation of `auth.rs` (one way to provide the token), `packages/axum-rest-api-server/src/lib.rs`, `src/lib.rs`, `docs/containers.md` (with the Prometheus example, D4), the skills `use-rest-api` and `handle-secrets` (and their version numbers) |
| T7  | DONE | ADR amendments | D3 option A: the secrecy ADR and the REST API table of the client error text ADR; one sentence in the Constraints of EPIC #144 |
| T8  | DONE | The EPIC specification | Row 4 (SI-D) of the Subissues table, and the "Left open" bullet "Planned subissue, not filed yet" points to it: both in the spec-only pull request. The Outcome line "The server still accepts both" becomes the D4 release-note line in the implementation pull request. The row is set to `DONE` by the close-out |
| T8b | DONE | One wrong line of the EPIC specification, in the spec-only pull request | The bullet "UDP trackers are not started in private mode" says that a private configuration with a UDP tracker "will exit with code 1". Configuration and semantic-validation errors exit with code `2` (`USAGE_ERROR`, `src/bootstrap/exit_code.rs` and `Error::exit_code` in `src/bootstrap/app.rs`; `docs/logging.md`, "Exit codes"). The line becomes "will exit with code 2 (the usage-error code)". Added on the maintainer's decision of 2026-12-28; not part of removing the query form |
| T9  | DONE | The README token recipe | `gpg --armor --gen-random 1 32` (D5) |
| T10 | DONE | Manual verification | Scenarios M1 to M5 on a running tracker, recorded in `manual-verification-evidence.md` |
| T11 | DONE | Hand-over notes for the other repositories | One brief per repository (the Index, the Deployer), given to the maintainer (D6); the author opens nothing in those repositories |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T0, T1 | The evidence file with the baseline and the inventory | Commit before the first code change |
| T2 | The middleware and its unit tests | Commit after the focused tests pass and the test-design review is recorded |
| T3, T4 | The route tests and the contract test | One commit; after `cargo test -p torrust-tracker-axum-rest-api-server` passes |
| T5 | Comments of the log-masking tests | One commit; no assertion changes |
| T6 | Documentation, rustdoc and skills | One commit after `linter all` |
| T7, T8 | ADR amendments and the EPIC specification | One commit |
| T8b | The exit-code line of the EPIC specification | A commit of its own in the spec-only pull request |
| T9 | The README recipe | A commit of its own, so it can be dropped or reverted alone |
| T10 | The evidence of the manual run and the acceptance review | Commit after the scenarios are recorded |

For the tests of T2 and T4, use the `write-unit-test` skill: the smallest behaviour-focused increment, then, once it passes, the prose-first Arrange-Act-Assert review, recorded in the evidence file before the commit. Every commit uses a Conventional Commit message with the narrow scope and is signed.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2993-si-d-rest-api-token-only-in-header/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (2026-12-28)
- [x] GitHub issue created and issue number added to this spec (#3388, 2026-12-28)
- [x] Spec-only PR merged into `develop` before implementation (3392, 2026-12-29)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-10 12:43 UTC - Claude Code (Claude Fable 5.2), SI-D session - Drafted the specification from the maintainer's decision of 2026-12-10 (remove the query form before the next release) and the facts checked on `develop` `67aacb68e`. Decisions D1 to D6 wait for the maintainer. Not approved; no GitHub issue created.
- 2026-12-28 11:41 UTC - Claude Code (Claude Fable 5.2), SI-D session - Rechecked the facts against `develop` `bd4d189bf`: the middleware is unchanged, the audit is now EPIC #3286 in `docs/issues/open/`, and the EPIC specification lists this work as a planned sub-issue. Added T8b (the exit-code line of the EPIC specification). Still not approved; no GitHub issue created.
- 2026-12-28 12:12 UTC - Claude Code (Claude Fable 5.2), SI-D session - The maintainer approved the specification with the recommended option of every decision (D1 A, D2 A, D3 A, D4 A, D5 A with 32 bytes, D6) and T8b. Recorded them under "Maintainer Decisions".
- 2026-12-28 12:13 UTC - Claude Code (Claude Fable 5.2), SI-D session - Created the GitHub issue #3388 as `josecelano-bot` and moved this specification to `docs/issues/open/`. GitHub did not store the issue type `Task` and refused the sub-issue link under #2993, because the contributor account has no push access; both wait for the maintainer. A spec-only pull request comes first (branch `3388-si-d-rest-api-token-only-in-header-spec`).
- 2026-12-28 12:25 UTC - Claude Code (Claude Fable 5.2), SI-D session - Opened the spec-only pull request 3392. It also carries task T8b (the exit-code line of the EPIC specification) in a commit of its own.
- 2026-12-28 12:30 UTC - Claude Code (Claude Fable 5.2), SI-D session - Review of pull request 3392 (review-finding:pr-3392-f1): AC6 allowed a remaining `token=` only in tests, so the documentation sentence that D4 requires ("the server does not accept `?token=`") would have failed it. AC6 now also allows text that says the server refuses the query form.
- 2026-12-29 13:26 UTC - Claude Code (Claude Sonnet 5.6), SI-D session - Pull request 3392 was merged at 11:42 UTC and the implementation branch was cut from `develop` `1ba5743bb`. Recorded the baseline (V0: `?token=` is served) and the inventory of T1 in `manual-verification-evidence.md`.
- 2026-12-30 14:45 UTC - Claude Code (Claude Sonnet 5.6), SI-D session - Implemented T2 to T10 and recorded the verification. Differences from the plan: the route tests were committed before the middleware change, and the server tests in the same commit as the middleware, so that every commit passes its tests; four server tests of the query form became one; `docs/security/operator-guide.md` was added to T6; AC6 now also names the tests of D2, which T2 requires and which the old wording did not allow. No retrospective: see the Implementation Completion Review.
- 2026-12-30 14:50 UTC - Claude Code (Claude Sonnet 5.6), SI-D session - Opened the implementation pull request 3445, with the release-note line of D4 in its description (AC8).
- 2026-12-30 14:55 UTC - Claude Code (Claude Sonnet 5.6), SI-D session - Wrote the briefs of T11 (the Index, the Deployer and the Demo) and gave them to the maintainer; nothing was opened in those repositories. The Deployer generates the query form from its Prometheus template and the Demo sends it, so the pull request description and the Background section say so.
- 2026-12-30 18:16 UTC - Claude Code (Claude Fable 5.2), SI-D session - Rebased the branch on `develop` twice on 2026-12-30, each time for a conflict in `docs/security/operator-guide.md`: first with the database TLS mode change, then with the TLS 1.3 change. After the second, no change of the release plan is left unmerged on this branch, so the section "Planned Before 4.0.0" of the guide became "Changes Decided for 4.0.0" and lists the four merged changes; no other page linked to the old heading. The pre-push and pre-commit checks passed after each rebase. Between the rebases, the review of `coderabbitai[bot]` was processed (three findings, record in `docs/pr-reviews/pr-3445-review/PR-REVIEW.md`).
- 2026-12-31 09:42 UTC - Claude Code (Claude Fable 5.2), SI-D session - Unticked the fourteen acceptance criteria (review-finding:pr-3445-f6). The author of the work had ticked them in the commit "docs(issues): [#3388] record the implementation and its verification"; the issue template and the `implement-task` and `commit-changes` skills leave the ticks to a reviewer. The author's own results stay in the Acceptance Verification table, and the checkpoint "Reviewer validated acceptance criteria and updated checkboxes" stays open.
- 2026-12-31 09:44 UTC - Claude Code (Claude Fable 5.2), SI-D session - Correction of the entry of 2026-12-30 18:16 (review-finding:pr-3445-f5). It said that the pre-push and pre-commit checks passed after each rebase, and for the second rebase it was written before they ran. The times of 2026-12-30: the second rebase ended at 18:16:31 UTC (the committer time of its last commit); the commit with that entry was made at 18:17:06 UTC, and its pre-commit hook passed then; the run of `./contrib/dev-tools/git/hooks/pre-push.sh` ended at 18:19:47 UTC (the modification time of its saved output), all 6 steps passed in 1m 49s; GitHub records the push at 18:21:59 UTC. The checks did pass before the push, but the entry stated a result that did not exist yet. The other entries of this log and of the review audit were compared with the commit, reply and pull request times; no other entry is ahead of its event.
- 2026-12-31 09:48 UTC - Claude Code (Claude Fable 5.2), SI-D session - Processed the review 6572520790 of `da2ce7` on pull request 3445 (three Minor findings inline and six Nit or Suggestion items in its body; record in `docs/pr-reviews/pr-3445-review/PR-REVIEW.md`). Besides the two entries above: the request log test of the REST API has a served and a refused request with the token in its URL again (T5 and AC5), a comment line of that test is wrapped, `TOKEN_PARAM_NAME` is documented, the operator guide creates a token of 32 bytes as the README does, finding 07 of the cryptography audit names this issue as its fix, and two `last-updated-utc` stamps are current. The token inventory of the evidence file is recounted (40 lines). The pre-push script passed on these changes at 09:47 UTC, before this entry and before the push.

## Acceptance Criteria

- [ ] AC1: A request whose only credential is `?token=<a configured token>` is refused by the REST API server, the handler does not run, and the reply is the one decided in D1.
- [ ] AC2: The reply of AC1 is the same for a configured token, a wrong token and an empty value: the server does not compare the value of the parameter.
- [ ] AC3: A request with a configured token in `Authorization: Bearer` is served, with or without a `token` query parameter (D2).
- [ ] AC4: The replies for no credentials, a wrong header token and a malformed header are unchanged.
- [ ] AC5: The request log still shows `token=***` for a request that carries the parameter, refused or served.
- [ ] AC6: No line outside `docs/issues/` and `docs/pr-reviews/` teaches the query form or says the server accepts it. Every remaining `token=` is one of these, and the inventory in the evidence file says which: text that says the server refuses the query form (the documentation sentence of D4, the rustdoc and the skills), a test of the refusal or of the parameter being ignored (D2), a test of the log masking or of the client's URL stripping, or a line that is not about the admin token.
- [ ] AC7: The decision is recorded in the two ADRs and in EPIC #144 (D3), and the EPIC specification has the SI-D row and the new Outcome line.
- [ ] AC8: The description of the implementation pull request holds the release-note line of D4.
- [ ] AC9: The README recipe creates a token of 32 random bytes (D5).
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all` (stable Rust toolchain for clippy, nightly Rust toolchain for `cargo +nightly fmt --all -- --check`)
- `cargo test -p torrust-tracker-axum-rest-api-server`, `cargo test -p torrust-tracker-axum-server`, `cargo test -p torrust-tracker-axum-health-check-api-server`, `cargo test -p torrust-tracker-rest-api-client`
- `cargo test --doc --workspace` (the rustdoc examples change)
- `cargo test --tests --benches --examples --workspace --all-targets --all-features`
- The pre-push checks

### Manual Verification Scenarios

On a tracker started with `cargo run` and the default development configuration (token `MyAccessToken`, REST API on `127.0.0.1:1212`).

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | Only the query form | `curl -i "http://127.0.0.1:1212/api/v1/stats?token=MyAccessToken"` | Before the change (V0): `200` with the stats. After: `500` with the D1 text | DONE | `manual-verification-evidence.md` sections V0 and V1 |
| M2  | The header | `curl -i -H "Authorization: Bearer MyAccessToken" http://127.0.0.1:1212/api/v1/stats` | `200` with the stats | DONE | section V2 |
| M3  | The header and the query form | `curl -i -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/stats?token=anything"` | `200` with the stats (D2) | DONE | section V3 |
| M4  | A wrong token in the query form | `curl -i "http://127.0.0.1:1212/api/v1/stats?token=wrong"` | The same reply as M1 after the change, byte for byte | DONE | section V4 |
| M5  | The request log | The tracker log of M1 and M3, with `trace_filter = "debug"` | The `request` lines show `uri=/api/v1/stats?token=***`; `MyAccessToken` appears in no log line | DONE | section V5 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Every recorded command result names the toolchain that produced the binary.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned. The scenarios are five `curl` commands.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE | V1; unit refusal cases; the server test of the query form |
| AC2   | DONE | V1 and V4 are identical; unit cases `a_configured_token`, `a_token_that_is_not_configured`, `an_empty_value` |
| AC3   | DONE | V2 and V3; the served unit cases |
| AC4   | DONE | The unit tests of the other three replies are unchanged and pass |
| AC5   | DONE | V5; the `request_logging` tests |
| AC6   | DONE | Token Inventory After the Change in the evidence file |
| AC7   | DONE | Amendments of the two ADRs, the Constraints of EPIC #144, row 4 and the release notes of the EPIC specification |
| AC8   | DONE | Section "Release note" of the description of pull request 3445 |
| AC9   | DONE | `README.md`; V6 |

## Risks and Trade-offs

- **Clients outside this repository break.** The Torrust Index and Prometheus configurations written from the Deployer's documentation send the query form. Mitigation: the D1 text names the cause in the reply, the release-note line and the documentation show the header form, and D6 hands a brief per repository to the maintainer. It is a major version.
- **The refusal is a `500`.** Monitoring that alerts on `5xx` of the REST API will fire for an old client. It already does for a wrong token; the right status is API v2 (EPIC #144).
- **The server still looks at the name `token` (D1 option A).** It could be read as "the server still parses the token". Mitigation: the code reads the presence of the name only, a unit test pins that a valid and an invalid value get the same reply (AC2), and the module documentation says why the name is still looked for.
- **A token already written in the URL of an old client is still exposed in transit and in proxy logs** until that client is changed; the server cannot prevent a client from sending it. The refusal makes the client's owner notice.
- **Conflict with other work on the middleware.** None known on 2026-12-10; re-check the open pull requests that touch `auth.rs` before T2.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: not needed. The design held. Three findings are recorded here and in the evidence file.
  An inventory by a literal string (`token=`) missed server tests that build the parameter from a
  constant. A document that says the server accepts the form reached `develop` after the
  specification, so the inventory was run again on the finished tree. Parameter names are decoded
  before they are compared, as the request log does, so an encoded spelling of `token` gets the same
  reply as the plain one.
- If needed, create `implementation-retrospective.md` from the repository template at `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, named `<agent>-<subject>-r<round>.json` and validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #2993 (EPIC), #3286 (the cryptography audit EPIC, finding 07), #2999 (SI-A, the REST client and the log masking), #3000 (SI-B, the client error text ADR), #144 (API v2, the right status codes)
- Related PRs: #3217 and #3287 (the cryptography audit EPIC #3286, finding 07)
- Related ADRs: `docs/adrs/20260822094338_adopt_secrecy_for_sensitive_values.md`, `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
- Security record: `docs/security/analysis/reports/2026-09-04_rest-api-token-timing.md` (the constant-time comparison, unchanged)
- Prometheus scrape configuration, `authorization`: <https://prometheus.io/docs/prometheus/latest/configuration/configuration/#scrape_config>
