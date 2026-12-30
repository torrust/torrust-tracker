---
schema-version: 1
doc-type: epic
status: planned
epic: null
github-issue: 144
spec-path: docs/issues/open/144-api-v2-correct-response-codes/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-30 14:39"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/drafts/144-make-rest-api-persistence-aware/ISSUE.md
    - docs/adrs/20260623200526_adopt_contract-first_architecture_for_rest_api.md
    - docs/adrs/20260901113500_define_completed_download_metric_retention_names.md
    - docs/adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md
    - docs/issues/closed/1938-rest-api-contract-first-migration/EPIC.md
    - docs/issues/closed/2130-rename-peer-updated-milliseconds-ago-to-updated-at-ms/ISSUE.md
---

<!-- skill-link: create-issue -->

# EPIC #144 - API V2: new API with the correct response codes

## Goal

Introduce a new major version of the tracker REST API under a new version prefix (its form is an
ADR decision; see [Candidate v2 behavior](#candidate-v2-behavior-from-the-issue-body)) with correct HTTP
semantics (status codes, error bodies, resource-oriented endpoints, unambiguous field meanings),
served in parallel with the current `/api/v1` API until the old one is removed in a later major
release.

## Why This Is Needed

GitHub issue #144 was opened in December 2022, before the project kept issue specifications in
the repository. This document is the in-repo specification of that EPIC, so agents and
contributors have the full context without querying GitHub. The text of the GitHub issue and its
comments is summarized here; the issue remains the place for discussion.

Problems with the current (v1) API that v1 cannot fix without breaking clients:

- Responses use almost only `200` and `500` for resource outcomes. Not-found, created and
  no-content cases are not distinguished. Authentication failures (missing token, invalid token,
  invalid token type) also return `500` with `unhandled rejection` text in v1; mapping them to
  `401` is proposed v2 work. Disabled key/whitelist capabilities already return `409` in v1
  (delivered by #2107); v2 must preserve that.
- Most errors are plain text, not structured (the `409` above has a JSON body,
  `{"status":"err","reason":...}`). The demo deployment returns `HTTP 500` with the internal text
  `Unhandled rejection: Err { reason: "unauthorized" }` for `GET /` and `GET /health_check`
  (observed 2026-04-09, see torrust/torrust-tracker-demo#13). These are unmatched paths: the REST
  API's own health check is `/api/health_check`, outside the auth layer, and answers `200`
  without a token; `/health_check` belongs to the separate health-check API. The `500` is the
  auth rejection answering a path no route matches.
- Some endpoints behave like remote commands (`GET /api/v1/whitelist/reload`) instead of
  resource operations.
- The original issue raises a privacy concern: a torrent lookup must not reveal whether a
  private tracker holds a torrent (Insecure Direct Object Reference). This is not a confirmed
  current vulnerability: v1 protects API routes with the auth middleware, so a missing or
  invalid token is rejected before any handler runs. v2 must preserve that non-disclosure and
  keep it when the status codes change (for example `404` for an absent torrent, for any caller
  that is not authorized to know).
- Some fields are ambiguous or deprecated but cannot be removed in v1 (see
  [v1 deprecations carried to v2](#v1-deprecations-carried-to-v2)).

## Constraints

- **v1 stays additive-only.** The contract governance rules of the closed
  [EPIC #1938](../../closed/1938-rest-api-contract-first-migration/EPIC.md#contract-evolution-governance)
  still apply: no field removal or rename in v1; everything breaking goes to v2. One exception was
  decided on 2026-12-10: [issue #3388](https://github.com/torrust/torrust-tracker/issues/3388)
  removes the `token` query parameter from v1 authentication before 4.0.0, because a secret must not
  travel in a URL. The refusal uses the status and body shape that v1 gives every authentication
  failure. A duplicated `token` parameter, which answered `400`, now follows the same rule as one.
- **Architecture.** v2 is built on the contract-first layering of the
  [contract-first ADR](../../../adrs/20260623200526_adopt_contract-first_architecture_for_rest_api.md):
  `rest-api-protocol` → `rest-api-application` → `rest-api-runtime-adapter` →
  `axum-rest-api-server`, plus `rest-api-client`. v2 is a new versioned module next to `v1`, not
  an in-place change of v1.
- **Timing.** No _implementation_ starts before tracker **4.0.0** is released. Until then the
  allowed work is specification-only pull requests (this spec, sub-issue specs, ADR drafts),
  answering questions from other sessions about v2 intent, and collecting inputs (see
  [EPIC state](#epic-state-implementation-on-hold-input-collection-open)).
- **No v2 contract decision is binding until it is recorded** in a sub-issue spec or an ADR
  merged to `develop`. Items marked _candidate_ below come from the original issue text and need
  a decision before implementation.

## EPIC state: implementation on hold, input collection open

The maintainer postponed the **implementation** of this EPIC until after tracker 4.0.0 is
released. The EPIC stays **active as a collection point**: errors, frictions, design ideas and
wrong or inconsistent API behavior found by any contributor or agent session while working on v1
are recorded here, so the v2 design starts with all of them in one place.

Rules for reporting an input:

- A **critical** problem (a security issue, data loss, a crash, a bug that hurts users) is not
  parked here: it is fixed in v1 immediately, in its own issue. Only the part that cannot be
  fixed without breaking v1 (a status code, a body shape, a field) is recorded here as a v2
  input.
- Report it to the EPIC coordinator session, which adds it to this spec in a small spec-only PR,
  or comment on #144. Give the v1 behavior, why it is wrong, the proposed v2 behavior, and the
  issue or PR it came from.
- An input is a _candidate_ until an ADR or sub-issue spec records the decision (see
  [Constraints](#constraints)). Collecting an input does not change v1.
- Each input names the sub-issue that will absorb it (see
  [Inputs reported by other work](#inputs-reported-by-other-work)).

## Scope

### In Scope

- A new version prefix for v2 (form decided by the ADR), served in parallel with v1.
- Correct HTTP status codes and a structured error body for all v2 endpoints.
- Resource-oriented replacements for the command-style v1 endpoints.
- Explicit completed-download metric semantics (session versus persisted versus unavailable).
- Removal of the v1 fields and metrics that were deprecated for v2.
- A typed v2 representation for I2P peers, defined by an ADR before implementation.
- Updates to `rest-api-protocol`, `rest-api-application`, `rest-api-runtime-adapter`,
  `axum-rest-api-server`, `rest-api-client`, contract tests, user documentation and a migration
  guide.

### Out of Scope

- Removing v1 (a later major release decides that).
- Changing the HTTP or UDP tracker protocols.
- Changing tracker configuration behavior or the persistence schema.
- Extracting REST API packages to standalone repositories (per EPIC #1669 policy).
- Long-term ideas listed in the issue (JSON-LD schema, API version in a header instead of a URL
  prefix, a `POST /api/commands` endpoint). They may be reconsidered by a v2 ADR but are not
  committed scope.

## Inputs Collected From the GitHub Issue and the Repository

### Candidate v2 behavior (from the issue body)

All of these are _candidates_ until a sub-issue or ADR records the decision.

| Area                       | Candidate change                                                                                                                                                                                     |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Prefix and URLs            | Use a new version prefix and keep the same URLs where possible. The issue text said `/v2/api/stats`, but every version is now composed under `/api/<version>` (so `/api/v2/stats`); the ADR decides. |
| Errors                     | One error type and body for all rejections; `401` when a token is present but not valid, instead of `token not valid` text.                                                                          |
| `GET` torrent by info-hash | `404` when the torrent does not exist, with a valid or an invalid token, so a private tracker does not leak what it holds.                                                                           |
| `DELETE` whitelist entry   | `204 No Content` on delete; `404 Not Found` when the torrent is absent or the token is invalid.                                                                                                      |
| `POST` whitelist entry     | `201 Created` with a `Location` header; requires a new `GET` whitelist entry endpoint (or `PUT` as an idempotent add).                                                                               |
| `POST` auth key            | `201 Created`.                                                                                                                                                                                       |
| `DELETE` auth key          | `204 No Content`.                                                                                                                                                                                    |
| Reload whitelist / keys    | Use `POST`, `PUT` or `PATCH` (not `GET`); later possibly `POST /reload-whitelist` or a commands resource.                                                                                            |
| Root / discovery           | Fix the `500` that unmatched paths (such as `/` and `/health_check`) get from the auth rejection; consider an index listing all APIs (the rqbit `GET /` pattern).                                    |
| Documentation              | Consider generating OpenAPI documents (utoipa was suggested for Axum).                                                                                                                               |

Disabled capabilities already return `409` in v1 (delivered by #2107). v2 must keep that
distinction: a disabled feature is not an authorization failure and not an accidental `404`.

### v1 deprecations carried to v2

These items are deprecated in v1 and are removed (not merely renamed) in v2:

- Stats `completed` (deprecated in v1, with replacement fields): replaced by explicit
  session/persisted/unavailable semantics. The torrent resources document `completed` as a plain
  counter with no v1 deprecation and no replacement field, so a migration guide must present its
  v2 removal as a v2 change, not as a v1 deprecation (see [ADR: completed-download metric retention names](../../../adrs/20260901113500_define_completed_download_metric_retention_names.md)
  and the draft sub-issue below). v2 also drops the legacy
  `tracker_core_persistent_torrents_downloads_total` compatibility path.
- Peer `updated` and `updated_milliseconds_ago`: v2 uses only `updated_at_ms`
  (see [#2130](../../closed/2130-rename-peer-updated-milliseconds-ago-to-updated-at-ms/ISSUE.md)).

### Cross-cutting inputs from other work

- **Stats and metrics shape (#1228).** The flat `Stats` response may be regrouped (for example
  torrent, HTTP tracker and UDP tracker sections) and metric names aligned with Prometheus naming
  recommendations. The
  [stats/metrics ADR](../../../adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md)
  states `/stats` and `/metrics` both remain supported and that `/stats` changes only additively
  in v1; any regrouping is therefore a v2 decision.
- **I2P peers (#2491).** The I2P design review requires I2P peers to be returned in separate,
  explicitly typed collections, without overloading `peer_addr` with a Destination. The final
  versioned JSON contract needs an ADR under this EPIC before the I2P implementation exposes
  anything over REST.

### Inputs reported by other work

R1 to R5 were reported on 2026-11-26 by the session working on #3000 (SI-B of EPIC #2993, "client
error text policy", PR #3063). Its ADR changes only the **text** of v1 errors; v1 statuses and body
shapes stay as they are (a v1 status change is breaking, so this EPIC owns it). R6 comes from the
review of the #3364 specification (PR #3368). All items are _candidates_ until recorded in an ADR
or sub-issue spec.

| #   | v1 behavior today                                                                                                                                            | Proposed v2 behavior                                                                                                                                       | Absorbed by sub-issue                 |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| R1  | `POST /api/v1/keys` with a key the tracker already holds answers `500` (`Unhandled rejection: Err { reason: "failed to add key: ..." }`). It is a client mistake. | `409 Conflict`. The ADR in PR #3063 (rule 10) records it as a known v1 limitation and names `409` for v2.                                                   | 2 (error model), 5 (auth keys)        |
| R2  | A missing, wrong or malformed admin token answers `500` `Unhandled rejection ...`.                                                                           | A `401`, `403` or `404` with the structured error body (the invalid-token response is an open ADR decision, `401` or `404`; a missing token or an insufficient role may be `401` or `403`).             | 2, 3                                  |
| R3  | A malformed key or info-hash answers `400` with the tracker's own text (`Invalid URL: invalid infohash param: ...`, `Invalid auth key id param: ...`). A malformed JSON body gets the axum extractor's text with mixed `400`, `422` and `415` statuses.                                           | One structured error body and the three classes of the #3063 ADR: bad request (`400`, `409` or another `4xx`), refused (`401`, `403`, `404`, `409`), internal failure (`5xx`). | 2, 3                                  |
| R4  | An internal failure (for example a database failure) answers `500` with `Unhandled rejection: Err { reason: "..." }`, which carries the underlying reason. The request id is only the `x-request-id` response header, never in the body. A fixed text with the request id is the planned v1 text policy of #3000 (code follows the ADR in PR #3063).                                     | The v2 error body carries the request id as a structured field, so the v1 text and the v2 body tell the client the same thing.                             | 2, 3                                  |
| R5  | [#3055](https://github.com/torrust/torrust-tracker/issues/3055): a key whose expiry (now plus the duration) is above `i64::MAX` seconds but still fits the clock returns `500`. An expiry that overflows the clock already answers `400`. Same class as R1: a client mistake answered as `500`. | A `4xx` bad-request error (a duration error), never `5xx`.                                                                                                 | 2, 5                                  |
| R6 | `DELETE /api/v1/key/{key}` for a key in neither memory nor the database answers `500` (a failed removal). v1 keeps it: the change is breaking. Once #3364 is fixed, a removal that removed the key but did not report success also leads to it when repeated. | `404`, the preferred answer: it reveals nothing while every API token has full admin permissions; review it if the endpoint becomes public or tokens get different permissions. The other option to compare is `200` for any delete that finds no row (idempotent delete). | 2, 5 |

The general rule these items share: **a client mistake is never a `5xx`, and an internal failure
never leaks detail to the client**. The v2 error ADR (sub-issue 2) must state it, and the
acceptance criteria below check it. Sources: for R1 to R5, the SI-B note for this EPIC and the
[client error text ADR](../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md);
for R6, question Q4 of the #3364 specification (PR #3368, maintainer decision of 2026-12-28).

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

The EPIC currently has **no created GitHub sub-issues** (the sub-issues API of #144 is empty at
the time of writing). The list below is the proposed breakdown; order and content need the
maintainer's approval before issues are created.

| Order | Issue                                                   | Local Spec                                                        | Status | Notes                                                                                                                                                                                                                                                                      |
| ----- | ------------------------------------------------------- | ----------------------------------------------------------------- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1     | #[To be assigned] - Make the REST API persistence-aware | `docs/issues/drafts/144-make-rest-api-persistence-aware/ISSUE.md` | TODO   | Draft only, no GitHub issue yet. Defines completed-metric provenance DTOs.                                                                                                                                                                                                 |
| 2     | #[To be assigned] - ADR: v2 contract and error model    | not drafted                                                       | TODO   | Candidate: prefix form, error body, status-code policy (including the invalid-token response: `401` or `404`, which interacts with the auth middleware that rejects before any handler runs), versioning, deprecation/migration policy, I2P collections, stats regrouping. Must also decide inputs R1-R6: the three error classes, client mistakes never `5xx`, `409` for a duplicate key, request id in the error body, the answer for deleting an absent key. |
| 3     | #[To be assigned] - v2 skeleton and error handling      | not drafted                                                       | TODO   | Depends on 2. Candidate: `/v2` module in all five packages, shared error type with the request id field (R3, R4), the token-failure status the ADR chooses among `401`, `403` and `404` (R2), fix the `500` on unmatched paths (fallback).                                                                                                                                                |
| 4     | #[To be assigned] - v2 health_check, stats, torrent     | not drafted                                                       | TODO   | Depends on 1 and 3.                                                                                                                                                                                                                                                        |
| 5     | #[To be assigned] - v2 whitelist and auth keys          | not drafted                                                       | TODO   | Depends on 3. Covers `201`, `204`, `404`, `Location` and the reload endpoints, `409` for a duplicate key (R1), a `4xx` for an out-of-range key duration (R5) and the answer for deleting a key that does not exist (R6).                                                                                                                                                                                             |
| 6     | #[To be assigned] - v2 client and migration guide       | not drafted                                                       | TODO   | Depends on 4 and 5.                                                                                                                                                                                                                                                        |
| 7     | #[To be assigned] - v2 I2P peer representation          | not drafted                                                       | TODO   | Depends on the #2491 I2P work and ADR (2).                                                                                                                                                                                                                                 |

## Delivery Strategy

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an
   issue-local retrospective for reusable lessons, material design changes, or
   meaningful deviations from the plan; otherwise record why one was unnecessary
   in the issue progress log.

### Manual verification policy

The v2 contracts are still candidates, so this EPIC does not fix concrete commands or expected
results. Instead, every child spec must define, before implementation starts, concrete manual
scenarios with steps, expected results, and a status/evidence field per scenario. Commands,
output and relevant logs are retained in the child's issue-local `manual-verification-evidence.md`.
Across the EPIC, the scenarios must cover at least:

| Scenario area                    | Expected result to define in the child spec                                            | Status | Evidence |
| -------------------------------- | -------------------------------------------------------------------------------------- | ------ | -------- |
| v1 and v2 coexistence            | Both prefixes are served by one process; v1 responses are byte-compatible with before. | TODO   | -        |
| Unauthorized torrent lookups     | Missing/invalid token: same non-disclosing response for an existing and an absent one. | TODO   | -        |
| Authorized absent torrent lookup | `404` with the structured error body.                                                  | TODO   | -        |
| Disabled key/whitelist ops       | Return the agreed code (`409` in v1), not `404` or an authorization failure.           | TODO   | -        |
| Client mistakes versus failures  | Duplicate key, bad token, malformed input, out-of-range duration: `4xx`, never `5xx`.  | TODO   | -        |
| Internal failure body            | `5xx` body has the request id field and no internal detail (database or driver text).  | TODO   | -        |
| Persistence-free reads           | Stats and torrent reads stay supported and return `200` (as in v1), not `409`.         | TODO   | -        |
| Completed-metric availability    | Session, persisted and unavailable values are distinguishable, no numeric sentinel.    | TODO   | -        |

### Phase 0 - Specification (allowed now)

- Outcome: this EPIC spec merged; draft sub-issue specs and the v2 contract ADR drafted and
  reviewed; GitHub sub-issues created only after the maintainer approves the breakdown.
- Exit criteria: ADR merged; every sub-issue in the table has a reviewed local spec.

### Phase 1 - Foundations (after 4.0.0)

- Outcome: v2 module skeleton and common error handling, served in parallel with v1.
- Exit criteria: v2 routes mounted, structured errors in place, v1 behavior unchanged.

### Phase 2 - Endpoints

- Outcome: all v1 contexts re-exposed under v2 with the agreed codes and semantics.
- Exit criteria: contract tests for every v2 endpoint; client updated.

### Phase 3 - Migration and release

- Outcome: migration guide, deprecation notices in v1, release notes.
- Exit criteria: a release containing both v1 and v2; v1 removal scheduled by a separate decision.

### Parallelism and model/effort

How many sub-issue sessions may run at once, and the model and effort for each, are not decided
yet. Sub-issue 2 is an ADR; sub-issues 1 and 3 touch the same packages, so they run one at a time. Ask the maintainer before
starting parallel sessions. Do not start any implementation session before 4.0.0 is released.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic issue exists on GitHub (#144, opened 2022-12)
- [ ] Epic spec reviewed and approved by user/maintainer
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-06 12:00 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Created the in-repo EPIC
  spec from the GitHub issue, its comments and existing repository specs/ADRs. Development
  deferred until after tracker 4.0.0 (maintainer decision). Proposed sub-issue breakdown is
  unapproved.
- 2026-11-06 16:43 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Addressed Copilot's first
  round (PR #2753, commit 809ea6243): v1 auth/conflict facts, manual verification policy.
- 2026-11-06 18:07 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Addressed Copilot's
  second round (commit cd1633382): v1 token failures return `500`; persistence-free reads `200`.
- 2026-11-09 10:48 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Addressed da2ce7's review
  F1-F11 (prefix form left to the ADR, torrent `completed` not deprecated, unmatched-path `500`,
  current whitelist reload path, ADR decision list, acceptance criteria table).
- 2026-11-26 16:20 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Recorded the EPIC state
  (implementation on hold until 4.0.0, input collection open, maintainer decision) and the five
  inputs R1-R5 reported by the #3000 session (PR #3063); added AC14 and two verification rows.
- 2026-11-26 17:03 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Addressed the review of PR #3075:
  CodeRabbit (the invalid-token candidates now keep `404`, commit `docs(issues): [#144] address
  CodeRabbit: align invalid-token status candidates`) and da2ce7 (R3, R4 and R5 now state today's
  v1 behavior as the code shows it).
- 2026-11-26 17:23 UTC - EPIC coordinator session (Claude Sonnet 5.5) - Addressed da2ce7's third round on PR
  #3075: R5 now bounds the `500` by the expiry and the clock overflow of the expiry (the check is
  `now_add` of the duration).
- 2026-12-29 13:30 UTC - EPIC coordinator session (Claude Sonnet 5.6) - Recorded input R6 (deleting
  a key that does not exist), from question Q4 of the #3364 specification (PR #3368).

## Acceptance Criteria

- [ ] AC1: All required subissues are created and linked.
- [ ] AC2: Implementation order is explicit and justified.
- [ ] AC3: Dependencies and blockers are documented and current.
- [ ] AC4: Epic status reflects actual state of linked subissues.
- [ ] AC5: v1 and v2 are served in parallel and v1 wire format is unchanged.
- [ ] AC6: Every v2 endpoint uses the agreed status codes and the structured error body.
- [ ] AC7: Deprecated v1 fields and metrics are absent from v2.
- [ ] AC8: A migration guide for v1 clients exists.
- [ ] AC9: Every completed subissue includes automated verification evidence.
- [ ] AC10: Every completed subissue includes manual verification evidence.
- [ ] AC11: Every completed subissue includes post-implementation acceptance criteria review.
- [ ] AC12: Every completed subissue includes an implementation completion review.
- [ ] AC13: Documentation and governance updates are included when required.
- [ ] AC14: In v2 a client mistake (duplicate key, bad token, malformed input, out-of-range
      duration) never answers `5xx`, and every `5xx` body carries the request id and no internal
      detail.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | -        |
| AC2   | TODO                   | -        |
| AC3   | TODO                   | -        |
| AC4   | TODO                   | -        |
| AC5   | TODO                   | -        |
| AC6   | TODO                   | -        |
| AC7   | TODO                   | -        |
| AC8   | TODO                   | -        |
| AC9   | TODO                   | -        |
| AC10  | TODO                   | -        |
| AC11  | TODO                   | -        |
| AC12  | TODO                   | -        |
| AC13  | TODO                   | -        |
| AC14  | TODO                   | -        |

## Risks and Trade-offs

- **Long-lived EPIC.** The issue is nearly four years old and the repository changed a lot
  (contract-first packages, persistence-optional runtime). Mitigation: this spec records the
  current inputs; re-validate every candidate before creating its sub-issue.
- **Maintaining two APIs.** v1 and v2 in parallel double the surface. Mitigation: share the
  application and runtime-adapter layers; only protocol DTOs and transport differ.
- **Scope creep.** The issue lists many ideas (OpenAPI, JSON-LD, commands endpoint). Mitigation:
  only the in-scope list above is committed; anything else needs an ADR.
- **Security change in behavior.** Returning `404` for unauthorized lookups changes what clients
  can diagnose. Mitigation: document it in the migration guide.

## References

- Related issues: #144 (this EPIC), #141, #143, #999, #1228, #1938, #1978, #2107, #2122, #2130,
  #2491, #2993, #3000, #3055, #3364
- Related PRs: #3063 (client error text policy ADR; source of inputs R1-R5), #3368 (#3364 specification; source of input R6)
- Related ADRs:
  - `docs/adrs/20260623200526_adopt_contract-first_architecture_for_rest_api.md`
  - `docs/adrs/20260825193119_make_persistence_an_optional_application_composition_capability.md`
  - `docs/adrs/20260901113500_define_completed_download_metric_retention_names.md`
  - `docs/adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md`
- Demo security review: torrust/torrust-tracker-demo#13
