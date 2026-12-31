---
semantic-links:
  skill-links:
    - write-unit-test
  related-artifacts:
    - tests/metrics/port_zero.rs
    - tests/metrics/fixed_ports.rs
    - tests/common/mod.rs
    - src/app.rs
    - docs/issues/closed/1419-allow-multiple-integration-tests-at-main-app-level/ISSUE.md
    - docs/issues/drafts/increase-main-app-integration-test-coverage/ISSUE.md
---

# Integration Tests — AI Agent Guidelines

## Purpose

This directory contains **main application-level integration tests**. These tests verify behavior
that can only be tested by running the complete Torrust Tracker application with multiple services
coordinated through the application container.

## What Belongs Here

Integration tests at this level should focus on **application-level concerns**:

- **Multiple tracker instances**: Running HTTP and UDP trackers simultaneously on different ports
- **Global metrics aggregation**: Metrics that aggregate data across all running tracker instances
- **Application container lifecycle**: Container initialization, service registration, shutdown coordination
- **Job manager orchestration**: Background jobs interacting with multiple services
- **Cross-service coordination**: Interactions between HTTP API, trackers, and core services
- **Bootstrap and configuration**: Application startup with complex multi-service configurations
- **Health check aggregation**: Health status across all registered services

## What Does NOT Belong Here

Most tests should be in the corresponding `packages/*/tests/` directories:

- **Single-service behavior**: Test HTTP tracker logic in `packages/axum-http-server/tests/`
- **Protocol parsing**: Test in `packages/http-protocol/tests/` or `packages/udp-protocol/tests/`
- **Core tracker logic**: Test in `packages/tracker-core/tests/`
- **Database operations**: Test in `packages/swarm-coordination-registry/tests/`
- **API endpoints**: Test in `packages/axum-rest-api-server/tests/`
- **Individual component behavior**: Always prefer package-level tests for isolated components

**Guideline**: If the test can be written at the package level, it should be. Only use main-level
integration tests when you genuinely need the full application context.

**Exception — root `src/bin` tools**: a black-box test of a binary in the root `src/bin` (for example
`tests/http_health_check.rs`) also lives here, because `CARGO_BIN_EXE_<name>` reaches only the
integration tests of the package that owns the binary. Such a test runs the tool, not the tracker.

**Exception — cross-protocol parity tests**: `tests/num_want_parity.rs` compares the UDP and HTTP answers to
one value table. It starts no application and does not use `TrackerApplicationFixture`: it composes the
`udp-core` and `http-core` services on one `tracker-core` container and drives each through its public
`handle_announce`. The HTTP path starts at the `numwant` query text, parsed by the public `http-protocol` types; the UDP
path starts at an `AnnounceRequest` built from an `i32` (the BEP 15 byte parsing of every `i32` is pinned in
`packages/udp-protocol`, not here). It therefore holds several `#[tokio::test]` functions instead of the
single runner described under Execution Model, and it needs no port or workspace. Add a test of that kind here
only when the contract is the *comparison* of two protocols; a single-protocol contract belongs in that
protocol's package.

## Execution Model

Each top-level Rust source file in `tests/` is a **separate Cargo integration-test
executable** (and therefore a separate operating-system process). A single test
executable manages **one tracker application instance** with a fixed initial
configuration. Scenario functions run sequentially against that instance.

A different initial configuration requires a separate top-level file. For example:

| File                                              | Purpose                                                     |
| ------------------------------------------------- | ----------------------------------------------------------- |
| `tests/metrics/port_zero.rs`                      | Port-zero aggregate metrics and duplicate-instance identity |
| `tests/metrics/fixed_ports.rs`                    | Fixed-port aggregate metrics and routing                    |
| `tests/metrics/udp_error_*.rs`                    | Enabled/disabled UDP cookie-error metric policy             |
| `tests/banning/udp_metrics_disabled_port_zero.rs` | Disabled-listener banning metric                            |
| `tests/persistence/scrape_after_restart.rs`       | Persisted scrape downloads survive an application restart  |
| `tests/scrape/protocol_parity.rs`                 | HTTP and UDP answer the same scrape alike up to 74 hashes  |
| `tests/lifecycle/fixture_shutdown_assertion.rs`   | The fixture's shutdown fails when a component does not stop |
| `tests/scaffold.rs`                               | Scaffolding demo — same pattern, isolated process           |

Each binary defines a single `#[tokio::test]` runner that starts the tracker
once, then calls scenario functions sequentially. Scenario functions are plain
async functions that receive the `AppContainer` and assert behavior.

To test state that must survive a restart, call
`TrackerApplicationFixture::restart`. It gracefully stops the application, with
the same sequence and the same check of the component outcomes as `shutdown`,
and starts a new one on the same workspace, so persisted data remains and
in-memory state is lost. Only one tracker instance runs at a time; rediscover port-zero
endpoints after the restart.

### Scenario Design

- Follow Arrange, Act, Assert (AAA) visibly in every scenario.
- Give each scenario one observable contract and one reason to fail. Do not
  combine metric filtering, protocol responses, and ban enforcement in one
  scenario merely because they share setup.
- Default to port-zero configurations. They exercise parallel-safe bindings,
  duplicate configured addresses, and canonical runtime identity together.
- Keep fixed-port binaries only for behavior that specifically depends on an
  explicit configured address and binding.
- Add a top-level binary even when its initial configuration is similar if an
  existing binary's shared aggregate metrics or security state would make the
  scenario depend on prior traffic. A separate binary supplies a fresh process,
  repositories, and ban service.

Cargo may run these binaries in parallel. Each binary binds to port `0`
(OS-assigned ephemeral ports) by default, uses its own `TempDir` workspace,
and passes its workspace file through the explicit configuration-path API, so
no base-source environment conflict occurs. Fixed-port binaries (e.g., `metrics-fixed-ports`)
use distinct non-overlapping ports, and bind them on a random loopback address from
`torrust_tracker_test_helpers::random::loopback_ipv4()` instead of `0.0.0.0`. Two runs of the
same binary on one machine (for example from two checkouts) then use the same ports on different
addresses and do not collide. The test holds the same ports on a second loopback address before
the tracker starts, so a return to `0.0.0.0` fails it. macOS and the BSDs configure only `127.0.0.1`, so such a test runs
on Linux only; Windows is skipped conservatively.

### Child-Process Configuration Isolation

Executable-boundary tests may start the tracker as a child process instead of
calling `app::start()` in their integration-test executable. Pass
`--config-toml-path <workspace-local-path>` to the child and remove both
`TORRUST_TRACKER_CONFIG_TOML` and `TORRUST_TRACKER_CONFIG_TOML_PATH` from that
`Command`. This makes the selected source visible in the invocation and prevents
inherited base-source environment state from affecting the child. The CLI path
outranks both environment base sources; per-value
`TORRUST_TRACKER_CONFIG_OVERRIDE_*` variables still apply. Each child must use a
separate `TempDir` workspace and port-zero listener configuration.

In-process application fixtures pass their workspace file to
`app::start_with_explicit_config_toml_path`. Do not mutate configuration
variables in in-process tests unless legacy environment-source behavior is the
contract under test; serialize and restore such mutations within that test
module.

### Why one binary per configuration?

The 1:1 mapping between integration-test binaries and tracker configurations
exists because the current application startup has several process-global
lifecycle constraints that prevent running multiple isolated tracker instances
in the same process:

1. **`tracing` global initialization**: The `tracing` crate initializes a
   global subscriber. Once set, it cannot be reset for a second tracker
   instance in the same process. This means tracker applications sharing a
   process would share logging state and configuration.
2. **Static secrets and clock state**: Values such as seed secrets and the
   deterministic test clock are process-global. While these could be refactored
   into injected dependencies, they remain lifecycle constraints today.

Until these global side effects are eliminated (tracked in
[#1430](https://github.com/torrust/torrust-tracker/issues/1430)), each
integration-test binary must start exactly one tracker instance with one fixed
configuration. Scenario functions run sequentially against that shared instance.

## Test Implementation Language

All tracked repository test code must be Rust. Python is permitted only for
non-test external tooling when separately justified. Do not add Python scripts
as test automation, test fixtures, or test assertions.

Manual verification and disposable verification scripts are not tracked test
code. Follow [the testing strategy](../docs/testing.md#verification-types) and
the issue template for their separate evidence and rationale requirements.

## Test Infrastructure Requirements

All integration tests at this level must:

1. **Use port `0` for bind addresses by default**: The OS assigns free ephemeral ports,
   preventing conflicts when tests run in parallel. Fixed ports are permitted when the
   test scenario specifically requires distinct addresses (e.g., verifying per-instance
   behavior). Use non-overlapping port ranges and document the constraint. The
   `cli-configuration` target reserves TCP ports `43152-43156` to distinguish
   CLI, environment-source, and override selection in executable-boundary tests.
2. **Use isolated temporary workspaces**: Use `tempfile::TempDir` to create
   isolated directories with separate config files and storage subdirectories
3. **Extract actual bound ports**: Query `AppContainer`'s `Registar` to get the OS-assigned ports
   for making requests
4. **Be independent**: Each top-level test binary must be able to run in isolation or concurrently
   with others (it is the binary, not the function, that is the unit of isolation)
5. **Shut down explicitly**: Start suites with `TrackerApplicationFixture::start`, then call
   `fixture.shutdown().await` after the final scenario. This runs the production shutdown
   sequence before dropping the workspace: it calls `app::begin_shutdown` and waits for every
   component up to the configured `[application.shutdown]` deadline (25 seconds by default; a
   suite can set its own in its TOML). It then panics when a component did not stop gracefully
   (it failed, panicked or was aborted at the deadline), and the message names those components.
   `Drop` cannot provide awaited async teardown. If a scenario panics before that call, `Drop`
   only begins the shutdown and ordinary Rust drop semantics release the workspace; nothing
   awaits the components or checks their outcomes. Keep scenarios small and ensure successful
   paths always perform the explicit shutdown.

## Current Test Structure

```text
tests/
├── AGENTS.md                         # This file
├── CLAUDE.md                         # Loads AGENTS.md
├── common/
│   ├── configuration.rs              # Shared integration-test configurations
│   ├── http_requests.rs              # HTTP tracker test helpers
│   ├── mod.rs                        # Re-exports from submodules
│   ├── native_tracker/               # The tracker child process from startup through readiness, shutdown, or drop cleanup
│   │   ├── command.rs                # Fixture configuration and child command construction
│   │   ├── failed_start.rs           # Children expected to fail startup
│   │   ├── health.rs                 # Endpoint log parsing and health probes
│   │   ├── mod.rs                    # Running child lifecycle
│   │   ├── output.rs                 # Child output capture
│   │   └── ports.rs                  # Loopback port reservation
│   ├── statistics.rs                 # Aggregate statistics query helpers
│   ├── udp_requests.rs               # UDP tracker test helpers
│   └── workspace.rs                  # Workspace, lifecycle fixture, and URL discovery
├── banning/
│   ├── udp_metrics_disabled_port_zero.rs # Disabled-listener ban statistics
│   ├── udp_shared_connection_id_error_limit.rs # Two listeners share one connection-ID error budget
│   └── udp_shared_connection_id_error_limit_reverse_order.rs # The same budget with the listener declarations reversed
├── configuration/
│   ├── cli_configuration.rs          # Executable-boundary configuration contracts for the tracker CLI
│   └── cli_configuration/
│       ├── base_source_precedence.rs # Base-source precedence
│       ├── inconsistent_settings.rs  # Settings that contradict each other
│       ├── invalid_sources.rs        # Invalid configuration sources
│       └── per_value_overrides.rs    # Per-value overrides
├── lifecycle/
│   ├── fixture_shutdown_assertion.rs # The fixture's shutdown fails when a component does not stop
│   ├── shutdown_policy.rs            # Shutdown policy of the tracker binary (Unix)
│   └── signals.rs                    # Signal handling of the tracker binary (Unix)
├── metrics/
│   ├── fixed_ports.rs                # Fixed-port metrics and routing
│   ├── port_zero.rs                  # Port-zero metrics and identity
│   ├── statistics_disabled_logs.rs   # Trackers with usage statistics disabled log no WARN or ERROR
│   ├── udp_error_disabled_port_zero.rs # Disabled-listener error filtering
│   └── udp_error_enabled_port_zero.rs # Enabled-listener error metrics
├── http_health_check.rs              # Black-box contract tests of the `http_health_check` binary
├── num_want_parity.rs                # UDP `num_want` and HTTP `numwant` give the same verdicts (issue #3173)
├── persistence/
│   ├── completed_downloads_on_shutdown.rs # Completed downloads persisted by a graceful shutdown
│   └── scrape_after_restart.rs       # Persisted scrape downloads after a restart
├── protocol/
│   └── announce_port_parity.rs       # Same announce port verdict on HTTP and UDP
├── scaffold.rs                       # Scaffolding demo — pattern reference for new binaries
└── scrape/
    └── protocol_parity.rs            # HTTP and UDP answer the same scrape alike
```

## Future Test Coverage

The list of valuable integration tests to add at the main application level, ordered by priority,
is in the draft issue
[Increase main-application integration test coverage](../docs/issues/drafts/increase-main-app-integration-test-coverage/ISSUE.md).

## Adding a New Integration-Test Binary

1. **Confirm it belongs here**: Can this test be written at the package level? If yes, write it there.
2. **Determine the initial configuration**: If your scenarios need a different tracker
   configuration than the existing suite, create a new explicit Cargo test target
   (e.g., `tests/metrics/fixed_ports.rs`). If they share the same configuration, add
   scenarios to the existing suite's runner function.
3. **Reuse shared utilities**: Import `mod common;`, use `TrackerApplicationFixture::start` for
   workspace setup and tracker startup, then call `fixture.shutdown().await` after the final
   scenario. Use the remaining helpers for port discovery.
4. **Use port `0` by default**: Bind services to port `0` unless the scenario specifically
   requires distinct fixed addresses. Bind fixed ports on a random loopback address, as
   `tests/metrics/fixed_ports.rs` does.
5. **Extract bound ports**: Query the registar or `AppContainer` to discover actual socket addresses.
6. **Document the purpose**: Add clear doc comments explaining what application-level behavior is
   being tested.
7. **Reference existing code**: See `tests/metrics/fixed_ports.rs` for the canonical
   pattern: one `#[tokio::test]` runner, one config constant, scenario functions that receive
   the `AppContainer`.

## References

- [Issue #1419](../docs/issues/closed/1419-allow-multiple-integration-tests-at-main-app-level/ISSUE.md) - Infrastructure for parallel integration tests (execution model decision)
- [Integration test scaffolding](metrics/port_zero.rs)
- [Shared test utilities](common/mod.rs)
- [Scaffolding demo](scaffold.rs)
