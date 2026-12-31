---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - .claude/skills/create-workspace-package/SKILL.md
    - AGENTS.md
    - deny.toml
    - docs/index.md
    - docs/adrs/20260429000000_keep_database_as_aggregate_supertrait.md
    - packages/
---

# Torrust Tracker Package Architecture

- [Package Conventions](#package-conventions)
- [Package Catalog](#package-catalog)
- [Architectural Philosophy](#architectural-philosophy)
- [Design Decisions](#design-decisions)
- [Protocol Implementation Details](#protocol-implementation-details)

```output
packages/
├── axum-health-check-api-server
├── axum-http-server
├── axum-rest-api-server
├── axum-server
├── configuration
├── e2e-tools
├── events
├── http-protocol
├── http-core
├── hung-component-tracker
├── persistence-benchmark
├── primitives
├── rest-api-application
├── rest-api-client
├── rest-api-protocol
├── rest-api-runtime-adapter
├── swarm-coordination-registry
├── test-helpers
├── torrent-repository-benchmarking
├── tracker-client
├── tracker-core
├── udp-protocol
├── udp-connection-id
├── udp-core
└── udp-server
```

```output
console/
└── tracker-client      # Client for interacting with trackers
```

```output
contrib/
└── dev-tools           # Developer tooling (git hooks, container scripts, etc.)
```

## REST API Contract-First Architecture

The REST API uses a **contract-first layered architecture** with four distinct
layers and enforced dependency direction. See
[ADR 20260623200526](adrs/20260623200526_adopt_contract-first_architecture_for_rest_api.md)
for the full architectural decision and alternatives considered.

```mermaid
flowchart TB
    Transport["axum-rest-api-server<br><em>transport</em>"]
    Client["rest-api-client<br><em>client</em>"]
    Application["rest-api-application<br><em>ports / use cases</em>"]
    Adapter["rest-api-runtime-adapter<br><em>port impls</em>"]
    Internals["tracker-core / http-core / udp-connection-id / udp-core / udp-server<br><em>tracker internals</em>"]
    Protocol["rest-api-protocol<br><em>wire contract</em>"]

    Transport -->|calls| Application
    Adapter -->|implements| Application
    Adapter -->|wraps| Internals
    Transport -.->|serializes| Protocol
    Client -.->|deserializes| Protocol
    Application -->|defines| Protocol
```

### Layer responsibilities

| Layer               | Package                    | Responsibility                                                                                               |
| ------------------- | -------------------------- | ------------------------------------------------------------------------------------------------------------ |
| **Protocol**        | `rest-api-protocol`        | Versioned contract DTOs, error schemas, auth semantics. No Axum, no tracker internals.                       |
| **Application**     | `rest-api-application`     | Port traits, use-case services, domain-error mapping. Depends only on protocol.                              |
| **Runtime adapter** | `rest-api-runtime-adapter` | Tracker-specific port implementations, domain→DTO conversions. Only layer that depends on tracker internals. |
| **Transport**       | `axum-rest-api-server`     | HTTP routing, extraction, serialization. Thin — no business logic.                                           |

### Dependency rules

| Edge                                                             | Allowed?    |
| ---------------------------------------------------------------- | ----------- |
| `axum-rest-api-server → rest-api-application`                    | ✅          |
| `axum-rest-api-server → rest-api-protocol`                       | ✅          |
| `rest-api-client → rest-api-protocol`                            | ✅          |
| `rest-api-application → rest-api-protocol`                       | ✅          |
| `rest-api-runtime-adapter → rest-api-application + tracker-core` | ✅          |
| `axum-rest-api-server → tracker-core` (direct)                   | ❌ (target) |

### Long-term vision

The protocol contract package (`rest-api-protocol`) is positioned for potential
extraction into a standalone, tracker-agnostic REST API standard. This would
allow different tracker implementations to adopt the same protocol surface
and interoperate with existing clients. Extraction is deferred until the API
stabilizes.

## Package Design Rule

A package must be highly cohesive, loosely coupled and usable on its own by a third-party project:

- It has one responsibility.
- It depends on the smallest set of workspace packages that it needs.
- It does not depend on the root crate `torrust-tracker`. Tools are the exception.
- Its name and its README make sense outside the tracker.

To add a package, follow the
[`create-workspace-package`](../.claude/skills/create-workspace-package/SKILL.md) skill.

## Package Conventions

| Prefix       | Responsibility                         | Dependencies                                                        |
| ------------ | -------------------------------------- | ------------------------------------------------------------------- |
| `axum-*`     | HTTP server components using Axum      | Axum framework                                                      |
| `*-server`   | Server implementations                 | Corresponding \*-core                                               |
| `*-core`     | Domain logic & business rules          | Protocol implementations                                            |
| `*-protocol` | Wire protocol implementations          | BitTorrent protocol, or the REST API contract (`rest-api-protocol`) |
| `rest-api-*` | REST API layers (contract-first)       | See [REST API architecture](#rest-api-contract-first-architecture)  |
| `udp-*`      | UDP Protocol-specific implementations  | Tracker core                                                        |
| `http-*`     | HTTP Protocol-specific implementations | Tracker core                                                        |

Key Architectural Principles:

1. **Separation of Concerns**: Servers contain only network I/O logic.
2. **Protocol Compliance**: `*-protocol` packages strictly implement BEP specifications.
3. **Extensibility**: Core logic is framework-agnostic for easy protocol additions.

## Layer Boundary Enforcement

Dependencies between layers are enforced programmatically via
[`cargo deny check bans`](https://embarkstudios.github.io/cargo-deny/) — configured in
[`deny.toml`](../deny.toml) at the workspace root.

### Motivation

The layered architecture (servers → core → protocol → domain) prevents
coupling between concerns. Without automated enforcement, a misplaced
dependency (e.g., a core crate importing a server crate) compiles and
passes CI silently. `cargo deny` prohibits these edges at the lockfile
level, catching violations in pre-commit hooks and CI before merge.

### Forbidden edges

| Edge                              | Description                                                    | Current violations                                           |
| --------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------ |
| `core -> server`                  | Core must not depend on delivery-layer packages                | None (historical `rest-api-core` removed in SI-5)            |
| `tracker-core -> core`            | Tracker core must not depend on its protocol-specific wrappers | None                                                         |
| `tracker-core -> protocol`        | Tracker core must not depend on protocol parsing crates        | None                                                         |
| `tracker-core -> server`          | Tracker core must not depend on server crates                  | None                                                         |
| `protocol -> core`                | Protocol crates must not depend on core logic                  | None                                                         |
| `protocol -> tracker-core`        | Protocol crates must not depend on tracker core                | None                                                         |
| `protocol -> server`              | Protocol crates must not depend on server crates               | None                                                         |
| `domain -> server`                | Domain/shared packages must not depend on server crates        | None                                                         |
| `rest-api-server -> tracker-core` | REST API transport must not directly depend on tracker core    | In progress — being replaced by application + adapter layers |

### REST API contract-first forbidden edges

These edges apply to the REST API layers defined in the
[REST API architecture](#rest-api-contract-first-architecture) section and are
additional to the general forbidden edges above.

| Edge                                                 | Description                                        | Current violations |
| ---------------------------------------------------- | -------------------------------------------------- | ------------------ |
| `axum-rest-api-server -> torrust-tracker-core`       | Transport must not depend directly on tracker core | In progress        |
| `axum-rest-api-server -> torrust-tracker-http-core`  | Transport must not depend on http-core             | In progress        |
| `axum-rest-api-server -> torrust-tracker-udp-core`   | Transport must not depend on udp-core              | In progress        |
| `axum-rest-api-server -> torrust-tracker-udp-server` | Transport must not depend on udp-server            | In progress        |
| `rest-api-protocol -> torrust-tracker-core`          | Protocol must not depend on tracker core           | None               |
| `rest-api-protocol -> torrust-tracker-udp-core`      | Protocol must not depend on udp-core               | None               |
| `rest-api-protocol -> torrust-tracker-http-core`     | Protocol must not depend on http-core              | None               |
| `rest-api-application -> torrust-tracker-core`       | Application must not depend on tracker core        | None               |
| `rest-api-application -> torrust-tracker-udp-core`   | Application must not depend on udp-core            | None               |

### How it works

`cargo deny` uses a **bans with wrappers** mechanism. For each server-layer
or protocol crate that should be restricted, `deny.toml` lists:

- The **banned crate** (the server/protocol package).
- A **wrappers list** — the set of packages that are legitimately allowed
  to depend on that crate directly. Any direct dependency outside this
  list, and any transitive dependency from a non-server package, is rejected.

For example, `torrust-tracker-udp-server` can only be depended on by:

- `torrust-tracker` (root binary)
- `torrust-tracker-axum-rest-api-server`
- `torrust-tracker-axum-health-check-api-server`
- `torrust-tracker-rest-api-runtime-adapter`

A core package like `torrust-tracker-http-core` adding `udp-server` as a
dependency would be immediately rejected by `cargo deny check bans`.

### Known exceptions

None. The `rest-api-core` package was removed in SI-5 after its last consumer
(`axum-rest-api-server`) was migrated to use the `rest-api-runtime-adapter`
container. See issue [#1943][1943].

[1943]: https://github.com/torrust/torrust-tracker/issues/1943

### Maintenance

When adding a new dependency to a workspace package, run:

```sh
cargo deny check bans
```

If it fails, either:

1. The new dependency is on a restricted crate — check whether your
   package belongs in that crate's wrappers list.
2. The dependency is legitimate — add your package to the appropriate
   wrapper entry in `deny.toml`.

Adding a package to a wrapper list should be a deliberate architectural
decision, reviewed with the same care as any layer-crossing dependency.
See `deny.toml` for the complete configuration.

## Design Decisions

- Persistence trait boundaries and the aggregate supertrait choice:
  [docs/adrs/20260429000000_keep_database_as_aggregate_supertrait.md](adrs/20260429000000_keep_database_as_aggregate_supertrait.md)

## Package Catalog

This catalog is the canonical list of workspace packages. The workspace members are the root crate
`torrust-tracker`, the packages under `packages/` (table below), the console tool under `console/`
and the developer tools under `contrib/dev-tools/` (sections further down). The authoritative,
always-current list is `cargo metadata --no-deps --format-version 1`. Packages are versioned
independently (see
[ADR 20260629000000](adrs/20260629000000_adopt_independent_package_versioning.md)); each package's
`Cargo.toml` holds its version. Rows marked _(unpublished)_ set `publish = false`. The table groups
the `packages/` members by architectural role.

| Package | Crate Name | Description | Key Responsibilities |
| ------- | ---------- | ----------- | -------------------- |
| **Servers** (`axum-*`, `udp-server`) | |  |  |
| `axum-server` | `torrust-tracker-axum-server` | Base Axum HTTP server infrastructure | HTTP server lifecycle management |
| `axum-http-server` | `torrust-tracker-axum-http-server` | BitTorrent HTTP tracker (BEP 3/23) | Handle announce/scrape requests |
| `axum-rest-api-server` | `torrust-tracker-axum-rest-api-server` | Management REST API (transport) | HTTP routing, request extraction, response serialization, middleware |
| `axum-health-check-api-server` | `torrust-tracker-axum-health-check-api-server` | Health monitoring endpoint | System health reporting |
| `udp-server` | `torrust-tracker-udp-server` | BitTorrent UDP tracker (BEP 15) | Receive UDP datagrams, dispatch to `udp-core`, send responses |
| **REST API** | | Contract-first layers | See [REST API architecture](#rest-api-contract-first-architecture) |
| `rest-api-protocol` | `torrust-tracker-rest-api-protocol` | REST API protocol contract | Versioned DTOs, error schemas, auth semantics |
| `rest-api-application` | `torrust-tracker-rest-api-application` | REST API application | Port traits, use-case services, domain-error mapping |
| `rest-api-runtime-adapter` | `torrust-tracker-rest-api-runtime-adapter` | REST API runtime adapter | Tracker-specific port implementations, domain→DTO conversions |
| **Core Components** | |  |  |
| `http-core` | `torrust-tracker-http-core` | HTTP-specific implementation | Request validation, Response formatting |
| `udp-core` | `torrust-tracker-udp-core` | UDP-specific implementation | Connectionless request handling |
| `tracker-core` | `torrust-tracker-core` | Central tracker logic | Peer management |
| **Protocols** | |  |  |
| `http-protocol` | `torrust-tracker-http-protocol` | HTTP tracker protocol (BEP 3/23) | Announce/scrape request parsing |
| `udp-protocol` | `torrust-tracker-udp-protocol` | UDP tracker protocol (BEP 15) | UDP message framing/parsing |
| **Domain** | |  |  |
| `swarm-coordination-registry` | `torrust-tracker-swarm-coordination-registry` | Peer swarm registry | Torrent/peer coordination |
| `configuration` | `torrust-tracker-configuration` | Runtime configuration | Config file parsing, Environment variables |
| `udp-connection-id` | `torrust-tracker-udp-connection-id` | UDP connection IDs | Bind IDs to endpoints for a minimum lifetime |
| `primitives` | `torrust-tracker-primitives` | Domain-specific types | PeerId, Peer, SwarmMetadata |
| `events` | `torrust-tracker-events` | Async event bus | Inter-package communication |
| **Utilities** | |  |  |
| `test-helpers` | `torrust-tracker-test-helpers` | Testing utilities | Test configurations, logging, random data |
| **Client Tools** | |  |  |
| `tracker-client` (`packages/`) | `torrust-tracker-client-lib` | Tracker client library | Generic tracker client library |
| `rest-api-client` | `torrust-tracker-rest-api-client` | API client library | REST API integration |
| **Benchmarking and developer tools** | |  |  |
| `torrent-repository-benchmarking` | `torrust-tracker-torrent-repository-benchmarking` | Torrent storage benchmarks _(unpublished)_ | Criterion benchmarks |
| `persistence-benchmark` | `torrust-tracker-persistence-benchmark` | Persistence layer benchmarks _(unpublished)_ | SQLite/MySQL/PostgreSQL benchmarks |
| `e2e-tools` | `torrust-tracker-e2e-tools` | E2E runners and profiling _(unpublished)_ | `e2e_tests_runner`, `qbittorrent_e2e_runner`, `profiling` binaries |
| `hung-component-tracker` | `torrust-tracker-hung-component-tracker` | Shutdown deadline abort test _(unpublished)_ | `hung-component-tracker` test binary and its integration test |

### Extracted Packages

Packages that have been extracted to their own standalone repositories.

| Package          | Standalone Repository                                                               | Crate Name               | Description                                                      |
| ---------------- | ----------------------------------------------------------------------------------- | ------------------------ | ---------------------------------------------------------------- |
| `clock`          | [torrust/torrust-clock](https://github.com/torrust/torrust-clock)                   | `torrust-clock`          | Deterministic clock abstraction                                  |
| `metrics`        | [torrust/torrust-metrics](https://github.com/torrust/torrust-metrics)               | `torrust-metrics`        | Prometheus-compatible metrics: counters, gauges, labels, samples |
| `net-primitives` | [torrust/torrust-net-primitives](https://github.com/torrust/torrust-net-primitives) | `torrust-net-primitives` | Generic networking primitive types (ServiceBinding, Protocol)    |
| `server-lib`     | [torrust/torrust-server-lib](https://github.com/torrust/torrust-server-lib)         | `torrust-server-lib`     | Shared server library utilities                                  |

### Console tools

Under `console/`.

| Tool             | Crate Name               | Description                                                                    |
| ---------------- | ------------------------ | ------------------------------------------------------------------------------ |
| `tracker-client` | `torrust-tracker-client` | Console clients for trackers (`tracker_client`) |

### Workspace developer tools

Under `contrib/dev-tools/`, all _(unpublished)_.

| Tool                                  | Crate Name                     | Description                                                |
| ------------------------------------- | ------------------------------ | ---------------------------------------------------------- |
| `analysis/workspace-coupling`         | `workspace-coupling`           | Generates the workspace coupling report                    |
| `checks/agent-reply-validator`        | `agent-reply-validator`        | Agent reply files: validator, schema and stop hook         |
| `checks/agent-review-report-contract` | `agent-review-report-contract` | Validates agent-review report documentation contracts      |
| `checks/ci-gate`                      | `ci-gate`                      | Decides which CI job groups a pull request needs           |
| `checks/clippy-allow-reasons`         | `clippy-allow-reasons`         | Validates documented Clippy allow attributes               |
| `checks/frontmatter-validator`        | `frontmatter-validator`        | Validates Markdown frontmatter                             |
| `checks/package-coverage-check`       | `package-coverage-check`       | Checks changed workspace packages for coverage regressions |
| `checks/shipped-features-check`       | `shipped-features-check`       | Fails if a `testing` feature reaches a shipped binary      |
| `checks/source-location-check`        | `source-location-check`        | Fails if non-test code records a source location           |
| `github/github-review-threads`        | `github-review-threads`        | Fetches pull-request review threads through the GitHub CLI |

### Skill-owned tools

A crate inside the skill folder that uses it, _(unpublished)_.

| Tool                                                      | Crate Name           | Description                                                      |
| --------------------------------------------------------- | -------------------- | ---------------------------------------------------------------- |
| `.claude/skills/wait-for-pr-review/tool`   | `wait-for-pr-review` | Blocks until a PR reviewer event happens, through the GitHub CLI |

### Community contributions

Under `contrib/`.

| Crate | Description                                                                                            |
| ----- | ------------------------------------------------------------------------------------------------------ |
| —     | None (bencode migrated to [torrust/torrust-bittorrent](https://github.com/torrust/torrust-bittorrent)) |

## Protocol Implementation Details

### HTTP Tracker (BEP 3/23)

- `http-protocol` implements:
  - URL parameter parsing
  - Response bencoding
  - Error code mapping
  - Compact peer formatting

### UDP Tracker (BEP 15)

- `udp-protocol` handles:
  - Connection ID management
  - Message framing (32-bit big-endian)
  - Transaction ID tracking
  - Error response codes

## Architectural Philosophy

1. **Testability**: Core packages have minimal dependencies for easy unit testing
2. **Observability**: Health checks and metrics built into server packages
3. **Modularity**: Protocol implementations decoupled from transport layers
4. **Extensibility**: New protocols can be added without modifying core logic

![Torrust Tracker Architecture Diagram](./media/packages/torrust-tracker-layers-with-packages.png)

> Diagram shows clean separation between network I/O (servers), protocol handling, and core tracker logic
