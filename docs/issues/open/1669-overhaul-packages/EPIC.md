---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 1669
spec-path: docs/issues/open/1669-overhaul-packages/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-11-21 13:27"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/packages.md
    - docs/issues/open/1669-overhaul-packages
    - docs/issues/closed/1835-1669-14-decouple-http-protocol-from-tracker-primitives/ISSUE.md
    - docs/issues/closed/1889-1669-21-migrate-from-bittorrent-primitives-to-torrust-info-hash/ISSUE.md
    - docs/issues/closed/1926-1669-si-32-define-package-versioning-strategy/ISSUE.md
    - docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md
    - docs/adrs/20260629000000_adopt_independent_package_versioning.md
    - docs/adrs/20261005145329_return_result_only_for_concretely_fallible_public_apis.md
    - docs/adrs/index.md
    - docs/issues/open/1669-overhaul-packages/DECISIONS.md
    - AGENTS.md
    - packages/AGENTS.md
    - docs/media/packages/dependencies-workspace-packages.md
---

# EPIC #1669 - Overhaul: Packages

## Goal

Progressively simplify and clarify the Cargo workspace package structure through a series
of small, focused improvements. The starting point is identifying and extracting packages
that are clearly generic and reusable outside the tracker — doing so reduces complexity for
the remaining packages and makes it easier to see what to do next. This EPIC is intentionally
open-ended: it is re-evaluated whenever packages are added, split, or grown substantially.

## Why This Is Needed

The package structure grew organically over multiple refactoring cycles. As a result, several
concerns are mixed together:

- **Documentation quality is uneven**: package READMEs vary significantly in depth and
  accuracy; some are stubs.
- **Boundary clarity is uncertain**: it is not always obvious whether packages are
  appropriately cohesive, or whether coupling is intentional.
- **Some packages are clearly generic and reusable**: `bencode`, `clock`, `metrics`,
  `located-error`, `net-primitives`, and several utility crates have no tracker-specific
  logic and would be more useful to the wider community as standalone crates in their own
  repositories. Keeping them here adds noise to the workspace and makes their independent
  evolution harder. Protocol packages (`udp-protocol`, `http-protocol`) also have high
  reuse potential but are intentionally kept in the tracker workspace — see the naming
  and ownership policy in the Decision Log (DEC-14).
- **Versioning policy is now explicit**: ADR [20260629000000](../../../adrs/20260629000000_adopt_independent_package_versioning.md)
  establishes independent versioning for all workspace packages. See also issue
  [#1926](https://github.com/torrust/torrust-tracker/issues/1926).
- **Only 6 of originally 27 packages were published on crates.io** (as of May 2026);
  the remaining 21 packages were unpublished, in particular every `bittorrent-*` crate.
  As of October 2026, 5 more packages have been published from standalone repositories
  (`torrust-clock`, `torrust-located-error`, `torrust-metrics`, `torrust-net-primitives`,
  `torrust-server-lib`). See the Package Inventory observation for the current published list
  and versions. Publishing them in-workspace
  conflicted with giving them independent versions; extraction resolved this tension.
  ADR [20260629000000](../../../adrs/20260629000000_adopt_independent_package_versioning.md) now
  formalises independent versioning for all remaining workspace packages.

The approach is not all-or-nothing. Each small extraction or structural improvement is a
self-contained win. Re-evaluation happens naturally after each change, or when the package
landscape shifts (new packages, splits, significant growth).

## Package Inventory

The workspace currently contains **25 tracker packages** (24 `torrust-tracker-*` crates plus the root
`torrust-tracker` crate). Internal developer tools under `contrib/dev-tools/` that are workspace
members with `publish = false` are not listed.
"Latest on crates.io" is the newest version published under that crate name (verified October 2026).

Packages that have been extracted to standalone repositories are listed as `(extracted)`.

### `torrust-` prefix (non-`torrust-tracker-`)

| Latest on crates.io    | Crate Name               | Folder      |
| ---------------------- | ------------------------ | ----------- |
| 3.0.0                  | `torrust-clock`          | (extracted) |
| 3.0.0                  | `torrust-located-error`  | (extracted) |
| 0.1.0                  | `torrust-metrics`        | (extracted) |
| 0.1.0                  | `torrust-net-primitives` | (extracted) |
| 0.3.0                  | `torrust-server-lib`     | (extracted) |

### `torrust-tracker-` prefix

| Latest on crates.io    | Crate Name                                        | Folder                            |
| ---------------------- | ------------------------------------------------- | --------------------------------- |
| 3.0.0                  | `torrust-tracker`                                 | (workspace root)                  |
| Not published          | `torrust-tracker-axum-health-check-api-server`    | `axum-health-check-api-server`    |
| Not published          | `torrust-tracker-axum-http-server`                | `axum-http-server`                |
| Not published          | `torrust-tracker-axum-rest-api-server`            | `axum-rest-api-server`            |
| Not published          | `torrust-tracker-axum-server`                     | `axum-server`                     |
| Not published          | `torrust-tracker-client`                          | `console/tracker-client`          |
| 3.0.0                  | `torrust-tracker-configuration`                   | `configuration`                   |
| Not published          | `torrust-tracker-e2e-tools`                       | `e2e-tools`                       |
| Not published          | `torrust-tracker-events`                          | `events`                          |
| Not published          | `torrust-tracker-http-core`                       | `http-core`                       |
| Not published          | `torrust-tracker-http-protocol`                   | `http-protocol`                   |
| Not published          | `torrust-tracker-persistence-benchmark`           | `persistence-benchmark`           |
| 3.0.0                  | `torrust-tracker-primitives`                      | `primitives`                      |
| Not published          | `torrust-tracker-rest-api-application`            | `rest-api-application`            |
| Not published          | `torrust-tracker-rest-api-client`                 | `rest-api-client`                 |
| Not published          | `torrust-tracker-rest-api-protocol`               | `rest-api-protocol`               |
| Not published          | `torrust-tracker-rest-api-runtime-adapter`        | `rest-api-runtime-adapter`        |
| Not published          | `torrust-tracker-swarm-coordination-registry`     | `swarm-coordination-registry`     |
| 3.0.0                  | `torrust-tracker-test-helpers`                    | `test-helpers`                    |
| Not published          | `torrust-tracker-core`                            | `tracker-core`                    |
| Not published          | `torrust-tracker-client-lib`                      | `tracker-client`                  |
| Not published          | `torrust-tracker-torrent-repository-benchmarking` | `torrent-repository-benchmarking` |
| Not published          | `torrust-tracker-udp-core`                        | `udp-core`                        |
| Not published          | `torrust-tracker-udp-protocol`                    | `udp-protocol`                    |
| Not published          | `torrust-tracker-udp-server`                      | `udp-server`                      |

**Observation**: 12 current-name packages across the organisation (including extracted, excluding the superseded `bittorrent-primitives` 0.3.0) are published on crates.io: `torrust-bencode` 3.0.0, `torrust-clock` 3.0.0, `torrust-info-hash` 0.2.0, `torrust-located-error` 3.0.0, `torrust-metrics` 0.1.0, `torrust-net-primitives` 0.1.0, `torrust-peer-id` 0.1.0, `torrust-server-lib` 0.3.0, `torrust-tracker` 3.0.0, `torrust-tracker-configuration` 3.0.0, `torrust-tracker-primitives` 3.0.0, and `torrust-tracker-test-helpers` 3.0.0. Of those still in this workspace, 4 are published (including the root `torrust-tracker` crate). Every `torrust-tracker-axum-*` crate is
unpublished. This confirms issue #1659's note that "many new crates have not been published
yet after we refactored the packages."

The REST API packages were restructured outside this EPIC by
[#1938](https://github.com/torrust/torrust-tracker/issues/1938) (contract-first migration):
`torrust-tracker-rest-api-core` was removed in SI-5
([#1943](https://github.com/torrust/torrust-tracker/issues/1943)) and replaced by
`rest-api-protocol`, `rest-api-application`, and `rest-api-runtime-adapter`.

### External repositories in scope

This EPIC covers coordination with the following external repositories. Packages extracted
from this workspace may land in one of these rather than in a brand-new standalone repository.

#### `torrust/torrust-bittorrent` — <https://github.com/torrust/torrust-bittorrent>

A Cargo workspace for BitTorrent protocol implementations (forked from
[bip-rs](https://github.com/GGist/bip-rs), maintained by the Torrust organisation). It has
been restructured with `torrust-` prefixed crate names. Packages migrated from
`torrust/torrust-tracker` have been published on crates.io.

**Packages** (verified June 2026; crates.io versions verified October 2026):

| Latest on crates.io    | Crate Name          | Folder               | Internal workspace deps                                                 | Description                                                             |
| ---------------------- | ------------------- | -------------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| 3.0.0                  | `torrust-bencode`   | `packages/bencode`   | —                                                                       | Efficient decoding and encoding for bencode                             |
| Not published          | `torrust-dht`       | `packages/dht`       | `torrust-bencode`, `torrust-handshake`, `torrust-util`                  | Bittorrent Mainline DHT implementation                                  |
| Not published          | `torrust-disk`      | `packages/disk`      | `torrust-metainfo`, `torrust-util`                                      | Torrent piece filesystem interface                                      |
| Not published          | `torrust-handshake` | `packages/handshake` | `torrust-util`                                                          | BitTorrent handshake trait and implementation                           |
| 0.2.0                  | `torrust-info-hash` | `packages/info-hash` | —                                                                       | BitTorrent InfoHash v1 type (migrated from tracker SI-21)               |
| Not published          | `torrust-magnet`    | `packages/magnet`    | `torrust-util`                                                          | Parsing and constructing magnet links                                   |
| Not published          | `torrust-metainfo`  | `packages/metainfo`  | `torrust-bencode`, `torrust-util`                                       | Parsing and building `.torrent` metainfo files                          |
| Not published          | `torrust-peer`      | `packages/peer`      | `torrust-bencode`, `torrust-handshake`, `torrust-util`                  | Peer wire protocol communication                                        |
| 0.1.0                  | `torrust-peer-id`   | `packages/peer-id`   | —                                                                       | Peer ID parsing and client identification (migrated from tracker SI-19) |
| Not published          | `torrust-select`    | `packages/select`    | `torrust-handshake`, `torrust-metainfo`, `torrust-peer`, `torrust-util` | Piece selection algorithm                                               |
| Not published          | `torrust-util`      | `packages/util`      | —                                                                       | Shared utilities used across packages                                   |

**Observation**: the workspace has been restructured with `torrust-` prefixed crate names.
Of the 11 packages, 3 have been published on crates.io (`torrust-bencode` 3.0.0,
`torrust-peer-id` 0.1.0, `torrust-info-hash` 0.2.0). The remaining 8 packages
(`torrust-dht`, `torrust-disk`, `torrust-handshake`, `torrust-magnet`, `torrust-metainfo`,
`torrust-peer`, `torrust-select`, `torrust-util`) are not yet published.

**Role in this EPIC**: already received 3 packages migrated from `torrust/torrust-tracker`:
`torrust-bencode` (SI-16), `torrust-peer-id` (SI-19), and `torrust-info-hash` (SI-21).
The protocol and tracker-core crates remain in `torrust/torrust-tracker` for now;
the move will be reconsidered after dependency cleanup.

#### `torrust/bittorrent-primitives` — <https://github.com/torrust/bittorrent-primitives>

A single-package repository containing one crate (`bittorrent-primitives` v0.3.0) whose
sole public type is `InfoHash`. Originally created as the home for foundational BitTorrent
primitive types, it has not grown beyond that single type.

**Packages** (verified June 2026):

| Latest on crates.io    | Crate Name              | Description                                                |
| ---------------------- | ----------------------- | ---------------------------------------------------------- |
| 0.3.0                  | `bittorrent-primitives` | Core BitTorrent primitive types; currently only `InfoHash` |

**Role in this EPIC**: superseded. `InfoHash` was migrated to `torrust-info-hash` in
`torrust/torrust-bittorrent` (SI-21, #1889), and the tracker workspace no longer depends on
`bittorrent-primitives`. The `torrust/bittorrent-primitives` repository is archived.

## Desired Package State

This section captures the target package structure as decisions are made. It is updated
progressively — it does **not** represent a complete end-state plan, only the changes that
have been agreed so far.

This section is about the **final state only**. The current state already lives in
`Package Inventory`, so the tables here do not repeat current crate names unless that is
needed to explain a move or rename. Instead, each row focuses on the final crate name and
the change that leads to it.

Packages are grouped by destination: those remaining in this workspace, those migrating to
[`torrust/torrust-bittorrent`](https://github.com/torrust/torrust-bittorrent), and those
moving to their own standalone repository.

### `torrust/torrust-tracker` workspace

These packages will remain in the `torrust-tracker` workspace long-term.

| Latest on crates.io    | Crate Name                                        | Folder                            | Old crate name                     | Old folder name                |
| ---------------------- | ------------------------------------------------- | --------------------------------- | ---------------------------------- | ------------------------------ |
| 3.0.0                  | `torrust-tracker`                                 | (workspace root)                  | —                                  | —                              |
| Not published          | `torrust-tracker-axum-health-check-api-server`    | `axum-health-check-api-server`    | —                                  | —                              |
| Not published          | `torrust-tracker-axum-http-server`                | `axum-http-server`                | —                                  | `axum-http-tracker-server`     |
| Not published          | `torrust-tracker-axum-rest-api-server`            | `axum-rest-api-server`            | —                                  | `axum-rest-tracker-api-server` |
| Not published          | `torrust-tracker-axum-server`                     | `axum-server`                     | —                                  | —                              |
| 3.0.0                  | `torrust-tracker-configuration`                   | `configuration`                   | —                                  | —                              |
| Not published          | `torrust-tracker-e2e-tools`                       | `e2e-tools`                       | —                                  | —                              |
| Not published          | `torrust-tracker-events`                          | `events`                          | —                                  | —                              |
| Not published          | `torrust-tracker-http-core`                       | `http-core`                       | `bittorrent-http-core`             | —                              |
| Not published          | `torrust-tracker-persistence-benchmark`           | `persistence-benchmark`           | —                                  | —                              |
| 3.0.0                  | `torrust-tracker-primitives`[^fu1]                | `primitives`                      | —                                  | —                              |
| Not published          | `torrust-tracker-rest-api-application`            | `rest-api-application`            | —                                  | —                              |
| Not published          | `torrust-tracker-rest-api-client`                 | `rest-api-client`                 | —                                  | `rest-tracker-api-client`      |
| Not published          | `torrust-tracker-rest-api-protocol`               | `rest-api-protocol`               | —                                  | —                              |
| Not published          | `torrust-tracker-rest-api-runtime-adapter`        | `rest-api-runtime-adapter`        | —                                  | —                              |
| Not published          | `torrust-tracker-swarm-coordination-registry`     | `swarm-coordination-registry`     | —                                  | —                              |
| 3.0.0                  | `torrust-tracker-test-helpers`                    | `test-helpers`                    | —                                  | —                              |
| Not published          | `torrust-tracker-core`                            | `tracker-core`                    | `bittorrent-tracker-core`          | —                              |
| Not published          | `torrust-tracker-torrent-repository-benchmarking` | `torrent-repository-benchmarking` | —                                  | —                              |
| Not published          | `torrust-tracker-client-lib`                      | `tracker-client`                  | `bittorrent-tracker-client`        | —                              |
| Not published          | `torrust-tracker-udp-protocol`                    | `udp-protocol`                    | `bittorrent-udp-tracker-protocol`  | —                              |
| Not published          | `torrust-tracker-http-protocol`                   | `http-protocol`                   | `bittorrent-http-tracker-protocol` | —                              |
| Not published          | `torrust-tracker-udp-core`                        | `udp-core`                        | `bittorrent-udp-core`              | —                              |
| Not published          | `torrust-tracker-udp-server`                      | `udp-server`                      | —                                  | `udp-tracker-server`           |

> **Note on `torrust-tracker-axum-server`**: This package is classified as `torrust-tracker-` because `tls.rs` imports `v3_0_0::tls::TlsConfig` from `torrust-tracker-configuration` and `LocatedError`/`DynError` from `torrust-located-error` (renamed in SI-10, #1823). [#1860](https://github.com/torrust/torrust-tracker/issues/1860) evaluated moving `TslConfig` out of configuration and decided to keep it there, so the package stays tracker-scoped (see [DECISIONS.md](./DECISIONS.md) DEC-08). A generic `torrust-axum-server` can be reconsidered if another Torrust project needs it. A near-identical module already exists in [torrust-index](https://github.com/torrust/torrust-index/blob/develop/src/web/api/server/custom_axum.rs).

[^fu1]: FU-1 (#1859): `TrackerPolicy`, `TORRENT_PEERS_LIMIT`, and `PrivateMode` were moved here from `torrust-tracker-configuration` (completed in #1859, PR #1865). See [DECISIONS.md](./DECISIONS.md) DEC-07. `TORRENT_PEERS_LIMIT` was later replaced by `AnnouncePolicy::max_peers_per_announce` (#1864, DEC-10).

### `torrust/torrust-bittorrent` workspace

All packages now live in this workspace as `torrust-` prefixed crates. The SI-16 (bencode),
SI-19 (peer-id), and SI-21 (info-hash) migrations are complete and the incoming packages
have been merged into the existing set.

| Package status | Final crate name    | Folder               | Source / change             | Notes |
| -------------- | ------------------- | -------------------- | --------------------------- | ----- |
| Existing       | `torrust-bencode`   | `packages/bencode`   | Rename in destination       | [1]   |
| Existing       | `torrust-dht`       | `packages/dht`       | Rename in destination       |       |
| Existing       | `torrust-disk`      | `packages/disk`      | Rename in destination       |       |
| Existing       | `torrust-handshake` | `packages/handshake` | Rename in destination       |       |
| Existing       | `torrust-info-hash` | `packages/info-hash` | Migrated from tracker SI-21 | [4]   |
| Existing       | `torrust-magnet`    | `packages/magnet`    | Rename in destination       |       |
| Existing       | `torrust-metainfo`  | `packages/metainfo`  | Rename in destination       |       |
| Existing       | `torrust-peer`      | `packages/peer`      | Rename in destination       |       |
| Existing       | `torrust-peer-id`   | `packages/peer-id`   | Migrated from tracker SI-19 | [3]   |
| Existing       | `torrust-select`    | `packages/select`    | Rename in destination       |       |
| Existing       | `torrust-util`      | `packages/util`      | Rename in destination       | [2]   |

Notes:

1. Renamed from original `bencode` and replaced by the newer `contrib/bencode` code from tracker via SI-16 (#1881). Published on crates.io as `torrust-bencode` 3.0.0.
2. May be inlined into consumers rather than published independently.
3. Migrated from `packages/peer-id` in the tracker workspace via SI-19 (#1884). Published on crates.io as `torrust-peer-id` 0.1.0.
4. Migrated from `bittorrent-primitives` v0.2.0 via SI-21 (#1889). Published on crates.io as `torrust-info-hash` 0.2.0. The old `torrust/bittorrent-primitives` repository is archived.

The following crates remain in `torrust/torrust-tracker` (and are expected to stay):

- `torrust-tracker-udp-protocol`
- `torrust-tracker-http-protocol`
- `torrust-tracker-core`
- `torrust-tracker-udp-core`
- `torrust-tracker-http-core`

These packages are **owned by the tracker workspace** per the naming and ownership
policy (DEC-14). They are not planned for migration to `torrust/torrust-bittorrent`
even though some (particularly the protocol crates) have high reuse potential.
The parent repository groups packages by concern and ownership, not by estimated
reusability.

> **Naming policy**: all Torrust organisation packages use the `torrust-` prefix. The
> `bittorrent-` prefix is not used; it is redundant since most code in this organisation
> relates to BitTorrent. Tracker-owned packages use the `torrust-tracker-` prefix.
> Organisation-level shared crates use `torrust-` alone. Package location in a repository
> is determined by grouping by concern (ownership of the workspace), not by estimated
> reusability. See DEC-14 in the Decision Log for the full rationale.

### Packages moving to standalone repositories

These packages are extracted to their own repositories under the Torrust organisation.

| Final crate name         | Extracted from                  | Blocked by                                    | Notes                                                                                                                                                          |
| ------------------------ | ------------------------------- | --------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `torrust-clock`          | `torrust-tracker-clock`         | SI-02 + SI-09 (rename first)                  | **DONE** — published v3.0.0; standalone repo at [torrust/torrust-clock](https://github.com/torrust/torrust-clock); all 11 consumers migrated                   |
| `torrust-located-error`  | `torrust-tracker-located-error` | SI-10 (rename first)                          | **DONE** — published v3.0.0; standalone repo at [torrust/torrust-located-error](https://github.com/torrust/torrust-located-error); all 5 consumers migrated    |
| `torrust-metrics`        | `torrust-tracker-metrics`       | SI-08 (rename first)                          | **DONE** — published v0.1.0; all 7 consumers migrated                                                                                                          |
| `torrust-net-primitives` | `torrust-net-primitives`        | Extraction issue TBD (SI-20)                  | **DONE** — published v0.1.0; standalone repo at [torrust/torrust-net-primitives](https://github.com/torrust/torrust-net-primitives); all 10 consumers migrated |
| `torrust-server-lib`     | `torrust-server-lib`            | None                                          | **DONE** — published v0.1.0; standalone repo at [torrust/torrust-server-lib](https://github.com/torrust/torrust-server-lib); all 6 consumers migrated          |
| `torrust-tracker-client` | `console/tracker-client`        | Publication of protocol crates and client lib | **BLOCKED** — [#2594](https://github.com/torrust/torrust-tracker/issues/2594), blocked by #2583; standalone CLI tool; LGPL-3.0; target repo `torrust/torrust-tracker-client` |

### Torrust Dependency Lists (Direct, Non-dev)

This section lists direct crate dependencies that have a `torrust*` prefix.

#### `torrust/torrust-tracker` workspace

Verified with `cargo metadata --no-deps` on 2026-10-05. The root `torrust-tracker` crate is omitted.

- `torrust-tracker-axum-health-check-api-server`
  - `torrust-net-primitives`
  - `torrust-server-lib`
  - `torrust-tracker-axum-server`
  - `torrust-tracker-configuration`
  - `torrust-tracker-primitives`
- `torrust-tracker-axum-http-server`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-net-primitives`
  - `torrust-server-lib`
  - `torrust-tracker-axum-server`
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-http-core`
  - `torrust-tracker-http-protocol`
  - `torrust-tracker-primitives`
  - `torrust-tracker-swarm-coordination-registry`
- `torrust-tracker-axum-rest-api-server`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-metrics`
  - `torrust-net-primitives`
  - `torrust-server-lib`
  - `torrust-tracker-axum-server`
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-http-core`
  - `torrust-tracker-primitives`
  - `torrust-tracker-rest-api-application`
  - `torrust-tracker-rest-api-client`
  - `torrust-tracker-rest-api-protocol`
  - `torrust-tracker-rest-api-runtime-adapter`
  - `torrust-tracker-swarm-coordination-registry`
  - `torrust-tracker-udp-core`
  - `torrust-tracker-udp-server`
- `torrust-tracker-axum-server`
  - `torrust-located-error`
  - `torrust-server-lib`
  - `torrust-tracker-configuration`
- `torrust-tracker-configuration`
  - `torrust-located-error`
  - `torrust-tracker-primitives`
- `torrust-tracker-e2e-tools`
  - `torrust-tracker`
- `torrust-tracker-events`
  - None
- `torrust-tracker-http-core`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-metrics`
  - `torrust-net-primitives`
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-events`
  - `torrust-tracker-http-protocol`
  - `torrust-tracker-primitives`
  - `torrust-tracker-swarm-coordination-registry`
- `torrust-tracker-http-protocol`
  - `torrust-bencode`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-located-error`
  - `torrust-peer-id`
- `torrust-tracker-persistence-benchmark`
  - `torrust-info-hash`
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-primitives`
- `torrust-tracker-primitives`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-net-primitives`
  - `torrust-peer-id`
- `torrust-tracker-rest-api-application`
  - `torrust-info-hash`
  - `torrust-tracker-primitives`
  - `torrust-tracker-rest-api-protocol`
- `torrust-tracker-rest-api-client`
  - `torrust-tracker-rest-api-protocol`
- `torrust-tracker-rest-api-protocol`
  - `torrust-metrics`
- `torrust-tracker-rest-api-runtime-adapter`
  - `torrust-info-hash`
  - `torrust-metrics`
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-http-core`
  - `torrust-tracker-primitives`
  - `torrust-tracker-rest-api-application`
  - `torrust-tracker-rest-api-protocol`
  - `torrust-tracker-swarm-coordination-registry`
  - `torrust-tracker-udp-core`
  - `torrust-tracker-udp-server`
- `torrust-tracker-swarm-coordination-registry`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-metrics`
  - `torrust-tracker-events`
  - `torrust-tracker-primitives`
- `torrust-tracker-core`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-located-error`
  - `torrust-metrics`
  - `torrust-tracker-configuration`
  - `torrust-tracker-events`
  - `torrust-tracker-primitives`
  - `torrust-tracker-swarm-coordination-registry`
- `torrust-tracker-test-helpers`
  - `torrust-info-hash`
  - `torrust-peer-id`
  - `torrust-tracker-client-lib`
  - `torrust-tracker-configuration`
  - `torrust-tracker-http-protocol`
  - `torrust-tracker-primitives`
  - `torrust-tracker-udp-protocol`
- `torrust-tracker-torrent-repository-benchmarking`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-tracker-primitives`
- `torrust-tracker-client-lib` (`packages/tracker-client`)
  - `torrust-located-error`
  - `torrust-net-primitives`
  - `torrust-peer-id`
  - `torrust-tracker-http-protocol`
  - `torrust-tracker-udp-protocol`
- `torrust-tracker-client` (`console/tracker-client`)
  - `torrust-info-hash`
  - `torrust-peer-id`
  - `torrust-tracker-client-lib` (renamed to `torrust-tracker-client` in `Cargo.toml`)
  - `torrust-tracker-http-protocol`
  - `torrust-tracker-udp-protocol`
- `torrust-tracker-udp-protocol`
  - `torrust-peer-id`
- `torrust-tracker-udp-core`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-metrics`
  - `torrust-net-primitives`
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-events`
  - `torrust-tracker-primitives`
  - `torrust-tracker-swarm-coordination-registry`
  - `torrust-tracker-udp-protocol`
- `torrust-tracker-udp-server`
  - `torrust-clock`
  - `torrust-info-hash`
  - `torrust-metrics`
  - `torrust-net-primitives`
  - `torrust-peer-id`
  - `torrust-server-lib`
  - `torrust-tracker-client-lib` (renamed to `torrust-tracker-client` in `Cargo.toml`)
  - `torrust-tracker-configuration`
  - `torrust-tracker-core`
  - `torrust-tracker-events`
  - `torrust-tracker-primitives`
  - `torrust-tracker-swarm-coordination-registry`
  - `torrust-tracker-udp-core`
  - `torrust-tracker-udp-protocol`

#### `torrust/torrust-bittorrent` workspace

- `torrust-bencode`
  - None
- `torrust-dht`
  - `torrust-bencode`
  - `torrust-handshake`
  - `torrust-util`
- `torrust-disk`
  - `torrust-metainfo`
  - `torrust-util`
- `torrust-handshake`
  - `torrust-util`
- `torrust-magnet`
  - `torrust-util`
- `torrust-metainfo`
  - `torrust-bencode`
  - `torrust-util`
- `torrust-peer`
  - `torrust-bencode`
  - `torrust-handshake`
  - `torrust-util`
- `torrust-select`
  - `torrust-handshake`
  - `torrust-metainfo`
  - `torrust-peer`
  - `torrust-util`
- `torrust-util`
  - None
- `torrust-peer-id`
  - None
- `torrust-info-hash`
  - None

#### Standalone repositories

- `torrust-clock`
  - None
- `torrust-located-error`
  - None
- `torrust-metrics`
  - `torrust-clock`
- `torrust-net-primitives`
  - None
- `torrust-server-lib`
  - `torrust-net-primitives`
- `torrust-tracker-client`
  - None

## Scope

### In Scope

- Establish a baseline: review package READMEs, produce a dependency graph, identify coupling
  issues.
- Identify packages that are clearly generic and independently reusable outside the tracker.
- For each such candidate, create a dedicated subissue and move it to the appropriate
  destination repository when the decision is made.
- Decide and document the versioning strategy for packages that remain in this workspace
  after extractions.
- Update the `docs/packages.md` Package Catalog after each structural change.
- Keep the dependency diagram at `docs/media/packages/dependencies-workspace-packages.md`
  in sync with the actual Cargo workspace by regenerating it after every package move,
  rename, or dependency change.
- **Documentation audit**: before closing any subissue, verify that:
  1. `docs/packages.md` lists every actual package (run `cargo metadata --no-deps` and
     cross-check against the File Listing and Package Catalog tables).
  2. `packages/AGENTS.md` matches, with no ghost packages that have been removed or renamed.
  3. The extracted packages table in both docs reflects the current set of extracted crates.
  4. The dependency diagram is consistent with the actual `Cargo.toml` dependencies.
- Re-evaluate the workspace after each extraction to find the next improvement.

### Out of Scope

- All-at-once reorganization of all packages.
- Forced extraction of packages whose independence is unclear or disputed.
- Adding new packages or implementing new tracker features.
- Persistence layer redesign (tracked under
  [#1525](https://github.com/torrust/torrust-tracker/issues/1525)).
- MSRV changes (tracked under
  [#2183](https://github.com/torrust/torrust-tracker/issues/2183) and decided in the
  [calendar-based MSRV policy ADR](../../../adrs/20261211135832_adopt_calendar_based_msrv_policy.md),
  which supersedes the follow-up that #1787 deferred).

## Active Subissues

### Subissue priority rules

When no hard dependency forces a different order, implement subissues according to these
priority levels (lower number = implement first). Hard dependencies always override the
rule priority.

| Rule | Priority | Description                                                                                                                                                                              |
| ---- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| M    | 1        | **Move things between packages** — no crates.io impact; only workspace consumers must update imports.                                                                                    |
| U    | 2        | **Rename unpublished packages** — crate is not on crates.io; only workspace consumers affected; no external migration window needed.                                                     |
| P    | 3        | **Rename published packages** — crate is on crates.io; old and new names coexist for a migration window; external consumers must eventually migrate.                                     |
| E    | 4        | **Extract packages to standalone repositories** — highest effort; requires CI setup, history preservation, and migrating all workspace consumers from path dep to crates.io version dep. |

### Layer guardrails

All package moves, splits, and new package proposals in this EPIC must preserve the
layered architecture below.

#### Layer responsibilities

- Server layer:
  - Delivery and framework integration (Axum, transport wiring, HTTP/UDP endpoint handling).
  - Keep business logic minimal.
- Core layer:
  - Protocol-specific tracker behavior independent from delivery frameworks.
  - Place as much reusable tracker behavior here as practical.
- Tracker-core layer:
  - Central tracker domain and persistence-facing logic (whitelist, keys, tracking, repositories).
- Protocol layer:
  - BEP-defined protocol parsing/encoding and protocol value objects.
  - Should change only with BEP changes or protocol-extension decisions.

#### Dependency direction rules

- `server` may depend on `core`, `tracker-core`, `protocol`, and shared utilities.
- `core` may depend on `tracker-core`, `protocol`, and shared primitives/utilities.
- `tracker-core` may depend on shared primitives/utilities.
- `protocol` may depend on protocol-level primitives/utilities only.

Forbidden edges:

- `core -> server`
- `tracker-core -> core`
- `tracker-core -> protocol`
- `tracker-core -> server`
- `protocol -> core`
- `protocol -> tracker-core`
- `protocol -> server`

#### Subissue architecture checklist

Every subissue touching package boundaries should include:

1. Layer impact summary:
   - Current dependency edge(s).
   - Why each edge violates or respects this model.
   - Target dependency edge(s) after the change.
2. Concrete symbol usage evidence for each problematic edge.
3. Acceptance criteria proving forbidden edges are removed.
4. Verification steps showing dependency diff before/after.

Current known smells to prioritize under these rules:

- ~~`http-protocol` depending on `udp-protocol`~~ — **fixed** by SI-13 (#1834).
- ~~`rest-api-core` depending on `udp-server`~~ — **resolved**: SI-30 (#1924) extracted the UDP trait
  abstractions, and `rest-api-core` was removed in SI-5
  ([#1943](https://github.com/torrust/torrust-tracker/issues/1943)). The remaining `udp-server`
  consumers (`rest-api-runtime-adapter`, `axum-rest-api-server`) are runtime/server packages, which
  `deny.toml` allows.

### Quick list

Status: TODO unless noted.

#### 1. Implemented

- [x] Move `DurationSinceUnixEpoch` from `torrust-tracker-primitives` to `torrust-tracker-clock` _(Rule M; no hard blockers)_
- [x] Define per-package default timeout constants and remove `DEFAULT_TIMEOUT` from `torrust-tracker-configuration` _(Rule M; no blockers)_
- [x] [#1795](https://github.com/torrust/torrust-tracker/issues/1795) Move `AnnouncePolicy` from `torrust-tracker-configuration` to `torrust-tracker-primitives` _(Rule M; no blockers)_
- [x] [#1797](https://github.com/torrust/torrust-tracker/issues/1797) Create `torrust-net-primitives` and move `ServiceBinding` from `torrust-tracker-primitives` _(Rule M + new package; no blockers)_
- [x] [#1813](https://github.com/torrust/torrust-tracker/issues/1813) Resolve `torrust-tracker-core` ↔ `torrust-tracker-rest-api-client` layer violation _(Rule M; prerequisite for `torrust-tracker-core` extraction)_
- [x] [#1816](https://github.com/torrust/torrust-tracker/issues/1816) Align `torrust-` prefix: rename 7 tracker-specific packages to `torrust-tracker-` _(Rule U; no blockers)_
- [x] [#1819](https://github.com/torrust/torrust-tracker/issues/1819) Rename `torrust-tracker-metrics` to `torrust-metrics` _(Rule U; no blockers)_
- [x] [#1821](https://github.com/torrust/torrust-tracker/issues/1821) Rename `torrust-tracker-clock` to `torrust-clock` _(Rule P; no blockers)_
- [x] [#1823](https://github.com/torrust/torrust-tracker/issues/1823) Rename `torrust-tracker-located-error` to `torrust-located-error` _(Rule P; no blockers)_

#### 2. Open GitHub Issue

- [x] [#1829](https://github.com/torrust/torrust-tracker/issues/1829) SI-11: Rename crates and folder names to match desired `torrust-tracker` workspace state _(Rule U; one package at a time)_
- [x] [#1830](https://github.com/torrust/torrust-tracker/issues/1830) SI-12: Decouple `http-protocol` from `tracker-core` _(Rule M; remove forbidden `protocol -> tracker-core` edge)_
- [x] [#1859](https://github.com/torrust/torrust-tracker/issues/1859) Move `TrackerPolicy`, `TORRENT_PEERS_LIMIT`, and `PrivateMode` to `torrust-tracker-primitives` _(Rule M; FU-1 from #1856)_ — **DONE**
- [x] [#1860](https://github.com/torrust/torrust-tracker/issues/1860) Evaluate moving `TslConfig` from `torrust-tracker-configuration` into `torrust-tracker-axum-server` _(Rule M candidate; FU-2 from #1856)_ — **DONE** (kept in configuration; DEC-08)
- [x] [#1861](https://github.com/torrust/torrust-tracker/issues/1861) Revisit `EnvContainer::initialize` to accept narrower config slices _(design/analysis; FU-3 from #1856)_ — **DONE** (DEC-09)
- [x] [#1864](https://github.com/torrust/torrust-tracker/issues/1864) Review `TORRENT_PEERS_LIMIT`: hardcoded constant vs. config option — **DONE** (DEC-10)

#### 3. Numbered Subissues (GitHub Issues Open)

- [x] [#1834](https://github.com/torrust/torrust-tracker/issues/1834) SI-13: Decouple `http-protocol` from `udp-protocol` _(Rule M; remove cross-protocol dependency edge)_
- [x] [#1835](https://github.com/torrust/torrust-tracker/issues/1835) SI-14: Decouple `http-protocol` from `torrust-tracker-primitives` _(Rule M; remove protocol -> domain coupling as step 2)_
- [x] [#1882](https://github.com/torrust/torrust-tracker/issues/1882) SI-18: Extract `torrust-metrics` to standalone repository _(Rule E; requires completed metrics rename work)_
- [x] [#1884](https://github.com/torrust/torrust-tracker/issues/1884) SI-19: Move `bittorrent-peer-id` to `torrust/torrust-bittorrent` as `torrust-peer-id` _(Rule E; no workspace deps; first `bittorrent-*` extraction)_
- [x] [#1885](https://github.com/torrust/torrust-tracker/issues/1885) SI-20: Extract `torrust-net-primitives` to standalone repository _(Rule E; no workspace deps; no prerequisites)_ — **DONE**
- [x] [#1894](https://github.com/torrust/torrust-tracker/issues/1894) SI-22: Extract `torrust-located-error` to standalone repository _(Rule E; no workspace deps; requires completed rename SI-10 #1823)_ — **DONE**
- [x] [#1903](https://github.com/torrust/torrust-tracker/issues/1903) SI-23: Relocate `axum-rest-api-server` test environment to `src/testing/` _(DEC-13)_ — **DONE**
- [x] [#1904](https://github.com/torrust/torrust-tracker/issues/1904) SI-24: Relocate `axum-http-server` test environment to `src/testing/` _(DEC-13)_ — **DONE**
- [x] [#1906](https://github.com/torrust/torrust-tracker/issues/1906) SI-25: Relocate `udp-server` test environment to `src/testing/` _(DEC-13)_ — **DONE**
- [x] [#1907](https://github.com/torrust/torrust-tracker/issues/1907) SI-26: Remove `udp-protocol` re-export of `PeerId`/`PeerClient` — **DONE**
- [x] [#1908](https://github.com/torrust/torrust-tracker/issues/1908) SI-27: Move `Driver` enum from configuration to primitives — **DONE** (DEC-17)
- [x] [#1909](https://github.com/torrust/torrust-tracker/issues/1909) SI-28: Extract `torrust-server-lib` to standalone repository _(Rule E)_ — **DONE**
- [x] [#1910](https://github.com/torrust/torrust-tracker/issues/1910) SI-29: Remove redundant `-tracker-` from HTTP and UDP crate names _(Rule U; rename 4 unpublished packages to match DEC-15 folder convention)_ — **DONE**
- [x] [#1965](https://github.com/torrust/torrust-tracker/issues/1965) SI-34: Consolidate duplicate HTTP types into `http-protocol` — **DONE**
- [x] [#1966](https://github.com/torrust/torrust-tracker/issues/1966) SI-35: Consolidate duplicate UDP types — **DONE**

#### 4. Other Tracked Items (Drafts and Promoted Issues)

- [x] [#2446](https://github.com/torrust/torrust-tracker/issues/2446) SI-01: Establish baseline: dependency graph + README audit _(analysis; no blockers; informs all other subissues)_ — **DONE** (2026-10-06 coupling report, refreshed README audit and dependency diagram; three findings drafted as subissues)
- [x] [#2576](https://github.com/torrust/torrust-tracker/issues/2576) Update all package READMEs and crates.io metadata before the first publish _(documentation; was blocked on #2482, which is done; before the first publish of any unpublished crate)_
- [ ] [#2583](https://github.com/torrust/torrust-tracker/issues/2583) First publish of the unpublished workspace crates _(publish tracking issue; per-crate checklist in dependency order; blocked, per crate, on that crate's #1347 testing gate, and on the rest of this EPIC's API work; #2482, #2576 and #1488 are done; at the end of this EPIC)_
- [x] [#2582](https://github.com/torrust/torrust-tracker/issues/2582) Remove the self dev-dependency that stops the health check API server crate from being packaged _(bug; pre-publish sub-issue P1 of #2583; not blocked)_
- [x] [#2454](https://github.com/torrust/torrust-tracker/issues/2454) Mark public error enums `#[non_exhaustive]` before first publish _(Pre-publish API checklist; per crate, before its first publish)_ — **DONE** (2026-10-20, PR #2568)
- [x] [#2482](https://github.com/torrust/torrust-tracker/issues/2482) Reorganize test support code shared between workspace packages _(sub-EPIC; findings 1 and 2 of the 2026-10-06 coupling report; amends DEC-13)_ — **DONE** (all nine subissues merged by 2026-11-09; the maintainer closes the issue)
- [x] [#2475](https://github.com/torrust/torrust-tracker/issues/2475) Fix coupling-tool module name resolution for renamed dependencies and custom library names _(finding 3 of the 2026-10-06 coupling report; corrected report: [2026-10-17](workspace-coupling-report-2026-10-17.md))_ — **DONE** (2026-10-19, PR #2559)
- [x] [#2517](https://github.com/torrust/torrust-tracker/issues/2517) Make the statistics repositories' metrics lock private _(Pre-publish API hygiene; five unpublished crates; found by #1348)_ — **DONE** (2026-10-14, PR #2527)
- [x] [#2521](https://github.com/torrust/torrust-tracker/issues/2521) Remove the unused UDP statistics traits and services _(cleanup; `BanningStats` is removed by #2505)_
- [x] [#2536](https://github.com/torrust/torrust-tracker/issues/2536) Hide the statistics repositories' read lock and metric collection field _(Pre-publish API hygiene; follow-up of #2517)_ — **DONE** (2026-10-16, PR #2545)
- [x] [#1881](https://github.com/torrust/torrust-tracker/issues/1881) SI-16: Migrate `contrib/bencode` to `torrust/torrust-bittorrent` as `torrust-bencode` _(Rule E; no blockers within this EPIC)_
- [x] Extract `torrust-clock` to standalone repository — [#1879](https://github.com/torrust/torrust-tracker/issues/1879) _(Rule E; requires completed clock rename and type move work)_
- [x] Extract `torrust-located-error` to standalone repository — [#1894](https://github.com/torrust/torrust-tracker/issues/1894) _(Rule E; requires completed rename SI-10 #1823)_ — **DONE**
- [x] Extract `torrust-metrics` to standalone repository — [#1882](https://github.com/torrust/torrust-tracker/issues/1882) _(Rule E; requires completed metrics rename work)_ — **DONE**
- [x] Move `bittorrent-peer-id` to `torrust/torrust-bittorrent` as `torrust-peer-id` — [#1884](https://github.com/torrust/torrust-tracker/issues/1884) _(Rule E; no workspace deps; first `bittorrent-*` extraction)_ — **DONE**
- [x] Extract `torrust-net-primitives` to standalone repository — [#1885](https://github.com/torrust/torrust-tracker/issues/1885) _(Rule E; no workspace deps; no prerequisites)_ — **DONE**
- [ ] [#2594](https://github.com/torrust/torrust-tracker/issues/2594) Extract the `torrust-tracker-client` console client to a standalone repository _(Rule E; blocked by #2583, which publishes `torrust-tracker-udp-protocol`, `torrust-tracker-http-protocol` and `torrust-tracker-client-lib`; last item of this EPIC)_ — **BLOCKED**
- [x] [#1910](https://github.com/torrust/torrust-tracker/issues/1910) SI-29: Remove redundant `-tracker-` from HTTP and UDP crate names _(Rule U; rename 4 unpublished packages to match DEC-15 folder convention)_ — **DONE**
- [x] [#1924](https://github.com/torrust/torrust-tracker/issues/1924) SI-30: Extract UDP trait abstractions for REST API _(Rule M; core → server dep kept; interface segregation only)_
- [x] [#1925](https://github.com/torrust/torrust-tracker/issues/1925) SI-31: Configure `cargo deny` for workspace layer boundary enforcement _(tooling; create deny.toml with bans for all forbidden edges)_
- [x] [#1926](https://github.com/torrust/torrust-tracker/issues/1926) SI-32: Define package versioning strategy _(policy; all packages version independently)_ — **DONE**
- [x] [#1930](https://github.com/torrust/torrust-tracker/issues/1930) SI-33: Define REST API contract-first package architecture _(policy reminder; PoC-first and dedicated API EPIC before migration/extraction)_
- [x] [#1856](https://github.com/torrust/torrust-tracker/issues/1856) Analyse configuration package coupling and evaluate splitting strategies _(research; no blockers; informs "build-your-own tracker" goal and versioning strategy)_

Details:

| Item                       | Issue                                                                                                                                                                                     | Local Spec                                                                                                                                                                                     | Status | Notes                                                                                                                                         |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Baseline analysis          | [#2446](https://github.com/torrust/torrust-tracker/issues/2446) SI-01: Establish baseline: dependency graph + README audit                                                               | [docs/issues/closed/2446-1669-establish-baseline-analysis/ISSUE.md](../../closed/2446-1669-establish-baseline-analysis/ISSUE.md)                                                                           | DONE   | T1 to T8 done May to June 2026; T9 to T13 refreshed the outputs on 2026-10-06 (report, README audit, diagram, three drafts)                    |
| Duration move              | [#1790](https://github.com/torrust/torrust-tracker/issues/1790) — Move `DurationSinceUnixEpoch` from `torrust-tracker-primitives` to `torrust-tracker-clock`                              | [docs/issues/closed/1790-move-duration-since-unix-epoch-to-torrust-tracker-clock/ISSUE.md](../../closed/1790-move-duration-since-unix-epoch-to-torrust-tracker-clock/ISSUE.md)                             | DONE   | Rule M; no hard blockers; prerequisite for clock extraction                                                                                   |
| Timeout constants          | [#1793](https://github.com/torrust/torrust-tracker/issues/1793) — Define per-package default timeout constants and remove `DEFAULT_TIMEOUT` from `torrust-tracker-configuration`          | [docs/issues/closed/1793-1669-03-define-per-package-default-timeout-constants/ISSUE.md](../../closed/1793-1669-03-define-per-package-default-timeout-constants/ISSUE.md)                                   | DONE   | Rule M; completed                                                                                                                             |
| Announce policy move       | [#1795](https://github.com/torrust/torrust-tracker/issues/1795) — Move `AnnouncePolicy` from `torrust-tracker-configuration` to `torrust-tracker-primitives`                              | [docs/issues/closed/1795-1669-04-move-announce-policy-to-torrust-tracker-primitives/ISSUE.md](../../closed/1795-1669-04-move-announce-policy-to-torrust-tracker-primitives/ISSUE.md)                       | DONE   | Rule M; completed                                                                                                                             |
| Net primitives split       | [#1797](https://github.com/torrust/torrust-tracker/issues/1797) — Create `torrust-net-primitives` and move `ServiceBinding` from `torrust-tracker-primitives`                             | [docs/issues/closed/1797-1669-05-create-torrust-net-primitives-and-move-service-binding/ISSUE.md](../../closed/1797-1669-05-create-torrust-net-primitives-and-move-service-binding/ISSUE.md)               | DONE   | Rule M + new package; generic networking type; completed                                                                                      |
| Layer violation fix        | [#1813](https://github.com/torrust/torrust-tracker/issues/1813) — Resolve `torrust-tracker-core` ↔ `torrust-tracker-rest-api-client` layer violation                                      | [issue #1813](https://github.com/torrust/torrust-tracker/issues/1813)                                                                                                                          | DONE   | Rule M; stale unused dev dep removed in PR #1804; unblocks `torrust-tracker-core` extraction                                                  |
| Prefix alignment           | [#1816](https://github.com/torrust/torrust-tracker/issues/1816) — Align `torrust-` prefix: rename 7 tracker-specific packages to `torrust-tracker-`                                       | [issue #1816](https://github.com/torrust/torrust-tracker/issues/1816)                                                                                                                          | DONE   | Rule U; none of the 7 are published; pure workspace rename; no blockers                                                                       |
| Metrics rename             | [#1819](https://github.com/torrust/torrust-tracker/issues/1819) — Rename `torrust-tracker-metrics` to `torrust-metrics`                                                                   | [issue #1819](https://github.com/torrust/torrust-tracker/issues/1819)                                                                                                                          | DONE   | Rule U; not yet published; no blockers; prerequisite for metrics extraction                                                                   |
| Clock rename               | [#1821](https://github.com/torrust/torrust-tracker/issues/1821) — Rename `torrust-tracker-clock` to `torrust-clock`                                                                       | [issue #1821](https://github.com/torrust/torrust-tracker/issues/1821)                                                                                                                          | DONE   | Rule P; published on crates.io; no blockers; prerequisite for clock extraction                                                                |
| Located error rename       | [#1823](https://github.com/torrust/torrust-tracker/issues/1823) — Rename `torrust-tracker-located-error` to `torrust-located-error`                                                       | [docs/issues/closed/1823-1669-10-rename-torrust-tracker-located-error-to-torrust-located-error/ISSUE.md](../../closed/1823-1669-10-rename-torrust-tracker-located-error-to-torrust-located-error/ISSUE.md) | DONE   | Rule P; completed                                                                                                                             |
| README refresh             | [#2576](https://github.com/torrust/torrust-tracker/issues/2576) — Update all package READMEs and crates.io metadata before the first publish | [docs/issues/closed/2576-1669-update-all-package-readmes/ISSUE.md](../../closed/2576-1669-update-all-package-readmes/ISSUE.md) | DONE   | Documentation and `Cargo.toml` metadata; was blocked on #2482 (done); must merge before the first publish of any unpublished crate |
| First publish              | [#2583](https://github.com/torrust/torrust-tracker/issues/2583) — First publish of the unpublished workspace crates | [docs/issues/open/2583-1669-first-publish-of-workspace-crates/ISSUE.md](../2583-1669-first-publish-of-workspace-crates/ISSUE.md) | BLOCKED | 20 library crates, one at a time in dependency order; blocked, per crate, on that crate's #1347 testing gate, and on the rest of this EPIC's API work (#2482, #2576 and #1488 are done); root crate and console client published elsewhere |
| Health check packaging fix | [#2582](https://github.com/torrust/torrust-tracker/issues/2582) — Remove the self dev-dependency that stops the health check API server crate from being packaged | [docs/issues/closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md](../../closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md) | DONE | Bug; pre-publish sub-issue P1 of #2583; adds a CI `cargo package --workspace --no-verify` check |
| Bencode migration          | [#1881](https://github.com/torrust/torrust-tracker/issues/1881) SI-16: Migrate `contrib/bencode` to `torrust/torrust-bittorrent` as `torrust-bencode`                                     | [docs/issues/closed/1881-1669-16-migrate-contrib-bencode-to-torrust-bittorrent/ISSUE.md](../../closed/1881-1669-16-migrate-contrib-bencode-to-torrust-bittorrent/ISSUE.md)                     | DONE   | Rule E; torrust-bencode 3.0.0 published; contrib/bencode removed from tracker workspace                                                       |
| Peer-ID move               | [#1884](https://github.com/torrust/torrust-tracker/issues/1884) — Move `bittorrent-peer-id` to `torrust/torrust-bittorrent` as `torrust-peer-id`                                          | [docs/issues/closed/1884-1669-19-move-bittorrent-peer-id-to-torrust-bittorrent/ISSUE.md](../../closed/1884-1669-19-move-bittorrent-peer-id-to-torrust-bittorrent/ISSUE.md)                                 | DONE   | Rule E; published as torrust-peer-id 0.1.0 on crates.io; 3 tracker consumers migrated; packages/peer-id removed                               |
| Clock extraction           | [#1879](https://github.com/torrust/torrust-tracker/issues/1879) — Extract `torrust-clock` to standalone repository                                                                        | [docs/issues/closed/1879-1669-17-extract-torrust-clock-to-standalone-repo/ISSUE.md](../../closed/1879-1669-17-extract-torrust-clock-to-standalone-repo/ISSUE.md)                                           | DONE   | Rule E; torrust-clock v3.0.0 published; 13 consumers migrated; packages/clock removed                                                         |
| Metrics extraction         | [#1882](https://github.com/torrust/torrust-tracker/issues/1882) — Extract `torrust-metrics` to standalone repository                                                                      | [docs/issues/closed/1882-1669-18-extract-torrust-metrics-to-standalone-repo/ISSUE.md](../../closed/1882-1669-18-extract-torrust-metrics-to-standalone-repo/ISSUE.md)                                       | DONE   | Rule E; torrust-metrics v0.1.0 published; 7 consumers migrated; packages/metrics removed                                                      |
| Located error extraction   | [#1894](https://github.com/torrust/torrust-tracker/issues/1894) — Extract `torrust-located-error` to standalone repository                                                                | [docs/issues/closed/1894-1669-22-extract-torrust-located-error-to-standalone-repo/ISSUE.md](../../closed/1894-1669-22-extract-torrust-located-error-to-standalone-repo/ISSUE.md)                           | DONE   | Rule E; no workspace deps; requires completed rename SI-10 (#1823); 5 consumers migrated; crate v3.0.0 published                              |
| Net-primitives extraction  | [#1885](https://github.com/torrust/torrust-tracker/issues/1885) — Extract `torrust-net-primitives` to standalone repository                                                               | [docs/issues/closed/1885-1669-20-extract-torrust-net-primitives-to-standalone-repo/ISSUE.md](../../closed/1885-1669-20-extract-torrust-net-primitives-to-standalone-repo/ISSUE.md)                         | DONE   | Rule E; no workspace deps; no prerequisites; 10 consumers migrated; crate v0.1.0 published                                                    |
| Server-lib extraction      | [#1909](https://github.com/torrust/torrust-tracker/issues/1909) — Extract `torrust-server-lib` to standalone repository                                                                   | [docs/issues/closed/1909-1669-si-28-extract-server-lib-to-standalone-repo/ISSUE.md](../../closed/1909-1669-si-28-extract-server-lib-to-standalone-repo/ISSUE.md)                                           | DONE   | Rule E; no workspace deps; 6 consumers migrated; crate v0.1.0 published                                                                       |
| InfoHash migration         | [#1889](https://github.com/torrust/torrust-tracker/issues/1889) — Migrate from `bittorrent-primitives` to `torrust-info-hash`                                                             | [docs/issues/closed/1889-1669-21-migrate-from-bittorrent-primitives-to-torrust-info-hash/ISSUE.md](../../closed/1889-1669-21-migrate-from-bittorrent-primitives-to-torrust-info-hash/ISSUE.md)             | DONE   | SI-21; replaces `bittorrent-primitives` deps across 14 Cargo.toml files with `torrust-info-hash`; unblocks `bittorrent-primitives` archiving  |
| Tracker client extraction  | [#2594](https://github.com/torrust/torrust-tracker/issues/2594) — Extract the `torrust-tracker-client` console client to a standalone repository | [docs/issues/open/2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md](../2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md) | BLOCKED | Rule E; blocked by #2583 (publishes `udp-protocol`, `http-protocol` and `client-lib`); new repository `torrust/torrust-tracker-client`; last item of this EPIC |
| Test support reorganization | [#2482](https://github.com/torrust/torrust-tracker/issues/2482) — Reorganize test support code shared between workspace packages | [docs/issues/closed/2482-1669-reorganize-shared-test-support/EPIC.md](../../closed/2482-1669-reorganize-shared-test-support/EPIC.md) | DONE   | Sub-EPIC; its nine subissues are done (rows 1 to 9, last #2757 in PR #2784 on 2026-11-09). Findings 1 and 2 of the 2026-10-06 coupling report (#2446); amends DEC-13. Spec archived by the close-out PR; the maintainer closes the issue. The 2026-11-09 coupling report shows nine `optional (testing)` edges and no test-only runtime edge |
| Coupling tool name fix     | [#2475](https://github.com/torrust/torrust-tracker/issues/2475) — Coupling tool misses renamed dependencies and custom library names                                                                                                                | [docs/issues/closed/2475-1669-coupling-tool-resolve-lib-names-and-renames/ISSUE.md](../../closed/2475-1669-coupling-tool-resolve-lib-names-and-renames/ISSUE.md)                           | DONE   | Finding 3 of the 2026-10-06 coupling report (#2446); corrected report: [2026-10-17](workspace-coupling-report-2026-10-17.md)           |
| UDP trait abstractions     | [#1924](https://github.com/torrust/torrust-tracker/issues/1924) SI-30: Extract UDP trait abstractions for REST API (`BanningStats`, `UdpCoreStatsRepository`, `UdpServerStatsRepository`) | [docs/issues/closed/1924-1669-si-30-decouple-rest-api-core-from-udp-internals/ISSUE.md](../../closed/1924-1669-si-30-decouple-rest-api-core-from-udp-internals/ISSUE.md)                                   | DONE   | UDP-side only; REST-side wiring deferred to #1930; MAX_CONNECTION_ID_ERRORS_PER_IP → config option. The traits were never wired: #2521 removes `UdpCoreStatsRepository` and `UdpServerStatsRepository`, and #2505 removed `BanningStats`                                            |
| Cargo deny enforcement     | [#1925](https://github.com/torrust/torrust-tracker/issues/1925) SI-31: Configure `cargo deny` for workspace layer boundary enforcement                                                    | [docs/issues/closed/1925-1669-si-31-configure-cargo-deny-for-layer-boundary-enforcement/ISSUE.md](../../closed/1925-1669-si-31-configure-cargo-deny-for-layer-boundary-enforcement/ISSUE.md)               | DONE   | Tooling; create deny.toml with bans for all forbidden edges; add to CI and hooks                                                              |
| Versioning policy          | [#1926](https://github.com/torrust/torrust-tracker/issues/1926) SI-32: Define package versioning strategy                                                                                 | [docs/issues/closed/1926-1669-si-32-define-package-versioning-strategy/ISSUE.md](../../closed/1926-1669-si-32-define-package-versioning-strategy/ISSUE.md)                                                 | DONE   | Policy; all packages version independently; path deps make linked versions unnecessary                                                        |
| REST API architecture      | [#1930](https://github.com/torrust/torrust-tracker/issues/1930) SI-33: Define REST API contract-first package architecture                                                                | [docs/issues/closed/1930-1669-si-33-rest-api-contract-first-architecture/ISSUE.md](../../closed/1930-1669-si-33-rest-api-contract-first-architecture/ISSUE.md)                                             | DONE   | Policy reminder only in this EPIC; validate via PoC, then execute migration in a dedicated API EPIC; defer API package extraction/publication |
| Configuration coupling     | [#1856](https://github.com/torrust/torrust-tracker/issues/1856) — Analyse configuration package coupling and evaluate splitting strategies                                                | [docs/issues/closed/1856-1669-analyse-configuration-package-coupling/ISSUE.md](../../closed/1856-1669-analyse-configuration-package-coupling/ISSUE.md)                                         | DONE   | DEC-07: keep single package; move TrackerPolicy/TORRENT_PEERS_LIMIT/PrivateMode to primitives (FU-1); see DECISIONS.md                        |
| Move domain primitives     | [#1859](https://github.com/torrust/torrust-tracker/issues/1859) — Move `TrackerPolicy`, `TORRENT_PEERS_LIMIT`, and `PrivateMode` to `torrust-tracker-primitives`                          | [docs/issues/closed/1859-1669-move-tracker-policy-and-private-mode-to-primitives/ISSUE.md](../../closed/1859-1669-move-tracker-policy-and-private-mode-to-primitives/ISSUE.md)                 | DONE   | Rule M; FU-1 from #1856; PR #1865                                                                                                             |
| TslConfig evaluation       | [#1860](https://github.com/torrust/torrust-tracker/issues/1860) — Evaluate moving `TslConfig` from `torrust-tracker-configuration` into `torrust-tracker-axum-server`                     | [docs/issues/closed/1860-1669-evaluate-tslconfig-move-to-axum-server/ISSUE.md](../../closed/1860-1669-evaluate-tslconfig-move-to-axum-server/ISSUE.md)                                         | DONE   | FU-2 from #1856; DEC-08: keep `TslConfig` in configuration; `axum-server` stays tracker-scoped                                                |
| Narrow init config slices  | [#1861](https://github.com/torrust/torrust-tracker/issues/1861) — Revisit `EnvContainer::initialize` to accept narrower config slices                                                     | [docs/issues/closed/1861-1669-narrow-envcontainer-initialize-config-slices/ISSUE.md](../../closed/1861-1669-narrow-envcontainer-initialize-config-slices/ISSUE.md)                             | DONE   | FU-3 from #1856; DEC-09: per-service config slices                                                                                            |
| Rename-to-desired-state    | [#1829](https://github.com/torrust/torrust-tracker/issues/1829) — Rename crates and folder names to match desired `torrust-tracker` workspace state                                       | [docs/issues/closed/1829-1669-11-rename-crates-and-folders-to-match-desired-tracker-workspace/ISSUE.md](../../closed/1829-1669-11-rename-crates-and-folders-to-match-desired-tracker-workspace/ISSUE.md)   | DONE   | SI-11 complete; spec archived to `docs/issues/closed/` after issue closure                                                                    |
| HTTP protocol decoupling   | [#1830](https://github.com/torrust/torrust-tracker/issues/1830) — Decouple `http-protocol` from `tracker-core`                                                                            | [docs/issues/closed/1830-1669-12-decouple-http-protocol-from-tracker-core/ISSUE.md](../../closed/1830-1669-12-decouple-http-protocol-from-tracker-core/ISSUE.md)                                           | DONE   | SI-12 complete; removed `http-protocol -> tracker-core` edge and moved mapping to higher layer                                                |
| HTTP/UDP decoupling        | [#1834](https://github.com/torrust/torrust-tracker/issues/1834) — Decouple `http-protocol` from `udp-protocol`                                                                            | [docs/issues/closed/1834-1669-13-decouple-http-protocol-from-udp-protocol/ISSUE.md](../../closed/1834-1669-13-decouple-http-protocol-from-udp-protocol/ISSUE.md)                                           | DONE   | SI-13 complete; removed `http-protocol -> udp-protocol` edge                                                                                  |
| HTTP/primitives decoupling | [#1835](https://github.com/torrust/torrust-tracker/issues/1835) — Decouple `http-protocol` from `torrust-tracker-primitives`                                                              | [docs/issues/closed/1835-1669-14-decouple-http-protocol-from-tracker-primitives/ISSUE.md](../../closed/1835-1669-14-decouple-http-protocol-from-tracker-primitives/ISSUE.md)                               | DONE   | SI-14 complete; protocol-owned DTOs introduced and boundary mapping moved to core/server layers                                               |
| Peers limit review         | [#1864](https://github.com/torrust/torrust-tracker/issues/1864) — Review `TORRENT_PEERS_LIMIT`: hardcoded constant vs. config option                                                      | [docs/issues/closed/1864-1669-review-torrent-peers-limit/ISSUE.md](../../closed/1864-1669-review-torrent-peers-limit/ISSUE.md)                                                                 | DONE   | DEC-10: cap moved to `AnnouncePolicy::max_peers_per_announce`                                                                                 |
| REST API test env          | [#1903](https://github.com/torrust/torrust-tracker/issues/1903) — SI-23: Relocate `axum-rest-api-server` test environment to `src/testing/`                                               | [docs/issues/closed/1903-1669-si-23-relocate-axum-rest-api-server-test-environment/ISSUE.md](../../closed/1903-1669-si-23-relocate-axum-rest-api-server-test-environment/ISSUE.md)             | DONE   | DEC-13                                                                                                                                        |
| HTTP test env              | [#1904](https://github.com/torrust/torrust-tracker/issues/1904) — SI-24: Relocate `axum-http-server` test environment to `src/testing/`                                                   | [docs/issues/closed/1904-1669-si-24-relocate-http-server-test-environment/ISSUE.md](../../closed/1904-1669-si-24-relocate-http-server-test-environment/ISSUE.md)                               | DONE   | DEC-13                                                                                                                                        |
| UDP test env               | [#1906](https://github.com/torrust/torrust-tracker/issues/1906) — SI-25: Relocate `udp-server` test environment to `src/testing/`                                                         | [docs/issues/closed/1906-1669-si-25-relocate-udp-server-test-environment/ISSUE.md](../../closed/1906-1669-si-25-relocate-udp-server-test-environment/ISSUE.md)                                 | DONE   | DEC-13                                                                                                                                        |
| UDP peer-id re-export      | [#1907](https://github.com/torrust/torrust-tracker/issues/1907) — SI-26: Remove `udp-protocol` re-export of `PeerId`/`PeerClient`                                                         | [docs/issues/closed/1907-1669-si-26-remove-udp-protocol-peer-id-re-export/ISSUE.md](../../closed/1907-1669-si-26-remove-udp-protocol-peer-id-re-export/ISSUE.md)                               | DONE   |                                                                                                                                               |
| Driver enum move           | [#1908](https://github.com/torrust/torrust-tracker/issues/1908) — SI-27: Move `Driver` enum from configuration to primitives                                                              | [docs/issues/closed/1908-1669-si-27-move-driver-enum-to-primitives/ISSUE.md](../../closed/1908-1669-si-27-move-driver-enum-to-primitives/ISSUE.md)                                             | DONE   | DEC-17                                                                                                                                        |
| HTTP/UDP crate renames     | [#1910](https://github.com/torrust/torrust-tracker/issues/1910) — SI-29: Remove redundant `-tracker-` from HTTP and UDP crate names                                                       | [docs/issues/closed/1910-1669-si-29-rename-udp-and-http-core-protocol-crates-to-remove-redundant-tracker/ISSUE.md](../../closed/1910-1669-si-29-rename-udp-and-http-core-protocol-crates-to-remove-redundant-tracker/ISSUE.md) | DONE   | Rule U; DEC-15 folder convention                                                                                                              |
| HTTP type consolidation    | [#1965](https://github.com/torrust/torrust-tracker/issues/1965) — SI-34: Consolidate duplicate HTTP types into `http-protocol`                                                            | [docs/issues/closed/1965-1669-si-34-consolidate-duplicate-http-types/ISSUE.md](../../closed/1965-1669-si-34-consolidate-duplicate-http-types/ISSUE.md)                                         | DONE   |                                                                                                                                               |
| UDP type consolidation     | [#1966](https://github.com/torrust/torrust-tracker/issues/1966) — SI-35: Consolidate duplicate UDP types                                                                                  | [docs/issues/closed/1966-1669-si-35-consolidate-duplicate-udp-types/ISSUE.md](../../closed/1966-1669-si-35-consolidate-duplicate-udp-types/ISSUE.md)                                           | DONE   |                                                                                                                                               |
| Error enum audit           | [#2454](https://github.com/torrust/torrust-tracker/issues/2454) — Mark public error enums `#[non_exhaustive]` before first publish                                                        | [docs/issues/closed/2454-1669-mark-public-error-enums-non-exhaustive/ISSUE.md](../../closed/2454-1669-mark-public-error-enums-non-exhaustive/ISSUE.md)                                                     | DONE   | Pre-publish API checklist; per crate in dependency order, before its first publish                                                            |
| Statistics lock privacy    | [#2517](https://github.com/torrust/torrust-tracker/issues/2517) — Make the statistics repositories' metrics lock private | [docs/issues/closed/2517-1669-encapsulate-statistics-repository-state/ISSUE.md](../../closed/2517-1669-encapsulate-statistics-repository-state/ISSUE.md) | DONE | Pre-publish API hygiene; `udp-core`, `udp-server`, `http-core`, `tracker-core`, `swarm-coordination-registry` |
| Unused UDP stats traits    | [#2521](https://github.com/torrust/torrust-tracker/issues/2521) — Remove the unused UDP statistics traits and services                                                                  | [docs/issues/closed/2521-1669-remove-unused-udp-stats-traits/ISSUE.md](../../closed/2521-1669-remove-unused-udp-stats-traits/ISSUE.md)                                                                     | DONE   | SI-30 repository traits and `statistics::services`; `BanningStats` is removed by #2505                                                      |
| Statistics read lock       | [#2536](https://github.com/torrust/torrust-tracker/issues/2536) — Hide the statistics repositories' read lock and metric collection field | [docs/issues/closed/2536-1669-hide-statistics-repository-read-lock/ISSUE.md](../../closed/2536-1669-hide-statistics-repository-read-lock/ISSUE.md) | DONE | Pre-publish API hygiene; PR #2545; closure-based `read_metrics()` in the five statistics repositories; follow-up of #2517; includes a root ADR for the rule |

Proposal note:
After SI-14, there is a proposal to evaluate a dedicated repository for protocol crates so protocol packages can evolve with BEP/spec changes while tracker app packages evolve with domain/product changes. This is proposal-only for now (not committed scope) and is tracked in [#1835](https://github.com/torrust/torrust-tracker/issues/1835).

### Subissue Specs Index

- [docs/issues/closed/2446-1669-establish-baseline-analysis/ISSUE.md](../../closed/2446-1669-establish-baseline-analysis/ISSUE.md)
- [docs/issues/closed/2454-1669-mark-public-error-enums-non-exhaustive/ISSUE.md](../../closed/2454-1669-mark-public-error-enums-non-exhaustive/ISSUE.md)
- [docs/issues/closed/2576-1669-update-all-package-readmes/ISSUE.md](../../closed/2576-1669-update-all-package-readmes/ISSUE.md)
- [docs/issues/open/2583-1669-first-publish-of-workspace-crates/ISSUE.md](../2583-1669-first-publish-of-workspace-crates/ISSUE.md)
- [docs/issues/closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md](../../closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md)
- [Issue #1669](https://github.com/torrust/torrust-tracker/issues/1669)
- [Issue #1882](https://github.com/torrust/torrust-tracker/issues/1882)
- [Issue #1884](https://github.com/torrust/torrust-tracker/issues/1884)
- [Issue #1885](https://github.com/torrust/torrust-tracker/issues/1885)
- [Issue #1889](https://github.com/torrust/torrust-tracker/issues/1889)
- [Issue #1894](https://github.com/torrust/torrust-tracker/issues/1894)
- [docs/issues/closed/1924-1669-si-30-decouple-rest-api-core-from-udp-internals/ISSUE.md](../../closed/1924-1669-si-30-decouple-rest-api-core-from-udp-internals/ISSUE.md)
- [docs/issues/closed/1925-1669-si-31-configure-cargo-deny-for-layer-boundary-enforcement/ISSUE.md](../../closed/1925-1669-si-31-configure-cargo-deny-for-layer-boundary-enforcement/ISSUE.md)
- [docs/issues/closed/1926-1669-si-32-define-package-versioning-strategy/ISSUE.md](../../closed/1926-1669-si-32-define-package-versioning-strategy/ISSUE.md)
- [docs/issues/open/2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md](../2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md)
- [docs/issues/closed/2482-1669-reorganize-shared-test-support/EPIC.md](../../closed/2482-1669-reorganize-shared-test-support/EPIC.md)
- [docs/issues/closed/2475-1669-coupling-tool-resolve-lib-names-and-renames/ISSUE.md](../../closed/2475-1669-coupling-tool-resolve-lib-names-and-renames/ISSUE.md)
- [docs/issues/closed/2517-1669-encapsulate-statistics-repository-state/ISSUE.md](../../closed/2517-1669-encapsulate-statistics-repository-state/ISSUE.md)
- [docs/issues/closed/2521-1669-remove-unused-udp-stats-traits/ISSUE.md](../../closed/2521-1669-remove-unused-udp-stats-traits/ISSUE.md)
- [docs/issues/closed/2536-1669-hide-statistics-repository-read-lock/ISSUE.md](../../closed/2536-1669-hide-statistics-repository-read-lock/ISSUE.md)
- [docs/issues/closed/1930-1669-si-33-rest-api-contract-first-architecture/ISSUE.md](../../closed/1930-1669-si-33-rest-api-contract-first-architecture/ISSUE.md)
- [docs/issues/closed/1910-1669-si-29-rename-udp-and-http-core-protocol-crates-to-remove-redundant-tracker/ISSUE.md](../../closed/1910-1669-si-29-rename-udp-and-http-core-protocol-crates-to-remove-redundant-tracker/ISSUE.md)
  > New subissues are created as analysis reveals the next improvement. The EPIC is never
  > fully planned up front.

## Delivery Strategy

This EPIC uses iterative cycles rather than fixed phases. Each cycle is:

1. **Analyse** — look at the current workspace state (coupling, READMEs, usage patterns).
2. **Identify** — find the smallest, clearest improvement (typically: one package that is
   obviously independent and reusable, or one documentation gap).
3. **Act** — open a focused subissue, implement it, merge it.
4. **Re-evaluate** — with the change landed, repeat from step 1.

The EPIC is re-triggered (a new analysis round starts) whenever:

- A new package is added to the workspace.
- An existing package is split into two.
- A package grows substantially in scope or dependency count.
- A downstream project asks to consume a workspace package independently.

### First cycle (current)

- Outcome: Baseline established — dependency graph committed, READMEs audited, initial
  extraction candidates identified and documented.
- Exit criteria: Baseline analysis subissue merged; at least one extraction candidate has
  a scoped subissue ready.
- Status (2026-10-06): baseline done in #2446; the `torrust-tracker-client` extraction has a
  scoped draft (blocked by crate publication). The next cycle starts from the three findings
  of the [2026-10-06 coupling report](workspace-coupling-report-2026-10-06.md).

### Subsequent cycles

Each subsequent cycle produces one or more of:

- An extraction subissue for a clearly independent package.
- A documentation update to `docs/packages.md`.
- An ADR or spec decision (e.g. versioning strategy, naming convention).

There is no predetermined end date or total subissue count.

### Pre-publish API checklist

Before each package's first crates.io publish, and before any later publish of a package whose
public error API changed, audit its public error API
([ADR 20261005145329](../../../adrs/20261005145329_return_result_only_for_concretely_fallible_public_apis.md)):

1. Mark every public error enum that has real variants `#[non_exhaustive]`, so that adding a
   variant later is not a breaking change. Keep an enum exhaustive, with a doc comment saying why,
   when its variants select different recovery actions (stop or continue, reply or drop): a new
   variant there must be a deliberate breaking change (ADR amendment of 2026-10-19).
2. Derive only the traits every future variant can keep; removing a derive is a breaking change.
3. Confirm that no public API returns `Result<_, Infallible>` or an empty error enum as a
   placeholder for future failures.
4. Publish a crate whose public error enum gained `#[non_exhaustive]` since its last publish with a
   semver-major bump (a minor bump for `0.x` crates), because adding the attribute is a breaking
   change.

Issue [#2454](https://github.com/torrust/torrust-tracker/issues/2454) applies this checklist to
the workspace crates. Its per-crate completion record, with each crate's decisions and the publish
bump for the crates already on crates.io, is the
[error enum inventory](../../closed/2454-1669-mark-public-error-enums-non-exhaustive/error-enum-inventory.md#per-crate-completion).

## Open Questions

These questions do not block starting work, but need answers before specific subissues can
be fully scoped.

### Which packages are extraction candidates?

The following decisions have been made (see DEC-14 for the naming and ownership policy):

- **Protocol crates** (`torrust-tracker-http-protocol`, `torrust-tracker-udp-protocol`,
  `torrust-tracker-core`, `torrust-tracker-udp-core`, `torrust-tracker-http-core`) —
  remain in the tracker workspace per the ownership policy. Not extraction candidates.
- ~~**`contrib/bencode`** (`torrust-tracker-contrib-bencode`)~~ — migrated to `torrust/torrust-bittorrent`
  as `torrust-bencode` 3.0.0 (#1881 ✅).
- ~~**`bittorrent-peer-id`** (`torrust-tracker-peer-id`)~~ — migrated to `torrust/torrust-bittorrent` as
  `torrust-peer-id` 0.1.0 (#1884 ✅).
- **Utility crates** (`torrust-clock`, `torrust-located-error`, `torrust-metrics`, `torrust-net-primitives`,
  `torrust-server-lib`) — already extracted to standalone repositories.
- **`torrust-tracker-client`** (console CLI) — extraction candidate (blocked by publication of
  `torrust-tracker-udp-protocol`, `torrust-tracker-http-protocol`, and `torrust-tracker-client-lib`).

Decision criteria to apply per candidate:

- Does it have any tracker-specific logic or dependency?
- Would it benefit a downstream user outside this repository?
- Is its API stable enough for independent semver?
- What CI/release overhead does a separate repository introduce?

### Versioning strategy for remaining packages

The adopted policy (confirmed in ADR [20260629000000](../../../adrs/20260629000000_adopt_independent_package_versioning.md),
issue [#1926](https://github.com/torrust/torrust-tracker/issues/1926)) is:

**All packages version independently.** Each package declares its own `version` field,
starting from their current value with an appropriate initial release version.

Rationale: path dependencies guarantee compatibility within the workspace, so linked
versions add no safety. Independent versioning gives accurate SemVer signals to external
consumers and avoids unnecessary churn when only part of the workspace changes.

See the ADR for full details, including the two-concept release model split
(tracker application release vs individual package publish).

### Extraction ordering: crates.io publication constraints

When a package is extracted to a standalone repository, all its **runtime** workspace
dependencies must already be published on crates.io (path deps become version deps after
extraction). The table below analyses every extraction candidate against this constraint.

**Already extracted** (completed):

| Package                                                     | Status   |
| ----------------------------------------------------------- | -------- |
| `torrust-tracker-contrib-bencode` → `torrust-bencode` 3.0.0 | ✅ #1881 |
| `bittorrent-peer-id` → `torrust-peer-id` 0.1.0              | ✅ #1884 |
| `torrust-located-error` → `torrust-located-error` 3.0.0     | ✅ #1894 |
| `torrust-tracker-clock` → `torrust-clock` 3.0.0             | ✅ #1879 |
| `torrust-tracker-metrics` → `torrust-metrics` 0.1.0         | ✅ #1882 |
| `torrust-net-primitives` → `torrust-net-primitives` 0.1.0   | ✅ #1885 |
| `torrust-server-lib` → `torrust-server-lib` 0.1.0           | ✅ #1909 |

**Current candidates** (under consideration):

| Package                                | Crates.io status | Unpublished runtime workspace deps                                                            | Can be extracted? | Blocked by                               |
| -------------------------------------- | ---------------- | --------------------------------------------------------------------------------------------- | ----------------- | ---------------------------------------- |
| `torrust-tracker-client` (console CLI) | No               | `torrust-tracker-udp-protocol`, `torrust-tracker-http-protocol`, `torrust-tracker-client-lib` | ❌                | Publication of the three blocking crates |

**Not extraction candidates** (per DEC-14, remain in tracker workspace):

| Package                                      | Reason                                                   |
| -------------------------------------------- | -------------------------------------------------------- |
| `torrust-tracker-udp-protocol`               | Tracker-owned protocol crate; stays in tracker workspace |
| `torrust-tracker-http-protocol`              | Tracker-owned protocol crate; stays in tracker workspace |
| `torrust-tracker-core`                       | Tracker-owned core crate; stays in tracker workspace     |
| `torrust-tracker-udp-core`                   | Tracker-owned core crate; stays in tracker workspace     |
| `torrust-tracker-http-core`                  | Tracker-owned core crate; stays in tracker workspace     |
| `torrust-tracker-axum-*` (all server crates) | Tracker-owned server crates; stays in tracker workspace  |

> Workspace renames (this EPIC's current subissues) are independent of extraction ordering —
> a crate can be renamed in-workspace before it is published or extracted.

### Analysis tooling

Four complementary analyses are recommended to assess whether the current package structure
represents coherent bounded contexts:

1. **Dependency graph** — structural coupling: which crates depend on which; detect cycles
   and hotspots. Tools: `cargo metadata`, `cargo-depgraph`, `cargo-modules`, `cargo-deps`.

2. **Semantic domain graph** — conceptual mapping: which crates handle which domain concepts
   (Announce, Scrape, Swarm, Peer, …); identify crates that mix unrelated concerns.

3. **Git co-change graph** — historical coupling: which crates have been modified together
   over time; this often reveals the "real architecture" independent of declared dependencies.
   Tools: `git log`, GitNexus.

4. **Bounded context analysis** — ownership clarity: identify crates that mix concerns
   (e.g. peer validation + database + metrics + protocol parsing in one package).

Recommended pragmatic stack for the baseline analysis:

```text
cargo metadata   →  workspace structure + declared deps
cargo-modules    →  module-level dependency graph
git log          →  co-change history
Graphviz         →  visualization of the above
```

The baseline analysis subissue (SI-01) should pick the tool(s), run them, and commit their
output as artifacts under `docs/issues/open/1669-overhaul-packages/`.

Previously referenced tools (screenshots from CodeScene already in the issue comment):

- [`cargo-depgraph`](https://sr.ht/~jplatte/cargo-depgraph/) — Rust dependency graphs
- [GitNexus](https://github.com/abhigyanpatwari/GitNexus) — Git relationship visualizer
- [CodeScene](https://codescene.io/) — Code quality and hotspot analysis

> **Future consideration — workspace coupling CI check**: Once the baseline coupling analysis
> tool (`contrib/dev-tools/analysis/workspace-coupling/`) is mature and stable, consider
> adding the coupling report generation or a coupling-regression check to CI (e.g.,
> a pre-commit hook or a GitHub Action that fails when new thin dependencies are introduced).
> This would prevent new coupling regressions as the EPIC progresses. Not in scope for the
> current cycle — revisit after the baseline analysis is complete and the tool has proven
> useful.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/open/`
- [ ] Epic spec reviewed and approved by user/maintainer
- [ ] GitHub epic issue already exists (#1669); issue number added to this spec
- [x] Baseline analysis subissue created and linked
- [ ] Subissue statuses kept up to date in the `Active Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] Epic periodically re-evaluated after structural changes (ongoing)

### Progress Log

- 2026-05-15 12:00 UTC - GitHub Copilot - Initial epic spec drafted from issue #1669 body and
  comments.
- 2026-05-15 13:00 UTC - GitHub Copilot - Revised strategy: progressive/iterative approach,
  extraction as first-class action from the start, no fixed phase plan.
- 2026-06-09 20:00 UTC - josecelano - Updated Package Inventory, Desired Package State,
  and dependency lists to reflect completion of SI-18, SI-19, SI-20, SI-22 extractions
  and SI-21 InfoHash migration.
- 2026-10-05 15:53 UTC - GitHub Copilot - Synced the spec with the workspace: marked #1859,
  #1860, #1861, #1864, SI-23 to SI-28, SI-34 and SI-35 as done; replaced `rest-api-core` with
  the #1938 REST API packages; regenerated the dependency lists from `cargo metadata`; recorded
  that the baseline analysis is largely done but not yet tracked in a GitHub issue.
- 2026-10-05 21:07 UTC - Copilot - Added the Pre-publish API checklist (`#[non_exhaustive]`
  audit of public error enums) from issue #2435 and its ADR, with maintainer approval.
- 2026-10-06 08:41 UTC - GitHub Copilot - Applied PR #2441 review feedback: added Details rows
  for the newly listed subissues and SI-29; replaced the publication Yes/No column with the
  latest crates.io version and added the published root `torrust-tracker` crate; marked
  `bittorrent-primitives` as superseded and archived.
- 2026-10-06 09:12 UTC - GitHub Copilot - Stated that the published count excludes
  `bittorrent-primitives`, and marked the repository as archived in the desired-state notes.
- 2026-10-06 10:37 UTC - GitHub Copilot - Created #2446 (SI-01) for the baseline analysis,
  linked it as a subissue, and moved its spec to `docs/issues/open/`.
- 2026-10-06 10:40 UTC - Copilot - Moved the Pre-publish API checklist from Open Questions to
  Delivery Strategy, because it is a decided procedure (PR #2445 review finding F7).
- 2026-10-06 16:05 UTC - Copilot - Created #2454 (mark public error enums `#[non_exhaustive]`
  before first publish), linked as a sub-issue, to apply the Pre-publish API checklist.
- 2026-10-06 16:21 UTC - GitHub Copilot - Completed the baseline (#2446): 2026-10-06 coupling
  report, refreshed README audit and dependency diagram; added three draft subissues from the
  report's findings; marked AC1 done.
- 2026-10-06 20:06 UTC - Copilot - Added Pre-publish API checklist item 4 (a crate whose public
  error enum gained `#[non_exhaustive]` is published with a semver-major bump), per the
  maintainer's decision on a PR #2456 review finding.
- 2026-10-07 08:04 UTC - Copilot - Extended the Pre-publish API checklist lead-in to later
  publishes of a package whose public error API changed, so item 4 applies (PR #2456 review).
- 2026-10-07 14:54 UTC - GitHub Copilot - #2446 closed by PR #2462; its spec moved to
  `docs/issues/closed/` and the Details table and Specs Index now link there.
- 2026-10-07 16:39 UTC - GitHub Copilot - Created #2475 from the coupling-tool draft (finding 3),
  linked it as a sub-issue, and moved its spec to `docs/issues/open/`.
- 2026-10-08 07:02 UTC - GitHub Copilot - Created #2482 from the test-helpers draft (finding 1),
  linked it as a sub-issue, and moved its spec to `docs/issues/open/`.
- 2026-10-08 08:42 UTC - GitHub Copilot - Broadened #2482 to decide how packages share test
  support code (findings 1 and 2), with an inventory of the patterns; folded in the finding 2
  draft (`1669-gate-server-testing-modules-behind-feature`), whose feature gate is now one of
  its options.
- 2026-10-08 12:53 UTC - GitHub Copilot - Converted #2482 into a sub-EPIC at the maintainer's
  request: it decides the rules (one ADR) and then applies them package by package; its
  subissues are tracked in its own EPIC.md, and this EPIC keeps a single row for it.
- 2026-10-14 07:15 UTC - GitHub Copilot - Created #2517 (make the five statistics repositories'
  `stats` lock private) from a finding of the #1348 `udp-core` test work, and linked it as a
  sub-issue.
- 2026-10-14 08:14 UTC - GitHub Copilot - Created #2521 to remove the unused
  `UdpCoreStatsRepository` and `UdpServerStatsRepository` traits left by SI-30 (#1924); found while
  adding `udp-core` tests (#1348). `BanningStats` stays with #2505.
- 2026-10-14 09:44 UTC - GitHub Copilot - Broadened #2521 to also remove the unused
  `statistics::services` modules (`TrackerMetrics`, `get_metrics()`) from `udp-core` and
  `udp-server`.
- 2026-10-14 15:06 UTC - GitHub Copilot - #2517 is done (PR #2527 merged); its spec moved to
  `docs/issues/closed/2517-1669-encapsulate-statistics-repository-state/`.
- 2026-10-14 16:25 UTC - GitHub Copilot - #2521 is done (PR #2529 merged); its spec moved to
  `docs/issues/closed/2521-1669-remove-unused-udp-stats-traits/`.
- 2026-10-14 17:03 UTC - GitHub Copilot - Created #2536 (hide the five statistics repositories'
  read lock and the `Metrics.metric_collection` field), the follow-up recorded in #2517's Out of
  Scope, and linked it as a sub-issue.
- 2026-10-15 17:55 UTC - GitHub Copilot - Started implementing #2536 on branch
  `2536-1669-hide-statistics-repository-read-lock`. The maintainer asked for a root ADR making
  closure-based statistics reads the rule; it is task T9 of the #2536 spec.
- 2026-10-15 19:48 UTC - GitHub Copilot - #2536 implementation and verification are finished on
  its branch (all five repositories, the root ADR, M1 byte-identical to `develop`, pre-push
  checks pass); PR #2545 is open for review.
- 2026-10-16 15:30 UTC - GitHub Copilot - #2536 is done (PR #2545 merged); its spec moved to
  `docs/issues/closed/2536-1669-hide-statistics-repository-read-lock/`.
- 2026-10-19 11:53 UTC - GitHub Copilot - #2475 implementation is on PR #2559: the coupling tool
  now resolves renamed dependencies and custom library names. The corrected
  [2026-10-17 coupling report](workspace-coupling-report-2026-10-17.md) supersedes the
  2026-10-06 report for finding 3 (`review-finding:pr-2559-f7`).
- 2026-10-19 15:33 UTC - GitHub Copilot - #2475 is done (PR #2559 merged); its spec moved to
  `docs/issues/closed/2475-1669-coupling-tool-resolve-lib-names-and-renames/`.
- 2026-10-19 16:16 UTC - GitHub Copilot - Started implementing #2454 on branch
  `2454-1669-mark-public-error-enums-non-exhaustive`. The maintainer's scoping decisions (all
  publishable crates, public reachability only, remove `configuration::Error::Infallible`, one
  `feat(<package>)!:` commit per package) are in the #2454 spec.
- 2026-10-19 16:50 UTC - GitHub Copilot - The maintainer amended ADR 20261005145329 during the
  #2454 T1 review: a public error enum whose variants select different recovery actions stays
  exhaustive, with a doc comment saying why. Pre-publish API checklist item 1 states the exception.
- 2026-10-19 19:57 UTC - GitHub Copilot - #2454 implementation is on PR #2568: 58 public error enums in 16 packages
  are `#[non_exhaustive]`, two stay exhaustive, and `configuration::Error::Infallible` is removed. The
  Pre-publish API checklist links the inventory's per-crate completion record.
- 2026-10-20 11:57 UTC - GitHub Copilot - #2454 is done (PR #2568 merged); its spec moved to
  `docs/issues/closed/2454-1669-mark-public-error-enums-non-exhaustive/`. The next publish of
  `torrust-tracker`, `torrust-tracker-configuration` and `torrust-tracker-primitives` must be a
  semver-major bump (checklist item 4).
- 2026-10-20 16:21 UTC - GitHub Copilot (Claude Opus 5.5) - Promoted the README refresh draft to #2576
  (Update all package READMEs and crates.io metadata before the first publish), linked as a
  subissue. Spec at `docs/issues/open/2576-1669-update-all-package-readmes/ISSUE.md`; blocked on
  #2482 and due before the first publish of any unpublished crate.
- 2026-10-20 17:41 UTC - GitHub Copilot (Claude Opus 5.5) - Created #2583 (First publish of the unpublished
  workspace crates), labelled `Blocked`, and its pre-publish sub-issue #2582 (the
  `axum-health-check-api-server` self dev-dependency that makes `cargo package --workspace` fail),
  both linked as subissues. #2583 publishes the 20 library crates one at a time in dependency order
  after #2482, #2576, #1488 and #1347; its next publish of `configuration` and `primitives` is
  4.0.0, and the tracker release publishes the root crate at 4.0.0.
- 2026-10-20 20:54 UTC - GitHub Copilot - Synced the package catalogs with `cargo metadata --no-deps` (32
  members) on branch `chore/sync-package-catalog-with-workspace`, with no GitHub issue by the
  maintainer's choice. The root `AGENTS.md` catalog is the canonical list: it gained
  `e2e-tools`, `persistence-benchmark`, `rest-api-application`, `rest-api-protocol` and a table
  of the seven `contrib/dev-tools/` members, and names `packages/tracker-client` as
  `torrust-tracker-client-lib`. `docs/packages.md` gained `udp-server` and `e2e-tools`;
  `packages/AGENTS.md` now links both catalogs instead of keeping a partial copy. The #2576 spec
  counts are corrected to 32 members and seven `contrib/dev-tools/` members. The
  catalog-accuracy acceptance criterion is left open because it applies after each change.
- 2026-10-21 07:44 UTC - GitHub Copilot (Claude Opus 5.5) - Promoted the client-extraction draft to #2594
  (Extract the `torrust-tracker-client` console client to a standalone repository), linked as a
  subissue, labelled `Blocked` and marked blocked by #2583 on GitHub: it needs
  `torrust-tracker-udp-protocol`, `torrust-tracker-http-protocol` and `torrust-tracker-client-lib`
  on crates.io, so it is the last item of this EPIC. Spec at
  `docs/issues/open/2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md`.
- 2026-10-21 09:51 UTC - GitHub Copilot - #2582 implemented on branch
  `2582-1669-remove-health-check-self-dev-dependency`: the health check API server crate no longer
  dev-depends on itself, so `cargo package --workspace --no-verify` packages all 32 members. The
  same command now runs in the new `Workspace Packaging` job of `testing.yaml` and, with
  `--allow-dirty`, in `pre-push.sh` (maintainer decisions in the #2582 spec). Pull request pending.
- 2026-10-21 10:02 UTC - GitHub Copilot - #2582 implementation is on PR #2601.
- 2026-10-21 11:25 UTC - GitHub Copilot - #2582 is done (PR #2601 merged); its spec moved to
  `docs/issues/closed/2582-1669-remove-health-check-self-dev-dependency/`. The `Workspace Packaging`
  CI job now exists on `develop`; the maintainer plans to make it a required status check.
- 2026-11-10 12:33 UTC - AI assistant (Claude Code, #2482 close-out) - Sub-EPIC #2482 is DONE: its nine subissues (#2618, #2628, #2645, #2670, #2681, #2699, #2724, #2745, #2757) are merged and closed, and its acceptance criteria are ticked with evidence (AC8: the 2026-11-09 coupling report has nine `optional (testing)` edges and no `testing` feature in a `default` chain). Its spec moved to `docs/issues/closed/2482-1669-reorganize-shared-test-support/` and the links here, in #2576, #2583, the ADR and the closed specs were updated. The #2482 row and checklist box are `DONE`; #2576 is no longer blocked by #2482 (its `Blocked` label is removed separately, by the maintainer). The maintainer closes issue #2482.
- 2026-11-11 08:59 UTC - Claude (Sonnet 5.5, #2576 close-out) - #2576 is DONE: PR #2812 merged 2026-11-11 08:23 UTC, issue closed, spec archived to `docs/issues/closed/2576-1669-update-all-package-readmes/`. Nothing was published. The remaining order is #2583 (first publish), then #2594. The last review of PR #2812 (review 5850042659) left eight findings, mostly audit and retrospective wording, unaddressed at the merge.
- 2026-11-18 09:47 UTC - Claude Code (Claude Fable 5.2) - The maintainer decided on 2026-11-18 that the
  EPIC #1347 prerequisite of the first publish (#2583) is per crate: a crate may be published once
  its own unit-testing coverage was overhauled in EPIC #1347, and this EPIC no longer waits for
  EPIC #1347 to close as a whole. The #2583 spec tracks the gate per crate ("Testing (#1347)"
  column: 6 crates met, `core` open, 13 without a sub-issue) and lists four pending maintainer
  decisions (its Open Questions OQ1-OQ4, including whether the EPIC #1488 prerequisite also becomes
  per crate). #2594 needs `http-protocol`, `udp-protocol` and `client-lib` published; none has a
  #1347 sub-issue yet. No status changed: #2583 and #2594 stay `BLOCKED`.
- 2026-11-21 13:27 UTC - Claude Code (Claude Fable 5.2) - EPIC #1488 (shutdown overhaul) closed on
  2026-11-19 08:07 UTC (close-out PR #2951), so prerequisite 3 of the first publish (#2583) is met.
  The #2583 spec records it, lists what EPIC #1488 changed for publishing, and marks its open
  question OQ2 moot (not decided). No status changed: #2583 and #2594 stay `BLOCKED` on the other
  prerequisites of #2583 (prerequisite 5, the per-crate testing gates and its open questions OQ1,
  OQ3 and OQ4).

## Acceptance Criteria

Because this EPIC is ongoing, acceptance criteria are defined per cycle, not for the
entire EPIC at once. The EPIC is considered healthy (not stale) when:

- [x] The baseline analysis is merged and the dependency graph is up to date.
- [ ] Every clearly independent package either has an open extraction subissue or a recorded
      decision explaining why extraction was deferred.
- [ ] the `docs/packages.md` Package Catalog is accurate after each change.
- [ ] Every completed subissue includes automated and manual verification evidence.
- [ ] The EPIC spec is reviewed and updated after each significant structural change.

### Acceptance Verification

| AC ID | Status | Evidence                                 |
| ----- | ------ | ---------------------------------------- |
| AC1   | DONE   | #2446: [2026-10-06 coupling report](workspace-coupling-report-2026-10-06.md), [README audit](readme-audit.md), [dependency diagram](../../../media/packages/dependencies-workspace-packages.md) |
| AC2   | TODO   | {per-candidate issue or decision record} |
| AC3   | TODO   | {PR link per structural change}          |
| AC4   | TODO   | {per-subissue links}                     |
| AC5   | TODO   | {spec PR link per re-evaluation}         |

## Risks and Trade-offs

- **Extraction execution cost**: Deciding to extract a package is easy; the actual work
  (new repo, CI, publish pipeline, downstream dependency updates) is non-trivial. Scope each
  extraction subissue carefully and do not start one without a clear owner.
- **Documentation drift**: READMEs and `docs/packages.md` updated early may drift if
  structural changes follow. Accept this; a quick second-pass update is cheaper than waiting
  for all decisions to be made before writing any docs.
- **Extraction paralysis**: The progressive approach works only if extractions actually
  happen. Avoid endless analysis — if a package is obviously independent, open the subissue.
- **Tooling lock-in**: CodeScene is a third-party SaaS. Prefer capturing its insights in
  committed documents rather than creating a workflow dependency on external tooling.
- **EPIC staleness**: An open-ended EPIC can quietly go stale. The re-evaluation triggers
  (new package added, package split, etc.) defined in the Delivery Strategy are the
  safeguard against this.

## References

- Design decisions log: [`DECISIONS.md`](DECISIONS.md) — considered-and-discarded options; source material for a future repo-level ADR
- EPIC issue: <https://github.com/torrust/torrust-tracker/issues/1669>
- Relates to: <https://github.com/torrust/torrust-tracker/issues/1659> (Release v4.0.0-rc.1)
- Package architecture: [`docs/packages.md`](../../../packages.md)
- Package diagrams: [`docs/media/packages/`](../../../media/packages/)
- CodeScene screenshots: <https://github.com/torrust/torrust-tracker/issues/1669#issuecomment-4010991467>
- `cargo-depgraph`: <https://sr.ht/~jplatte/cargo-depgraph/>
- GitNexus: <https://github.com/abhigyanpatwari/GitNexus>
- CodeScene: <https://codescene.io/>
