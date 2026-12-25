---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 1347
spec-path: docs/issues/open/1347-overhaul-packages-testing/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-25 21:07"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/issues/open/1347-overhaul-packages-testing/subissue-spec-guidelines.md
    - docs/testing/README.md
    - docs/testing/refactoring-patterns/README.md
    - docs/skills/semantic-skill-link-convention.md
---

<!-- skill-link: create-issue -->

# EPIC #1347 - Overhaul: Packages Testing

## Goal

Improve maintainable automated test coverage across the current Torrust Tracker workspace packages,
prioritizing critical behavior and increasing the proportion of fast package-local unit coverage so
published crates are robust and reliable for consumers.

## Why This Is Needed

The repository was reorganized through package refactoring and extraction work. Its end-to-end suite provides valuable broad coverage, but packages also need focused unit tests that exercise their responsibilities in isolation. Test work should reveal design and refactoring opportunities while preserving readable tests that serve as behavioral contracts. The resulting package-local safety nets support contributors who make focused changes to independently publishable packages.

## Scope

### In Scope

- Establish and record separate aggregate and unit-only coverage baselines for each package addressed
  by a subissue, then aim to increase both through critical behavior tests, prioritizing unit-only
  improvement. Record an issue-local, human-readable coverage-evidence document with the command,
  measurement scope, per-file results, and prioritized uncovered areas. Aggregate/global coverage
  includes all selected test binaries and shows broad progress; it must not be used to infer that a
  source seam has sufficient unit coverage. When aggregate coverage includes multiple test binaries,
  measure and record unit-only and integration-only contributions separately.
- Add maintainable, fast, responsibility-oriented unit tests close to the code they protect, using Arrange, Act, Assert (AAA) structure where appropriate.
- Add integration tests, runnable examples, or end-to-end tests only when a unit test cannot protect
  the behavior at an appropriate boundary or the higher-level test gives a clearer, more maintainable
  behavioral contract. Existing or newly added higher-level coverage never justifies declining a
  feasible focused unit test for a package-owned responsibility.
- When a package behavior is impractical to cover with a unit test, select the narrowest stable test boundary that can cover it: package-local integration or end-to-end tests first, then root `tests/` integration tests or `packages/e2e-tools/` only when the behavior is necessarily composed at that level. Record the chosen boundary and its rationale in the subissue evidence.
- For every package subissue, assess the applicability and current evidence for unit tests,
  package-local integration tests, runnable examples, package/root/end-to-end tests, mutation
  testing, property-based testing, fuzzing, and any other package-relevant test technique. Record
  why each level is selected, deferred, or not applicable; do not require every technique merely
  because it exists.
- Use mutation testing as a bounded analysis aid when practical: examine behavior-relevant surviving
  mutants for missing assertions, but do not require a mutation score or add it to CI without a
  separate maintainer-approved decision.
- Use `tracker-core` as a reference for effective package-level test coverage.
- Create and track additional package-testing subissues when a maintainer or contributor identifies a need.
- Set qualitative, risk-based coverage objectives per subissue and document the rationale and exceptions; do not require a numeric percentage target.
- Review every test-producing increment before beginning the next one, then stop for maintainer review after the final test-producing increment and before final verification, committing, or opening a pull request.

### Out of Scope

- A uniform coverage-percentage threshold for every package.
- Replacing the existing end-to-end test suite.
- Unrelated production refactoring not justified by improving testability.
- Treating coverage percentage as proof of correct behavior.

## Subissue Specification Guidelines

New subissue specifications must follow the
[subissue specification guidelines](subissue-spec-guidelines.md), distilled from the completed
subissues #2136, #2140, and #2149. They record the validated practices to keep, the required
corrections (toolchain-pinned validation, complete module inventory, lightweight decision
records, module-level approval gates, defined verification terms, guidance-change separation,
reconciliation, handoff notes, and rebase-stable citations), and a spec-drafting checklist.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| Order | Issue                                             | Local Spec                                                                        | Status | Notes                                                                                                                |
| ----- | ------------------------------------------------- | --------------------------------------------------------------------------------- | ------ | -------------------------------------------------------------------------------------------------------------------- |
| 1     | #1348 - Add tests to the udp-core package         | `docs/issues/closed/1348-1347-add-tests-udp-core/ISSUE.md`                        | DONE   | Every package source file processed through a reviewed per-file plan; unit-only lines 72.49% → 98.04% (includes #2458, #2505, #2517, and #2521); bounded mutation sample and manual verification recorded; merged through PR #2538. |
| 2     | #1349 - Add tests to the http-core package        | `docs/issues/closed/1349-1347-add-tests-http-core/ISSUE.md`                       | DONE   | S0 (spec), S1 (inventory, merged through #2558), S2 (the announce service and its error mapping, merged through #2575) and S3 (the scrape service, merged through #2586) and S4 (events and container composition, merged through #2593) and S5 (statistics, merged through #2608) are done; S6 (crate root and wiring, then the final verification, mutation run and manual verification) is done and merged through #2616. Unit-only lines went from 88.88% to 99.28%. Implementation is delivered in several pull-request slices. |
| 3     | #2136 - Add tests to the axum-http-server package | `docs/issues/closed/2136-1347-add-tests-axum-http-server/ISSUE.md`                | DONE   | Added fast package-local response, request-ID, and lifecycle tests; verification and final review evidence recorded. |
| 4     | #2140 - Review axum-http-server integration tests | `docs/issues/closed/2140-1347-review-axum-http-server-integration-tests/ISSUE.md` | DONE   | Inventory, coverage/domain analysis, and test-design review completed.                                               |
| 5     | #2149 - Add focused UDP server package tests      | `docs/issues/closed/2149-1347-add-focused-udp-server-package-tests/ISSUE.md`        | DONE   | Focused transport, dispatch, socket, event/error, and overload tests added through reviewed per-file plans; separate coverage scopes, bounded mutation sample, and manual verification recorded; merged via PR #2174. |
| 6     | #2222 - Prevent per-package coverage regressions  | `docs/issues/closed/2222-1347-package-coverage-regression-ci/ISSUE.md`            | DONE   | Merged through PR #2293 as a report-only CI coverage comparison; #2301 will review rollout evidence after this EPIC completes. |
| 7     | #2283 - Increase UDP server package coverage      | `docs/issues/closed/2283-1347-increase-udp-server-package-coverage/ISSUE.md`      | DONE   | Every package source file processed through a reviewed per-file plan; unit-only lines 96.18% → 98.18%; bounded mutation sample and manual verification recorded; merged via PR #2381. |
| 8     | #2301 - Review package coverage rollout           | `docs/issues/open/2301-1347-review-package-coverage-rollout/ISSUE.md`             | TODO   | After the EPIC completes, review real rollout evidence before retaining, revising, or proposing a required coverage check. |
| 9     | #2361 - Keep the report-only package coverage summary from failing on a discovery failure | `docs/issues/closed/2361-1347-package-coverage-summary-discovery-failure/ISSUE.md` | DONE | Merged through PR #3156: the summary check now fails with a message naming the empty discovery output instead of a JSON parse error (maintainer chose Fail clearly). Bug follow-up of #2347 (`review-finding:pr-2293-f1`). |
| 10    | #2637 - Add tests to the axum-rest-api-server package | `docs/issues/closed/2637-1347-add-tests-axum-rest-api-server/ISSUE.md` | DONE | S0 (spec and T1 baseline) merged through #2638; S1 (authentication and shared responses) merged through #2667; S2 (routes) merged through #2687; S3 (auth-key and whitelist contexts) merged through #2702; S4 (torrent and stats contexts) merged through #2718; S5 (server lifecycle) merged through #2744; S6 (crate root, wiring and final tasks) merged through #2772; the issue is closed. Replaces the former draft that was misfiled under #1349. |
| 11    | #2824 - Add tests to the primitives package | `docs/issues/closed/2824-1347-add-tests-primitives/ISSUE.md` | DONE | S0 (the spec, #2828), S1 (the `PeerRole` JSON casing fix, #2834), S2 (the `peer.rs` tests, #2841), S3 (the configuration defaults and bounded values, #2852) and S4 (`swarm_metadata.rs`, the no-change files, the mutation run, the manual checks, #2864) are merged; the issue is closed. Unit-only lines 60.56% → 94.07%. Findings F1 (fixed through #2811), F2 (fixed in S1), F3 (#2804), F4 (#2823), F6 (#2838, #2850) and F5 (#2876, spec through #2878, implemented through #2888) are fixed or closed. |
| 12    | #2838 - UDP tracker accepts announces with a negative left, uploaded or downloaded | `docs/issues/closed/2838-1347-udp-reject-negative-announce-bytes/ISSUE.md` | DONE | Bug found by the #2824 primitives tests work. Fixed by the standalone issue #2850 (`docs/issues/closed/2850-non-negative-number-of-bytes/ISSUE.md`): its implementation PR #2872 merged on 2026-11-16 and closed this issue. The patch of PR #2839 was not merged; its tests were taken over by PR #2872. |
| 13    | #2876 - Move `peer::Id::new` to a realistic test helper and decide whether `peer::fixture` goes behind a `testing` feature | `docs/issues/closed/2876-1347-peer-id-test-helper/ISSUE.md` | DONE | Finding F5 of #2824. Spec through #2878, implementation through #2888: `Id::new` removed, `qbittorrent_peer_id` helper, `peer::fixture` behind the new `testing` feature of `primitives`, test-support ADR amended. Breaking for the published `primitives` 3.0.0; adds to the 4.0.0 it owes (#2583). |
| 14    | #2902 - Add tests to the tracker-core package | `docs/issues/closed/2902-1347-add-tests-tracker-core/ISSUE.md` | DONE | Lowest unit-only lines of the packages in the EPIC coverage table: 79.32% (MySQL/PostgreSQL drivers 0-4%, SQLite failure branches, `statistics/` reached only by the integration binary). Slices S0-S5 merged; S5 (#3098) closed the issue on 2026-12-01. Final unit-only lines 88.87% (aggregate 88.87%). |
| 15    | #3192 - Add tests to the http-protocol package | `docs/issues/open/3192-1347-add-tests-http-protocol/ISSUE.md` | IN PROGRESS | S0 (the spec and the T1 baseline) merged through #3161 and S1 (announce parsing) through #3300; S2 to S5 follow, one PR each. Unit-only lines 81.40% at the start (measured 2026-12-03 at `939c3dd79`). Findings F1, F2 with F3, F4 and the duplicate parameters of F5 are handed to their own specs (#3181, #3183, #3167, #3182). |
| 16    | Additional package-testing subissues              | Create a folder-style spec when a concrete package need is identified             | TODO   | Permitted but not required upfront; retain scope in this EPIC. The packages still to assess are listed in [Remaining Package Needs](#remaining-package-needs). |

**Publishing gate (maintainer decision of 2026-11-18).** A workspace crate may be published
under #2583 (a first publish, or the next publish of an already published crate) once its own
package-testing subissues in this table are closed; EPIC #1669 no longer
waits for this EPIC to close as a whole. The per-crate gate is tracked in the "Testing (#1347)"
column of the
[#2583 Per-Crate Checklist](../2583-1669-first-publish-of-workspace-crates/ISSUE.md#per-crate-checklist),
which also lists the 13 publishable crates that have no subissue here yet and the pending
maintainer decisions about them. This EPIC still owns which subissues are created and when.

## Remaining Package Needs

Recorded 2026-12-02 from the Phase 3 coverage assessment (a read-only measurement on `torrust/develop`
of 2026-11-09 with stable Rust 1.99.1 and `cargo-llvm-cov 0.6.16`, `--all-features`, figures filtered to
`packages/<package>/src/`), minus the packages finished since (`primitives`, `tracker-core`). The
figures include in-file test modules and were not re-measured; each subissue re-measures its package
before adding tests. The risk, recommendation and order are judgment; the maintainer decides which
subissue starts next, one package at a time. A package with no row here is finished (see the tables
above) or not applicable.

| Order | Package | Unit-only lines (2026-11-09) | Risk | Recommendation | Blockers and notes |
| ----- | ------- | ---------------------------- | ---- | -------------- | ------------------ |
| 1 | `http-protocol` | 79.0% (1068 / 1352) | High: parses untrusted network input (bencode, request parsing) | Subissue #3192 (row 15) started; property tests, no fuzzing (maintainer decision of 2026-12-08) | None. Largest gaps after S2: `responses/scrape/deserialization.rs`, `responses/announce/encoding.rs`, `responses/announce/deserialization.rs` |
| 1 | `udp-protocol` | 83.1% (443 / 533) | High: parses untrusted UDP bytes | New subissue, one per protocol or combined (maintainer's choice); round-trip and malformed-packet tests | None. Largest gaps: `request.rs`, `response.rs`, `announce.rs`, `common.rs` |
| 2 | `configuration` | 91.0% (2934 / 3224) | Medium-high: parses and validates operator configuration, published | New small subissue (validation and error paths, logging, database configuration) | None |
| 3 | REST API support packages: `rest-api-application` (0%), `rest-api-runtime-adapter` (31.3%), `rest-api-protocol` (78.6%) | see the left | Medium | One grouped subissue | Their code is exercised by the `axum-rest-api-server` integration tests, which per-package coverage does not attribute |
| 4 | `axum-health-check-api-server` | 81.2% (560 / 690) | Low-medium: small API used by container health checks | New small subissue | The test-environment gating it waited on (#2757) is closed |
| 5 | `axum-server` | 65.2% (238 / 365) | Medium: TLS and the server wrapper | New small subissue | The axum-server 0.9 timeouts change it waited on (#2776) is closed; re-measure first |
| 6 | `rest-api-client` and the `tracker-client` library | 13.5% and 47.3% | Medium for consumers; real coverage comes through the `axum-rest-api-server` integration tests | Maintainer's call: mock-server tests, or defer | `tracker-client` is coupled with #2594 (extraction of the console client) |
| defer | `swarm-coordination-registry` | 97.9% | High but already well covered | Defer with this rationale; an optional tiny follow-up on `statistics/event/listener.rs` | None |
| defer | `events` | 90.2% | Medium-low: internal event bus | Defer with this rationale; the gaps are drain and receiver plumbing | None |

Not applicable: the root crate `torrust-tracker` (covered by the root integration tests and the e2e
suite), `test-helpers`, `e2e-tools`, `persistence-benchmark`, `torrent-repository-benchmarking`, and
the unpublished repository tooling owned by other EPICs.

Other open issues that touch these packages and stay outside this EPIC: #2301 (rollout review, after
this EPIC), #2361 (the summary check, row 9), #2594 and #1775 (the console client; #1775 is already done
by #2765 and needs closing by its owner).

## Package Coverage Tracking

Add a row only when work begins on a package subissue. Record its baseline before adding tests and
its latest measurement after implementation. Link each row to the subissue's issue-local
`coverage-evidence.md`, which remains the source of truth for measurement scope, per-file detail,
and prioritized gaps. Keep aggregate/global and unit-only results in separate tables: they have
different denominators and answer different questions. Neither aggregate nor integration coverage
can establish that unit-test coverage is sufficient.

### Aggregate Coverage (All Selected Test Levels)

Aggregate values show broad package progress only; they do not attribute a source seam to a test
level or determine whether unit coverage is adequate.

| Package                            | Subissue                                                            | Baseline                                          | Latest                                            | Change                                                  | Evidence                                                                                    |
| ---------------------------------- | ------------------------------------------------------------------- | ------------------------------------------------- | ------------------------------------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `torrust-tracker-axum-http-server` | [#2136](../../closed/2136-1347-add-tests-axum-http-server/ISSUE.md) | Lines: 93.82%; regions: 91.66%; functions: 89.54% | Lines: 95.07%; regions: 92.99%; functions: 90.86% | Lines: +1.25 pp; regions: +1.33 pp; functions: +1.32 pp | [Coverage evidence](../../closed/2136-1347-add-tests-axum-http-server/coverage-evidence.md) |
| `torrust-tracker-udp-server`       | [#2149](../../closed/2149-1347-add-focused-udp-server-package-tests/ISSUE.md) | Lines: 96.96%; regions: 95.79%; functions: 97.19% | Lines: 97.85%; regions: 96.64%; functions: 97.63% | Lines: +0.89 pp; regions: +0.85 pp; functions: +0.44 pp | [Coverage evidence](../../closed/2149-1347-add-focused-udp-server-package-tests/coverage-evidence.md) |
| `torrust-tracker-udp-server`       | [#2283](../../closed/2283-1347-increase-udp-server-package-coverage/ISSUE.md) | Lines: 97.86%; regions: 96.64%; functions: 97.64% | Lines: 98.58%; regions: 97.62%; functions: 98.56% | Lines: +0.72 pp; regions: +0.98 pp; functions: +0.92 pp | [Coverage evidence](../../closed/2283-1347-increase-udp-server-package-coverage/coverage-evidence.md) |
| `torrust-tracker-udp-core`         | [#1348](../../closed/1348-1347-add-tests-udp-core/ISSUE.md) | Lines: 72.49%; regions: 78.56%; functions: 71.27% | Lines: 98.04%; regions: 98.15%; functions: 97.61% | Lines: +25.55 pp; regions: +19.58 pp; functions: +26.34 pp | [Coverage evidence](../../closed/1348-1347-add-tests-udp-core/coverage-evidence.md) |
| `torrust-tracker-http-core`        | [#1349](../../closed/1349-1347-add-tests-http-core/ISSUE.md) | Lines: 88.88%; regions: 90.41%; functions: 84.29% | Lines: 99.28%; regions: 99.25%; functions: 99.74% | Lines: +10.40 pp; regions: +8.84 pp; functions: +15.45 pp | [Coverage evidence](../../closed/1349-1347-add-tests-http-core/coverage-evidence.md) |
| `torrust-tracker-axum-rest-api-server` | [#2637](../../closed/2637-1347-add-tests-axum-rest-api-server/ISSUE.md) | Lines: 87.98%; regions: 84.10%; functions: 83.42% | Lines: 97.67%; regions: 97.13%; functions: 95.48% | Lines: +9.69 pp; regions: +13.03 pp; functions: +12.06 pp | [Coverage evidence](../../closed/2637-1347-add-tests-axum-rest-api-server/coverage-evidence.md) |
| `torrust-tracker-primitives` | [#2824](../../closed/2824-1347-add-tests-primitives/ISSUE.md) | Lines: 60.56%; regions: 67.94%; functions: 57.23% | Lines: 94.07%; regions: 95.30%; functions: 94.17% | Lines: +33.51 pp; regions: +27.36 pp; functions: +36.94 pp | [Coverage evidence](../../closed/2824-1347-add-tests-primitives/coverage-evidence.md) |
| `torrust-tracker-core` | [#2902](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md) | Lines: 81.15%; regions: 79.59%; functions: 73.35% | Lines: 88.87%; regions: 88.16%; functions: 84.22% (after S5) | Lines: +7.72 pp; regions: +8.57 pp; functions: +10.87 pp | [Coverage evidence](../../closed/2902-1347-add-tests-tracker-core/coverage-evidence.md) |
| `torrust-tracker-http-protocol` | [#3192](../3192-1347-add-tests-http-protocol/ISSUE.md) | Lines: 81.40%; regions: 81.48%; functions: 78.07% | Lines: 94.07%; regions: 94.61%; functions: 93.21% (after S2) | Lines: +12.67 pp; regions: +13.12 pp; functions: +15.14 pp | [Coverage evidence](../3192-1347-add-tests-http-protocol/coverage-evidence.md) |

### Unit-Only Coverage

Unit-only values track the primary package-local testing objective. Do not replace a missing or
weak unit-only result with aggregate, integration, example, or end-to-end coverage.

| Package | Subissue | Baseline | Latest | Change | Evidence |
| --- | --- | --- | --- | --- | --- |
| `torrust-tracker-axum-http-server` | [#2136](../../closed/2136-1347-add-tests-axum-http-server/ISSUE.md) | See issue-local evidence | See issue-local evidence | See issue-local evidence | [Coverage evidence](../../closed/2136-1347-add-tests-axum-http-server/coverage-evidence.md) |
| `torrust-tracker-udp-server` | [#2149](../../closed/2149-1347-add-focused-udp-server-package-tests/ISSUE.md) | Not measured before #2149 increments | Lines: 96.18%; regions: 95.34%; functions: 94.92% | Not comparable (no unit-only baseline) | [Coverage evidence](../../closed/2149-1347-add-focused-udp-server-package-tests/coverage-evidence.md) |
| `torrust-tracker-udp-server` | [#2283](../../closed/2283-1347-increase-udp-server-package-coverage/ISSUE.md) | Lines: 96.18%; regions: 95.34%; functions: 94.93% | Lines: 98.18%; regions: 97.04%; functions: 97.70% | Lines: +2.00 pp; regions: +1.70 pp; functions: +2.77 pp | [Coverage evidence](../../closed/2283-1347-increase-udp-server-package-coverage/coverage-evidence.md) |
| `torrust-tracker-udp-core` | [#1348](../../closed/1348-1347-add-tests-udp-core/ISSUE.md) | Lines: 72.49%; regions: 78.56%; functions: 71.27% | Lines: 98.04%; regions: 98.15%; functions: 97.61% | Lines: +25.55 pp; regions: +19.58 pp; functions: +26.34 pp | [Coverage evidence](../../closed/1348-1347-add-tests-udp-core/coverage-evidence.md) |
| `torrust-tracker-http-core` | [#1349](../../closed/1349-1347-add-tests-http-core/ISSUE.md) | Lines: 88.88%; regions: 90.41%; functions: 84.29% | Lines: 99.28%; regions: 99.25%; functions: 99.74% | Lines: +10.40 pp; regions: +8.84 pp; functions: +15.45 pp | [Coverage evidence](../../closed/1349-1347-add-tests-http-core/coverage-evidence.md) |
| `torrust-tracker-axum-rest-api-server` | [#2637](../../closed/2637-1347-add-tests-axum-rest-api-server/ISSUE.md) | Lines: 63.87%; regions: 63.98%; functions: 51.34% | Lines: 96.67%; regions: 96.38%; functions: 93.97% | Lines: +32.80 pp; regions: +32.40 pp; functions: +42.63 pp | [Coverage evidence](../../closed/2637-1347-add-tests-axum-rest-api-server/coverage-evidence.md) |
| `torrust-tracker-primitives` | [#2824](../../closed/2824-1347-add-tests-primitives/ISSUE.md) | Lines: 60.56%; regions: 67.94%; functions: 57.23% | Lines: 94.07%; regions: 95.30%; functions: 94.17% | Lines: +33.51 pp; regions: +27.36 pp; functions: +36.94 pp | [Coverage evidence](../../closed/2824-1347-add-tests-primitives/coverage-evidence.md) |
| `torrust-tracker-core` | [#2902](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md) | Lines: 79.32%; regions: 78.62%; functions: 71.98% | Lines: 88.87%; regions: 88.16%; functions: 84.22% (after S5) | Lines: +9.55 pp; regions: +9.54 pp; functions: +12.24 pp | [Coverage evidence](../../closed/2902-1347-add-tests-tracker-core/coverage-evidence.md) |
| `torrust-tracker-http-protocol` | [#3192](../3192-1347-add-tests-http-protocol/ISSUE.md) | Lines: 81.40%; regions: 81.48%; functions: 78.07% | Lines: 94.07%; regions: 94.61%; functions: 93.21% (after S2) | Lines: +12.67 pp; regions: +13.12 pp; functions: +15.14 pp | [Coverage evidence](../3192-1347-add-tests-http-protocol/coverage-evidence.md) |

## Delivery Strategy

Implement independently reviewable, package-scoped subissues. When work begins on a package, add it to the Package Coverage Tracking table and record its starting coverage before adding tests. After implementation, update the row with the latest measurement and percentage-point change. Each subissue records its starting coverage, the critical responsibilities assessed, the coverage increase achieved where practical, verification evidence, and any explicitly justified exclusions. Store the coverage evidence in an issue-local human-readable document, rather than committing large raw coverage artifacts. State which source paths and code types the measurement includes, because test-inclusive totals are not production-only coverage. Use aggregate percentages only for navigation; prioritize behavior by examining per-file coverage and uncovered functions or regions.

Prioritize fast unit tests close to the code being changed. Use package integration tests only when a
unit test cannot protect the behavior at an appropriate boundary or the real package boundary
produces a clearer, more maintainable contract; retain runnable-example and end-to-end coverage
where they add distinct regression value. A passing higher-level test is not evidence that an
available unit seam needs no test. Coverage percentage informs the work but does not replace testing
critical behavior.

When an aggregate coverage command runs unit and integration binaries together, it must not be used as proof that either boundary is adequately covered. For each selected source seam, issue-local evidence must state which test level protects it and, when the aggregate report could conceal that distinction, record separate unit-only and integration-only measurements using the relevant Cargo target selection. Compare results only within the same measurement scope because test-support code may produce different denominators. Record reusable test-design refactors in the [testing refactoring-pattern catalog](../../../testing/refactoring-patterns/README.md) so later subissues can apply proven patterns without restating their rationale.

When a package behavior is covered outside its package, add a high-signal semantic link from the
subissue specification to the external test artifact using the
[Semantic Skill Link Convention](../../../skills/semantic-skill-link-convention.md). In Markdown
frontmatter, add the stable repository-relative test path under
`semantic-links.related-artifacts`; use an issue number rather than a moving issue-spec path when
the external artifact must refer back to the subissue. Do not add broad directory links or markers
for incidental mentions: the link must identify the test that provides the coverage evidence.

For every test-producing task, apply this development loop:

1. Add the smallest behavior-focused test increment.
2. Review the changed tests before beginning the next test-producing task: remove duplication, extract only justified mechanical helpers, improve naming and AAA structure, and prefer expressive assertions.
3. Run focused tests and correct failures.
4. After the final test-producing task, stop and request maintainer review before final verification, committing, or opening a pull request.
5. Address review feedback, then complete verification and acceptance review.

A helper is justified by a meaningful name for one coherent action, capability, or state and by
keeping the caller at a consistent abstraction level—not by a minimum number of callers. A
single-use helper is appropriate when it hides only incidental mechanics and leaves causal state,
the production Act, and independently specified expected results visible. Reject vague helpers,
parameter bags, and helpers that conceal behavior or mix responsibilities.

For multi-input protocol behavior, scenarios should own every related artifact that describes the example, including selector request fields, domain input, and independently specified expected output. Builders may hide irrelevant fields of an individual artifact. Do not derive expected values by calling production mapping or serialization code under test. Keep the production-boundary invocation, concrete expected representation, and final actual-versus-expected assertion visible; helpers may encapsulate only repeated mechanics such as successful-response decoding.

For each subissue implementation, the completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run and record manual verification scenarios.
3. Re-review acceptance criteria against observed behavior and update evidence.

### Phase 1

- Outcome: Existing package-testing issues have repository-local specs with clear scope, baselines, and qualitative risk-based coverage objectives.
- Exit criteria: Specs for #1348, #1349, and #2136 are approved, and their status is represented accurately in this EPIC.

### Phase 2

- Outcome: Package-scoped testing improvements are delivered incrementally through implementation PRs.
- Exit criteria: Each completed subissue has passing automated-check, manual-verification, and acceptance-review evidence.

### Phase 3

- Outcome: The EPIC’s package coverage objective is assessed and any remaining package needs are represented by tracked subissues or explicit, documented deferrals.
- Exit criteria: All required package-testing work is completed, deferred with rationale, or tracked by a successor issue.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec created in `docs/issues/open/` for existing GitHub issue #1347
- [x] Initial epic-scope, subissue-policy, and risk-based coverage-target feedback collected from user/maintainer
- [x] Epic spec reviewed and approved by user/maintainer
- [x] Existing GitHub epic issue number added to this spec
- [x] Existing subissues linked in this spec
- [x] Subissue statuses kept up to date in the `Subissues` table
- [x] For each implemented subissue: automatic checks completed and recorded
- [x] For each implemented subissue: manual verification completed and recorded
- [x] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-09-01 17:48 UTC - GitHub Copilot - Created repository-local EPIC specification from GitHub issue #1347 and recorded maintainer feedback: cover all current workspace packages, allow additional subissues as needs are identified, and use baselines with risk-based targets. - https://github.com/torrust/torrust-tracker/issues/1347
- 2026-09-01 18:00 UTC - User/maintainer - Approved the EPIC direction and clarified that each package should build a local safety net: establish and increase the coverage baseline, prioritize fast tests close to the code, and use unit, integration, or end-to-end tests whenever they provide valuable regression protection. - https://github.com/torrust/torrust-tracker/issues/1347
- 2026-09-01 - GitHub Copilot - Completed Axum HTTP server package-local response-adapter, request-ID middleware, and registration-cleanup tests. The work was initially recorded under the wrong historical #1348 identity.
- 2026-09-03 - User/maintainer - Corrected the package-to-subissue mapping after package renames: #1348 remains `udp-core`, #1349 remains `http-core`, and #2136 is the Axum HTTP server subissue. The completed Axum HTTP evidence moved to #2136. - https://github.com/torrust/torrust-tracker/issues/2136
- 2026-09-07 10:33 UTC - User/maintainer - Approved and created #2149 for focused `udp-server` package
  testing. Its spec-only PR records the 96.96% line, 95.79% region, and 97.19% function baseline,
  then requires per-file test-refactor plans and small, reviewed commit points before implementation.
  - https://github.com/torrust/torrust-tracker/issues/2149
- 2026-09-09 - User/maintainer - Clarified that package-testing subissues must assess both
  unit-test and integration-test coverage separately. Unit tests are the default priority; an
  integration test requires evidence that a unit test is unsuitable or less readable at the chosen
  package boundary. Combined coverage reports must not be treated as proof of unit coverage.
- 2026-09-28 10:00 UTC - GitHub Copilot - Maintainer approved bug subissue #2361 (order 9), a
  follow-up of #2347 for `review-finding:pr-2293-f1`; created and linked it under this EPIC.
- 2026-10-02 11:03 UTC - GitHub Copilot - Completed the 2026-09-03 package-to-subissue
  correction: the `axum-rest-api-server` spec was still filed as
  `docs/issues/open/1349-1347-add-tests-axum-rest-api-server/`, although #1349 is `http-core`.
  Moved it to `docs/issues/drafts/1347-add-tests-axum-rest-api-server/` with no GitHub issue.
  Every other #1347 spec folder matches its GitHub issue.
- 2026-10-14 15:58 UTC - GitHub Copilot - #1348 (`udp-core`) T7: recorded the final measurement in
  both coverage tables (unit-only and aggregate lines 72.49% → 98.08%; the package has no
  integration target, so the two are equal). Part of the change comes from #2458 and #2505, which
  touched `udp-core` during the work; the issue-local evidence attributes each step.
- 2026-10-14 17:00 UTC - GitHub Copilot - #1348 rebased onto #2517 and #2521, which removed
  `statistics/services.rs` and unused statistics code; final `udp-core` lines 72.49% → 98.03% in
  both tables. T8 verification is complete; the PR is next.
- 2026-10-15 07:23 UTC - GitHub Copilot - #1348's PR #2538 review fixes added a near-limit ban
  property and adjusted tests; re-measured `udp-core` lines 98.04% in both tables.
- 2026-10-15 11:56 UTC - GitHub Copilot - #1348's late prose-first AAA review renamed and
  restructured tests; re-measured `udp-core` regions 98.15% and functions 97.61% in both tables
  (lines unchanged at 98.04%).
- 2026-10-15 15:15 UTC - GitHub Copilot - #1348 merged through PR #2538 and closed; its spec is
  archived to `docs/issues/closed/` and its subissue row is `DONE`.
- 2026-10-15 16:18 UTC - GitHub Copilot - Drafted the #1349 (`http-core`) specification from the
  #1348 template and recorded its clean baseline in both coverage tables (unit-only and aggregate
  lines 89.06%; no integration target). At the maintainer's request it delivers the work in
  several pull-request slices and defines a findings procedure (draft spec plus hand-off in
  `.tmp/`, parallel or pause) for bugs found while adding tests.
- 2026-10-16 06:53 UTC - GitHub Copilot - After review of spec-only PR #2546, kept the #1349
  subissue row `TODO` until T1 starts, as #1348 did, instead of `IN_PROGRESS`.
- 2026-10-16 15:43 UTC - GitHub Copilot - #1349 (`http-core`) T1: re-measured the package at `04013e7f1`
  because #2536 (merged through #2545) changed four statistics files after the spec baseline. The
  aggregate and unit-only baseline rows now read lines 88.99%, regions 90.38%, functions 84.13%
  (32 unit tests, no integration target) and link the issue-local coverage evidence. The subissue
  row is `IN_PROGRESS`.
- 2026-10-17 08:22 UTC - GitHub Copilot - #1349 T2-T3: the shared plan guidance and the announce
  plan were approved on 2026-10-16, with the ledger order, slices S1-S6 and `rstest` as a
  dev-dependency for S2. S1 passed the independent Task Reviewer after fixes.
- 2026-10-17 08:25 UTC - GitHub Copilot - #1349: `develop` changed `statistics/metrics.rs` again
  (#2244, merged through #2552), so the S1 branch was rebased and the package re-measured at
  `a3810b813`. The baseline rows now read lines 88.94%, regions 90.40%, functions 84.21%.
- 2026-10-20 12:30 UTC - GitHub Copilot - #1349: the S1 pull request #2558 was merged. Before S2,
  `develop` had changed `packages/http-core/` again (#2454 `non_exhaustive` and #2560 exact counter
  sums), so the package was re-measured at `87690b15e`. The baseline rows now read lines 88.88%,
  regions 90.41%, functions 84.29%.
- 2026-10-20 14:56 UTC - GitHub Copilot - #1349 S2: `services/announce.rs` (843 / 851 lines, 99.06%) and
  `services/error_mapping.rs` are done. Interim unit-only package coverage is lines 91.34%, regions
  92.44% and functions 89.59% (totals include the test modules); both coverage tables carry it until
  the final measurement.
- 2026-10-20 16:05 UTC - GitHub Copilot - #1349 S2: after the independent review, two announce cases
  were added, so the interim figures read lines 91.34%, regions 92.45% and functions 89.59% (79 unit
  tests). Both coverage tables carry them.
- 2026-10-20 17:09 UTC - GitHub Copilot - #1349 S3: `services/scrape.rs` is done (19 cases, 99.19% of its
  lines). Interim unit-only package coverage is lines 92.55%, regions 93.37% and functions 93.44% (90
  unit tests; totals include the test modules). Both coverage tables carry it.
- 2026-10-20 17:48 UTC - GitHub Copilot - #1349 S3: after the independent review, three scrape cases were
  added, so the interim figures read lines 92.72%, regions 93.55% and functions 93.57% (93 unit tests).
  Both coverage tables carry them.
- 2026-10-21 07:25 UTC - GitHub Copilot - #1349 S4: `event.rs` (135 / 135 lines) and `container.rs` (from 0 to
  23 tests, all 73 production lines covered) are done, including the independent review round. The S3 merge
  brought #2414 into `statistics/event/listener.rs`, so the S4 baseline was measured again: lines 92.85%
  instead of the S3-head 92.72%. Interim unit-only package coverage is lines 97.90%, regions 98.26% and
  functions 98.14% (140 unit tests; totals include the test modules, and `container.rs` alone adds a large
  test module). Both coverage tables carry it.
- 2026-10-21 07:55 UTC - GitHub Copilot - #1349 S4: Copilot's review of the pull request found a gap in the
  event-publication tests (usage statistics were never disabled), fixed by turning four `container.rs`
  tests into tables over the usage-statistics policy. The interim figures now read lines 97.84%, regions 98.19% and functions 98.10% (144 unit tests); the
  counted totals fell by 80 test-module lines because llvm-cov does not count `rstest` plus `#[tokio::test]`
  bodies, and no production line lost coverage. Both coverage tables carry them.
- 2026-10-21 11:15 UTC - GitHub Copilot - #1349 S5: the five statistics files are done, including the independent
  review round, which found that the plans wrongly called the recorded sample time and the metric unit
  unobservable (seven mutants survived and are now killed). Interim unit-only package coverage is lines 99.27%,
  regions 99.23% and functions 99.73% (183 unit tests; totals include the test modules). The `tcp4`/`tcp6`
  counters select on the server binding's family while their comments say "peers"; the test pins the behavior and
  the question is carried to the retrospective. Both coverage tables carry the figures.
- 2026-10-21 12:25 UTC - GitHub Copilot - #1349: the S5 pull request #2608 was merged and S6 (crate root and wiring,
  then T5-T8) started. A clean re-measurement on the new branch reproduced the S5 figures, so the tables are unchanged.
  (This entry was stamped 12:25 UTC; the commit was made at 13:21 UTC.)
- 2026-10-21 15:27 UTC - GitHub Copilot - #1349 S6: all 13 files are done and the closing evidence is recorded: a
  clean final measurement (191 unit tests; lines 99.28%, regions 99.25%, functions 99.74%, the same for the aggregate
  and unit-only runs), a whole-package mutation run (96 mutants: 50 caught, 1 missed, 1 timeout, 44 unviable), the
  manual verification M1-M5, `lessons.md` and the retrospective. The independent review of S6 asked for these EPIC
  tables to carry the final figures, which both now do. The `tcp4`/`tcp6` finding is a draft hand-off that also covers
  the UDP counters recorded by #1348.
- 2026-10-24 19:59 UTC - GitHub Copilot - Created #2637 (`axum-rest-api-server`) from the outdated draft
  and linked it under this EPIC. Clean baseline at `abce11ec8`, filtered to the package source: unit-only
  lines 40.24%, regions 42.65%, functions 24.16% (6 unit tests); aggregate lines 85.31%, regions 80.99%,
  functions 79.19% (plus 58 integration tests; integration-only lines 74.39%). Delivered in slices S0-S6;
  the row stays `TODO` until the first implementation slice starts.
- 2026-10-26 17:50 UTC - GitHub Copilot - #2637 (`axum-rest-api-server`) S1: `develop` changed the package after the
  spec baseline (#2449 test-environment unit tests; #2653, merged through #2656, the unreadable `Authorization`
  header fix and its test), so it was measured again at `0b4b2d0d3`. Both baseline rows now read: aggregate lines
  87.98%, regions 84.10%, functions 83.42% (15 unit and 58 integration tests); unit-only lines 63.87%, regions
  63.98%, functions 51.34%. Most of the unit-only rise is out-of-scope test support
  (`src/testing/environment.rs`); the issue-local evidence has the per-file detail.
- 2026-10-27 07:16 UTC - GitHub Copilot - #2637 S1 (authentication and shared responses) finished: unit-only lines
  63.87% to 70.57% (46 unit tests), aggregate 87.98% to 88.97%; both tables carry the interim figures against the
  S1 baseline until the final measurement.
- 2026-10-28 16:39 UTC - GitHub Copilot - #2637 S2 (routes, the router layers and the health check) finished: unit-only lines
  70.57% to 83.87% (76 unit tests), aggregate 88.97% to 91.32%; both tables carry the interim figures against the S1
  baseline until the final measurement. Part of the rise comes from a `develop` change to `server.rs` (the configured
  drain timeout and its test), not from S2.
- 2026-11-03 17:16 UTC - GitHub Copilot - #2637 S3 (the auth-key and whitelist contexts) finished: unit-only lines
  83.87% to 90.32% (106 unit tests), aggregate 91.32% to 93.53%; both tables carry the interim figures against the S1
  baseline until the final measurement. Two files gained tests (the auth-key and whitelist handlers) and four were
  recorded as no change.
- 2026-11-03 18:08 UTC - GitHub Copilot - #2637 S3 review round of #2702: the shared response-reading test helper and typed call logs in the port fakes (Copilot's findings, fixed at the maintainer's decision) remove duplicated test code, so the S3 figures moved to unit-only lines 89.92% (from 90.32%) and aggregate 93.26% (from 93.53%); no test was added or removed (106 unit tests). Both "Latest" tables carry the new values.
- 2026-11-03 19:14 UTC - GitHub Copilot - #2637 S3 merged through #2702 (19:13 UTC). S4 (the torrent and stats contexts) started; its baseline is the S3 re-measurement.
- 2026-11-04 13:29 UTC - GitHub Copilot - #2637 S4 (the torrent and stats contexts) finished: unit-only lines 89.92% to 95.03% (156 unit tests), aggregate 93.26% to 96.14%; both tables carry the interim figures against the S1 baseline until the final measurement. The remaining uncovered unit-only lines are in `server.rs` (S5), the out-of-scope `testing/environment.rs` and three `Debug` lines of the auth-key handlers; every other source file is fully covered by unit tests.
- 2026-11-04 14:17 UTC - GitHub Copilot - #2637 S4 review round of #2718: Copilot's one finding (a test compared a `Debug` string) was fixed in the test only, so the S4 figures moved to unit-only lines 95.05% (from 95.03%) and aggregate 96.15% (from 96.14%); no test was added or removed. Both "Latest" tables carry the new values.
- 2026-11-04 16:11 UTC - GitHub Copilot - #2637 S4 merged through #2718 (16:04 UTC). S5 (the `server.rs` lifecycle) started and is waiting for the maintainer: reading `server.rs` found a production bug (the REST API health check probes `http://` when the server serves TLS); draft `docs/issues/drafts/rest-api-https-health-check/ISSUE.md`.
- 2026-11-05 21:44 UTC - Claude Code - #2637 S5 (the `server.rs` lifecycle) taken over from the Copilot agent. The health check (#2726) and stats (#2719) fixes are merged, so S5 is no longer blocked; re-measured on the rebased branch: unit-only lines 96.06% (159 unit tests), aggregate 97.13%. Both "Latest" tables carry the new values; the change is mostly the package's merged `develop` fixes and their tests, not S5 work.
- 2026-11-06 08:10 UTC - Claude Code - #2637 S5 row 18 (`server.rs`) done: unit-only lines 96.06% to 96.72% (164 unit tests), aggregate 97.13% to 97.71%. Both "Latest" tables carry the new values; S5 is not yet a pull request.
- 2026-11-06 08:13 UTC - Claude Code - #2637 S5 rebased onto `develop` at the slice close (it brought the #2733 fix and stats changes): unit-only lines 96.71% (167 unit tests), aggregate 97.71%. Both "Latest" tables carry the new values.
- 2026-11-06 08:23 UTC - Claude Code - #2637 S5 review fix: unit-only regions 96.41% (from 96.40%) after one added test assertion; lines 96.71% and aggregate 97.71% unchanged. The "Latest" unit-only table carries the new values.
- 2026-11-06 09:06 UTC - Claude Code - #2637 S5 (the `server.rs` lifecycle) pull request #2744 opened.
- 2026-11-06 10:31 UTC - Claude Code - #2637 S5 merged through #2744 (2026-11-06 10:26 UTC). S6 (rows 19-31, then the final tasks) started; its baseline is the S5 re-measurement (unit-only lines 96.71%, aggregate 97.71%).
- 2026-11-06 16:37 UTC - Claude Code - #2637 S6 (crate root, wiring and final tasks) finished: ledger rows 19-31 done, one test added (`authenticate` with a duplicated token value, found by the mutation run), manual scenarios M1-M5 passed. Final figures: unit-only lines 96.67% (170 unit tests), aggregate 97.67%; both "Latest" tables carry them.
- 2026-11-09 12:10 UTC - Claude Code - #2637 S6 merged through #2772 (2026-11-09 12:08 UTC) and issue #2637 closed: the `axum-rest-api-server` package is DONE. Final figures (unchanged): unit-only lines 96.67%, aggregate 97.67%. The spec was archived to `docs/issues/closed/` and the subissue row is `DONE`.
- 2026-11-11 11:22 UTC - Claude Code - Created #2824 (`primitives`) as a subissue of this EPIC (the link under #1347 is set by the maintainer). Clean baseline at `eaae0e487`, filtered to the package source: unit-only = aggregate lines 60.56% (453/748), regions 67.94% (712/1,048), functions 57.23% (91/159), 47 unit tests, no integration tests. Delivered in slices S0-S4; the row stays `TODO` until the first implementation slice starts.
- 2026-11-11 14:32 UTC - Claude Code - #2824 S1 (PR #2834) re-measured `primitives` unit-only (= aggregate) at lines 62.73% (468 / 746), regions 70.29%, functions 59.49%, 49 unit tests. The figures include the changes merged to `develop` since the baseline (`Peer` lost `Ord`, the unused `AddAssign` was deleted), not only the slice. Both "Latest" tables carry them; the row is `IN_PROGRESS`.
- 2026-11-12 13:40 UTC - Claude Code - #2824 S2 (`peer.rs` tests, 31 added) re-measured `primitives` unit-only (= aggregate) at lines 84.86% (824 / 971), regions 88.93%, functions 82.90%, 80 unit tests; the figures include the added in-file test code. Both "Latest" tables carry them; the row stays `IN_PROGRESS`.
- 2026-11-12 14:10 UTC - Claude Code - #2824 S2 review round 1 of #2841: Copilot asked for trait-qualified `ReadInfo` role cases (positive, zero, negative `left`, and the stopped event, on `Peer` and `Arc<Peer>`); one test was added, so `primitives` unit-only (= aggregate) is lines 85.20% (846 / 993), regions 89.28%, functions 82.99%, 81 unit tests. Both "Latest" tables carry the new values.
- 2026-11-12 18:24 UTC - Claude Code - #2824 S2 review round 3 of #2841: two assertions were added to the `is_completed` test, so `primitives` unit-only (= aggregate) is lines 85.23% (848 / 995), regions 89.31%, functions 82.99%, 81 unit tests. Both "Latest" tables carry the new values.
- 2026-11-13 08:58 UTC - Claude Code - #2824 S3 (configuration defaults and bounded values, 24 tests added) re-measured `primitives` unit-only (= aggregate) at lines 93.13% (1,044 / 1,121), regions 94.66%, functions 92.69%, 105 unit tests. Both "Latest" tables carry the new values.
- 2026-11-15 08:37 UTC - Claude Code - #2824 S4 (`swarm_metadata.rs` tests, the no-change rows, T4-T6) re-measured `primitives` unit-only (= aggregate) at lines 94.07% (1,078 / 1,146), regions 95.30%, functions 94.17%, 109 unit tests. The package mutation run (147 mutants) left no non-equivalent survivor after one test fix. Both "Latest" tables carry the final values; the row stays `IN_PROGRESS` until the S4 PR merges and the issue closes.
- 2026-11-15 21:07 UTC - Claude Code - #2824 closed by #2864 (merged 2026-11-15 21:05 UTC); row 11 set to `DONE` and the spec archived to `docs/issues/closed/2824-1347-add-tests-primitives/`.
- 2026-11-15 21:22 UTC - Claude Code (Opus 5.5) - Row 12 (#2838): the fix is the implementation of the standalone issue #2850, PR #2872 (open), which closes #2838 on merge. It removes the `primitives` test that pinned a negative `left` as a seeder (finding F6 of #2824) and the `-1` rows of the role table.
- 2026-11-16 14:07 UTC - Claude Code (Opus 5.5) - #2838 closed by PR #2872 (merged 2026-11-16 14:05 UTC); row 12 set to `DONE` and the specifications of #2838 and #2850 archived to `docs/issues/closed/`.
- 2026-11-16 21:52 UTC - Claude Code (Opus 5.5) - #2876 closed by PR #2888 (merged 2026-11-16 21:49 UTC); row 13 set to `DONE` and the spec archived to `docs/issues/closed/2876-1347-peer-id-test-helper/`.
- 2026-11-17 10:57 UTC - Claude Code (Sonnet 5.5) - Created #2902 (`tracker-core`, row 14; the link under #1347 is set by the maintainer). Clean baseline at `5833cdae9`, filtered to the package source: unit-only (`--all-features --lib`) lines 80.31% (4,099 / 5,104), regions 80.20%, functions 72.01%, 157 unit tests; aggregate lines 82.15%; integration-only 44.05% (12 tests). The MySQL and PostgreSQL driver suites skip themselves without Docker and two environment variables, so those 10 files count as 0-4% covered; the container-gated scope is not yet measured. Delivered in slices S0-S5; the row stays `TODO` until the first implementation slice starts.
- 2026-11-17 12:43 UTC - Claude Code (Opus 5.5) - #2902 T1b, measured on 2026-11-17 after the maintainer allowed pulling the `mysql:8.0` and `postgres:16` images: with both driver suites running, the `tracker-core` aggregate is lines 93.80% (4,830 / 5,149). Correction: the commit that recorded T1b edited the 10:57 entry above in place; its original text is restored (review finding F9 of #2903).
- 2026-11-18 09:10 UTC - Claude Code (Opus 5.5) - #2902 re-measured its baseline with stable Rust 1.100.0 and `cargo-llvm-cov 0.9.1` (Rust 1.99.1 with `cargo-llvm-cov 0.6.16` cannot measure after the Cargo 1.100.0 test-binary layout change): `tracker-core` unit-only lines 79.32% (was 80.31%), aggregate 81.15% (was 82.15%), container-gated 92.67% (was 93.80%), at the same commit. The other packages' rows keep their own toolchains.
- 2026-11-18 10:20 UTC - Claude Code (Claude Fable 5.2) - Added the "Publishing gate" paragraph under the `Subissues` table through PR torrust/torrust-tracker#2935 (issue #2583): by the maintainer's decision of 2026-11-18, a crate may be published under #2583 once its own package-testing subissues are closed, and EPIC #1669 no longer waits for this EPIC to close as a whole. No subissue was created or changed.
- 2026-11-21 13:24 UTC - Claude Code (Opus 5.5) - #2902 S1 (`statistics/`) closed, measured on its `develop` base `44ce734fe`: `tracker-core` unit-only lines 84.41% (79.45% on the base), aggregate 84.41% (81.27% on the base); the aggregate now equals unit-only, so the integration binary covers no line the unit tests miss. Row 14 is `IN_PROGRESS`.
- 2026-11-23 16:21 UTC - Claude Code (Sonnet 5.5) - #2902 S2 (the SQLite persistence boundary) closed, measured on its `develop` base `f73a359f8`: `tracker-core` unit-only lines 87.11% (84.47% on the base), aggregate 87.11% (84.47% on the base); the aggregate still equals unit-only. Row 14 stays `IN_PROGRESS`.
- 2026-11-24 17:03 UTC - Claude Code (Sonnet 5.5) - #2902 S3 (MySQL and PostgreSQL drivers) closed, measured on its `develop` base `b81e4512e`: `tracker-core` unit-only lines 87.36% (87.13% on the base), aggregate 87.38% (87.13% on the base); only the driver constructors are Docker-free testable (an unreachable endpoint takes 30 s). Row 14 stays `IN_PROGRESS`.
- 2026-11-25 15:53 UTC - Claude Code (Sonnet 5.5) - #2902 S4 (authentication and whitelist) closed, measured on its `develop` base `41f294c9d`: `tracker-core` unit-only lines 88.12% (87.38% on the base), aggregate 88.14% (87.38% on the base). The slice's mutation checks found two production bugs (a panic on an overflowing random-key duration; concurrent identical whitelist adds fail), each with its own issue and session. Row 14 stays `IN_PROGRESS`.
- 2026-11-25 16:50 UTC - Claude Code (Sonnet 5.5) - #2902 S4 measured again after the branch was rebased on `develop` `8f8202582` (#3042) and after the first review of its pull request, from a clean coverage target at the head and at the base (the head without the slice's changes under `packages/`): `tracker-core` unit-only lines 88.20% (87.45% on the base), aggregate 88.20% (87.45% on the base); the EPIC rows above hold these values and supersede the 15:53 entry's. The slice's two production bugs are now #3051 (an overflowing random-key duration panics) and #3052 (concurrent identical whitelist adds fail). Row 14 stays `IN_PROGRESS`.
- 2026-11-30 17:40 UTC - Claude Code (Sonnet 5.5) - #2902 S5 (the torrents, the handlers and the container) measured on `develop` at the merge of #3082: `tracker-core` unit-only lines 88.87% (88.16% on the base), aggregate 88.87% (88.18% on the base); the issue ends at lines +9.55 pp unit-only (+7.72 pp aggregate) over its baseline, with 387 unit tests. The bounded mutation run gave 92 caught, 2 missed and 34 unviable of 128 mutants ([mutation evidence](../../closed/2902-1347-add-tests-tracker-core/mutation-evidence.md)); the manual scenarios M1-M3 passed. The S5 pull request closes #2902; row 14 turns `DONE` when its spec moves to `closed/`.
- 2026-12-01 10:30 UTC - Claude Code (Sonnet 5.5) - #2902 closed by the merge of #3098 (S5) on 2026-12-01; the spec moved to `docs/issues/closed/` and row 14 is `DONE`. Final `tracker-core` unit-only lines 88.87% (79.32% at the start), aggregate 88.87% (81.15% at the start).
- 2026-12-02 18:04 UTC - Claude Code (Sonnet 5.5) - Synchronized this spec with the repository and GitHub state. Added the Phase 3 result as the new "Remaining Package Needs" section (the packages still to assess, their risk and order, and the deferrals with rationale; the 2026-11-09 assessment figures were not re-measured) and ticked the checkbox about remaining package needs. Corrected row 11: F5 is fixed (#2876 through #2878 and #2888), not drafted. The bugs found by the `primitives` and `tracker-core` work were filed and handled outside this EPIC: #2838 and #2850 (row 12), #3051, #3052 and #3055 (closed), and the open follow-ups #2986 (the fixed listener-start sleep in the `tracker-core` test environment) and #3095 (`PeerKey` enforcing the maximum expiry by construction). The ADR of #2842 (`docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`) was amended: its statements that described #2850 as planned are in the past tense.
- 2026-12-03 12:12 UTC - Claude Code (Sonnet 5.5) - Subissue #2361 (row 9) is done: PR #3156 merged and the issue closed. The summary check now fails with a message naming the empty discovery output. The spec moved to `docs/issues/closed/` and row 9 is `DONE`.
- 2026-12-09 16:11 UTC - Claude Code (Opus 5.5) - Created #3192 (`http-protocol`, row 15; its link under #1347 and its Type are set by the maintainer) after the spec-only PR #3161 merged. Baseline at `939c3dd79` with stable Rust 1.100.0 and `cargo-llvm-cov 0.9.1`, filtered to the package source: unit-only (= aggregate, the package has no integration target) lines 81.40% (1,221 / 1,500), regions 81.48%, functions 78.07%. Both coverage tables have the new row; the "Additional" row is now 16.
- 2026-12-15 17:16 UTC - Claude Code (Opus 5.5) - #3192 S1 (announce parsing: the parse side of `announce.rs`, `query.rs`, `percent_encoding.rs`) re-measured `http-protocol` unit-only (= aggregate) at lines 88.14% (1,724 / 1,956), regions 88.92%, functions 85.48%, 224 unit tests. Both coverage tables carry the new values.
- 2026-12-15 19:53 UTC - Claude Code (Opus 5.5) - #3192 S1 was re-measured after review round 1 of PR #3300 changed a test generator in `query.rs`: lines 88.29% (1,749 / 1,981), regions 89.04%, functions 85.71%, 224 unit tests. Both coverage tables carry these values, which replace the 17:16 UTC ones.
- 2026-12-22 17:53 UTC - Claude Code (Opus 5.6) - #3192 S1 was re-measured after review round 2 of PR #3300 split one length test in `percent_encoding.rs`: lines 88.32% (1,755 / 1,987), regions 89.08%, functions 85.76%, 224 unit tests. Both coverage tables carry the new values.
- 2026-12-23 10:45 UTC - Claude Code (Opus 5.6) - #3192 S1 merged through PR #3300 (`e0535df38`); S2 (the scrape parser and the request builders) started. The coverage values are unchanged.
- 2026-12-25 21:07 UTC - Claude Code (Opus 5.6) - #3192 S2 (the scrape parser, the scrape query builder and the client side of `announce.rs`) re-measured `http-protocol` unit-only (= aggregate) at lines 94.07% (2,000 / 2,126), regions 94.61%, functions 93.21%, 248 unit tests. Both coverage tables carry the new values.

## Acceptance Criteria

- [ ] All required package-testing subissues are created and linked.
- [x] Implementation order and package-scoped delivery strategy are explicit.
- [x] Coverage policy requires a recorded baseline, an aim to increase it, and prioritization of critical behavior over an arbitrary percentage for each subissue.
- [x] Dependencies, blockers, and remaining package needs are documented and current ([Remaining Package Needs](#remaining-package-needs), recorded 2026-12-02).
- [x] Epic status reflects actual state of linked subissues.
- [x] Every completed subissue includes automated verification evidence.
- [x] Every completed subissue includes manual verification evidence.
- [x] Every completed subissue includes post-implementation acceptance criteria review.
- [x] Documentation and governance updates are included when required.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                                              |
| ----- | ---------------------- | --------------------------------------------------------------------------------------------------------------------- |
| AC1   | TODO                   | EPIC subissue table and GitHub issue links                                                                            |
| AC2   | DONE                   | Delivery strategy in this spec                                                                                        |
| AC3   | DONE                   | Scope and delivery strategy in this spec                                                                              |
| AC4   | TODO                   | Subissue specs and progress logs                                                                                      |
| AC5   | DONE                   | #2136 status in the subissues table and its specification                                                             |
| AC6   | DONE                   | #2136 automatic-verification records                                                                                  |
| AC7   | DONE                   | #2136 manual-verification records                                                                                     |
| AC8   | DONE                   | #2136 post-implementation acceptance-verification record                                                              |
| AC9   | DONE                   | #2136 specification and this EPIC update; no additional behavior, workflow, or governance documentation was required. |

## Risks and Trade-offs

- Coverage percentage can conceal critical low-coverage files behind strong aggregate results; mitigate it by maintaining per-file and uncovered-area evidence, then selecting behavior by risk rather than pursuing a percentage target.
- Combined coverage can conceal whether a unit or integration binary executed a source seam; mitigate it by recording separate test-level measurements whenever aggregate coverage is used for a coverage decision.
- Raw coverage formats can be too large or tool-oriented for code review; mitigate this by committing a concise, human-readable issue-local evidence document and retaining the reproducible command instead.
- Testing may expose design seams that are difficult to isolate; make small testability refactorings only when justified and keep unrelated refactoring out of scope.
- New packages or package extractions can change the inventory during the EPIC; add concrete subissues as needs are identified and record deferrals explicitly before closing the EPIC.

## References

- GitHub EPIC: https://github.com/torrust/torrust-tracker/issues/1347
- Related issues: #1348, #1349, #2136, #2149, #2637, #2824, #2902
- Package inventory: `docs/packages.md`
- Reference package: `packages/tracker-core/`
- Coverage tooling: `cargo llvm-cov`
- Related historical work: #753, #1181, #1226, #1266
- Test-pattern catalog: `docs/testing/refactoring-patterns/README.md`
