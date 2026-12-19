---
semantic-links:
  skill-links:
    - write-unit-test
    - run-pre-commit-checks
    - run-pre-push-checks
  related-artifacts:
    - docs/testing/README.md
    - tests/AGENTS.md
    - packages/AGENTS.md
    - packages/e2e-tools/README.md
    - .github/workflows/testing.yaml
    - .github/workflows/container.yaml
    - .github/workflows/db-compatibility.yaml
---

# Testing Strategy

This guide helps contributors select the lowest-cost test layer that can prove
an observable behavior. It complements, rather than replaces, the detailed
procedures and conventions linked below.

## Strategy

1. **More unit tests are better.** They are the primary target for coverage
   growth because they are fast, deterministic, and low-maintenance.
2. **Test as close to the code as possible.** Put behavior in a package-level
   test when it can be proved there; do not promote it to the root application
   or E2E layer without a boundary that requires it.
3. **Use root-level integration tests only for orchestration.** These tests are
   for behavior involving multiple services assembled by the tracker application
   container, rather than an individual package.
4. **Use E2E as the outermost safety net.** It validates the packaged artifact
   and real-client interoperability, but is slower and less precise than lower
   layers.

When behavior remains untested, record the reason as required by the
[unit-test skill](../.claude/skills/write-unit-test/SKILL.md).

## Why the Suite Looks This Way

The project had no automated tests roughly three years ago. E2E tests were
introduced first because they could be added without refactoring the existing
application. The subsequent extraction and refactoring of workspace packages
made unit and package-level integration tests practical.

The E2E suite is therefore proportionally large, but it is not the default model
for new coverage. The current direction is toward maintainable unit and
package-level tests, as supported by [EPIC #1347](https://github.com/torrust/torrust-tracker/issues/1347).

## Test Layers

| Layer                                         | Use it when                                                                                                      | It proves                                                                                              | It does not prove                                                                           | Representative example                                                                                             | Authoritative guidance                                                                                                                            |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| Unit and documentation tests                  | A package type, function, or module has behavior that can run without I/O or a deployed service.                 | The focused behavior is correct in isolation.                                                          | Cross-package wiring, process behavior, or a packaged runtime.                              | [`Driver` tests](../packages/primitives/src/driver.rs)                                                             | [Unit-test skill](../.claude/skills/write-unit-test/SKILL.md); [package testing guidance](../packages/AGENTS.md#testing-packages)     |
| Package-level in-process integration          | A package boundary needs real collaborators, such as a server and its handler, without the complete application. | The package's components work together through its public boundary.                                    | Application-wide service coordination or the compiled tracker executable.                   | [HTTP server contract tests](../packages/axum-http-server/tests/server/v1/contract/)                               | [Package testing guidance](../packages/AGENTS.md#testing-packages); [test refactoring patterns](testing/refactoring-patterns/README.md)           |
| Root application-level in-process integration | An observable behavior needs the complete application container and multiple coordinated services.               | Application startup, cross-service coordination, aggregate metrics, and job or shutdown orchestration. | OS process boundaries, signals sent to the tracker executable, or container-image behavior. | [Port-zero metrics suite](../tests/metrics/port_zero.rs)                                                           | [Root integration-test guidance](../tests/AGENTS.md)                                                                                              |
| Executable-boundary integration               | The behavior requires starting the compiled tracker as a child process, such as OS-signal handling.              | The native executable starts and reacts correctly at its process boundary.                             | Container-image behavior or interoperability with an external BitTorrent client.            | [Native tracker fixture](../tests/common/native_tracker/mod.rs)                                                    | [Child-process configuration isolation](../tests/AGENTS.md#child-process-configuration-isolation)                                                 |
| Container E2E                                 | The tracker must be exercised as the built container artifact with project-controlled clients.                   | The image builds and tracker behavior works through its network boundary.                              | Interoperability with a production BitTorrent client or every database backend.             | [`e2e_tests_runner`](../packages/e2e-tools/README.md#binaries)                                                     | [E2E tools usage](../packages/e2e-tools/README.md); [container workflow](../.github/workflows/container.yaml)                                     |
| Container plus qBittorrent E2E                | Compatibility must be demonstrated against a real BitTorrent client and configured database backend.             | The containerized tracker interoperates with qBittorrent for the selected backend.                     | Isolated package behavior or exhaustive coverage of all failure paths.                      | [`qbittorrent_e2e_runner`](../packages/e2e-tools/README.md#binaries)                                               | [E2E tools usage](../packages/e2e-tools/README.md); [container workflow](../.github/workflows/container.yaml)                                     |
| Database compatibility                        | A persistence change affects MySQL or PostgreSQL driver behavior or supported-version compatibility.             | The selected tracker-core database-driver scenarios work against the workflow's version matrix.        | Complete tracker container behavior or SQLite behavior not covered by the scenario.         | [Database compatibility workflow](../.github/workflows/db-compatibility.yaml)                                      | [Database compatibility workflow](../.github/workflows/db-compatibility.yaml); [package testing guidance](../packages/AGENTS.md#testing-packages) |
| Manual verification                           | A scope changes runtime-observable behavior.                                                                     | The recorded scenario worked in the reviewed environment.                                              | Repeatable coverage across inputs, platforms, and future changes.                           | [Manual HTTP completion E2E procedure](../.claude/skills/manual-http-download-completion-e2e/SKILL.md) | [Issue-specification workflow](issues/README.md); the applicable [testing skill](../.claude/skills/README.md#testing)                                  |

## Validation Ownership

Choose focused checks while developing, then use the repository gates for their
respective responsibilities:

| Owner                    | Responsibility                                                                                                                   | Detailed procedure                                                                                               |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Developer-focused checks | Give fast feedback for the changed package, test, documentation page, or workflow. They do not replace repository gates.         | [Package testing guidance](../packages/AGENTS.md#testing-packages)                                               |
| Pre-commit               | Performs the fast local gate: dependency checks, all linters, Containerfile linting, and documentation tests.                    | [Pre-commit checks](../.claude/skills/run-pre-commit-checks/SKILL.md)                           |
| Pre-push                 | Performs nightly checks, the workspace packaging check and the full stable test suite; it intentionally excludes E2E tests.      | [Pre-push checks](../.claude/skills/run-pre-push-checks/SKILL.md)                               |
| CI                       | Is the merge authority. It runs workflow-selected validation, including container and qBittorrent E2E coverage where applicable. | [Testing workflow](../.github/workflows/testing.yaml); [container workflow](../.github/workflows/container.yaml) |
| Manual verification      | Complements automated evidence with scenario status and recorded evidence in the relevant issue specification.                   | [Issue-specification workflow](issues/README.md)                                                                 |

## Pull-Request Package Coverage

The `Generate Coverage Reports (PR)` workflow reports source-line coverage changes for directly
changed workspace packages. It discovers packages from Cargo metadata and the pull-request diff,
runs package-scoped `cargo llvm-cov` coverage at the pull request base and head revisions, and
reports the exact covered/instrumented line counts in the workflow summary.

The comparison is informational: it never blocks merging. A package result is marked as a warning
only when head source-line coverage has decreased by more than five percentage points. A package
moved without changing its Cargo name is compared using its base and head directories. New,
removed, renamed, or otherwise non-comparable package outcomes are reported as unavailable rather
than as a passing comparison. The issue-local evidence and package table in [EPIC #1347](issues/open/1347-overhaul-packages-testing/EPIC.md)
remain the durable coverage record; this workflow does not maintain a coverage baseline file.

## Verification Types

Use three distinct verification activities; they produce different evidence and
must not substitute for one another.

| Activity                       | Purpose                                                                                                                            | Required evidence                                                                                                                                                        |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Automatic tests                | Maintained, repeatable claims about product behavior at the lowest suitable test layer.                                            | Rust test code executed through the repository test toolchain.                                                                                                           |
| Manual verification            | Real human-oriented use of a finished feature or reproduction of a fixed bug, especially to reveal integration and usability gaps. | Actual steps, commands, program output, relevant tracker logs, and conclusions in the issue-local `manual-verification-evidence.md`.                                     |
| Disposable verification script | Temporary issue-local automation that efficiently drives or captures a concrete verification scenario.                             | The script, its automatic-test rationale, and its removal/retention owner in the issue specification. Python additionally requires a recorded reason Rust is unsuitable. |

Automatic tests should absorb durable product-behavior checks from disposable
scripts when practical. For runtime changes, manual verification remains necessary even
when tests pass because it verifies how a person actually uses the finished artifact.
It routinely exposes integration and usability gaps that tests written by the
implementer do not, such as "how am I supposed to use this?" moments, unclear
error messages, or missing documentation.

Examples of human-oriented manual verification:

- **Bug fix:** reproduce the original bug on the fixed build using the same
  steps the reporter would follow, and confirm it no longer happens.
- **New CLI option:** build the release binary, read only the `--help` output
  and the documentation, start the tracker the way an operator would, and check
  the logs show the expected effect.
- **New configuration behavior:** write a real configuration file, start the
  tracker, and exercise the affected service with a real client (for example
  `tracker_client` or `curl`) instead of asserting on internal state.
- **Error path:** trigger the failure as a user would (wrong path, bad file,
  missing permission) and judge whether the message tells the user what to fix.

Each example produces evidence that is a recording of what really happened:
the exact commands, their output, and the relevant tracker log lines.

For the operational requirements, see [root integration-test guidance](../tests/AGENTS.md#test-implementation-language) and the issue template's [manual verification and disposable script sections](templates/ISSUE.md#manual-verification-scenarios).

### Manual Verification Applicability

Apply the [authoring rule](../.claude/skills/create-issue/SKILL.md#manual-verification-applicability)
to each scope in each issue or epic subissue. Substitute evidence supports a decision about
unchanged runtime behavior. It never counts as an executed manual scenario.

| Change                                             | Expected decision                                              | Evidence                                                                                      |
| -------------------------------------------------- | -------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Correct an ADR explanation                         | Eligible if only explanatory text changes                      | Reviewed documentation diff and link-check results                                            |
| Extract a test-only fixture helper                 | Eligible if production code and runtime behavior are unchanged | Fixture diff and affected test results                                                        |
| Extract a private helper                           | Eligible after confirming observable behavior is preserved     | Before-and-after control-flow review and regression test results                              |
| Change the HTTP announce response                  | Refuse even if tests pass or the tracker cannot start          | Actual announce request, response and relevant logs, or `BLOCKED` until execution is possible |
| Update documentation and change UDP error handling | Assess the two scopes separately                               | Approved documentation record and actual UDP error reproduction evidence                      |

To test the [issue](templates/ISSUE.md#acceptance-verification) and
[epic](templates/EPIC.md#acceptance-verification) templates, draft each case above. Try the
mixed case both within one issue and across two subissues. Verify that the documentation
scope needs no placeholder scenario and that its approval cannot cover the UDP change.
Remove approval, substitute results or independent review in turn and check that each omission
keeps the criterion `TODO`. Then add a runtime change to an approved scope and verify that it
requires a scenario again. A blocked scenario must never appear as `Executed`.

**Completed example (fictional).** The following references illustrate entries in an issue log.

- Scope: ADR 12, explanation of the existing timeout only.
- Reason: Only prose changed. The timeout value and implementation are unchanged.
- Substitute evidence: Diff review (log entry 4, prose only) and link check (entry 5, no broken links).
- Maintainer approval: Lee approved non-applicability for that paragraph in entry 6.
- Independent task review: Sam checked the final diff and entries 4–6 in entry 7 and confirmed
  the approval covers the full change and no runtime behavior changed.

## Advisory External Link Monitoring

The [External Link Check workflow](../.github/workflows/external-link-check.yaml) runs Lychee
online every Monday at 06:00 UTC and can be started manually from GitHub Actions. It is advisory:
it never runs on pushes or pull requests and is not a merge requirement, but Lychee failures fail
the workflow. It retains a Markdown report for 14 days regardless of the workflow outcome.

When it fails, download the report and rerun the workflow once to distinguish a transient network
or rate-limit failure from a persistent broken link. Fix persistent URLs. An intentional exception
must be a narrowly scoped, documented exclusion in `.github/lychee-online.toml`; do not weaken
the offline local-link policy in `lychee.toml`.

## Writing Maintainable Tests

Tracked repository test code is Rust. The operational policy and its narrowly
defined Python exception are in the [root integration-test guidance](../tests/AGENTS.md#test-implementation-language).

The [unit-test skill](../.claude/skills/write-unit-test/SKILL.md)
is the source of truth for Test Desiderata, behavior-focused naming, visible
Arrange-Act-Assert structure, deterministic clocks, isolation, and lifecycle
fixture design.

When a correct test does not clearly communicate the behavior it protects,
consult the [test refactoring-pattern catalog](testing/refactoring-patterns/README.md).
The catalog contains reviewed repository-native patterns for improving test
maintainability, readability, and expressiveness without changing the behavior
under test. Use a pattern only where its stated constraints apply; keep the
production Act and observable assertions visible.

Use [test helpers](../packages/test-helpers/README.md) for shared test configurations,
logging and random data. For root integration tests, follow the port isolation, fixture shutdown,
and scenario constraints in [`tests/AGENTS.md`](../tests/AGENTS.md).

## Tests, Benchmarks, and Profiling

Tests establish correctness claims. [Benchmarks](benchmarking.md) measure
performance under defined workloads, while [profiling](profiling.md) identifies
where a workload spends time or memory. These tools can reveal regressions and
guide optimization, but they do not replace correctness tests or the repository
quality gates.

## Further Reading

- [Testing guidance and pattern catalog](testing/README.md)
- [Package architecture and testing guidance](../packages/AGENTS.md)
- [Main application integration-test guidance](../tests/AGENTS.md)
- [Container test rationale ADR](adrs/20260603000000_keep_unit_tests_inside_container_build.md)
- [Test log assertion ADR](adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md)
