---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 1669
github-issue: 2583
spec-path: docs/issues/open/2583-1669-first-publish-of-workspace-crates/ISSUE.md
branch: "2583-1669-first-publish-of-workspace-crates-spec"
related-pr: null
last-updated-utc: "2026-12-30 23:06"
semantic-links:
  skill-links:
    - create-issue
    - release-new-version
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/release-new-version/SKILL.md
    - .github/workflows/deployment-packages.yaml
    - .github/workflows/deployment.yaml
    - "issue #1669"
    - "issue #2454"
    - "issue #2482"
    - "issue #2576"
    - "issue #2582"
    - "issue #1488"
    - "issue #1347"
    - "issue #3457"
    - docs/issues/open/1669-overhaul-packages/EPIC.md
    - docs/issues/open/1347-overhaul-packages-testing/EPIC.md
    - docs/issues/closed/2482-1669-reorganize-shared-test-support/EPIC.md
    - docs/issues/closed/2576-1669-update-all-package-readmes/ISSUE.md
    - docs/issues/open/3457-license-text-in-publishable-packages/ISSUE.md
    - docs/issues/closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md
    - docs/issues/closed/2454-1669-mark-public-error-enums-non-exhaustive/error-enum-inventory.md
    - docs/adrs/20260629000000_adopt_independent_package_versioning.md
    - docs/release-process/workspace-packages.md
    - Cargo.toml
---

<!-- skill-link: create-issue -->

# Issue #2583 - First publish of the unpublished workspace crates

Parent EPIC: #1669 (Overhaul: Packages).

## Goal

Publish every publishable library crate of the workspace that is not yet on crates.io, one crate at
a time and in dependency order, at the end of EPIC #1669. Publish the next version of the library
crates that are already on crates.io in the same order, with the semver-major bumps they owe. The
root `torrust-tracker` crate and the console client are published elsewhere (see
[Decisions](#maintainer-decisions)).

## Background

The [independent versioning ADR](../../../adrs/20260629000000_adopt_independent_package_versioning.md)
says every publishable workspace crate is published to crates.io on its own, through
`deployment-packages.yaml`, and that the tracker release (`deployment.yaml`) publishes only the
root `torrust-tracker` crate. Most workspace crates have never been published, so nothing outside
this repository can depend on them, and the console client cannot be extracted (its library
dependencies must be on crates.io first).

### Maintainer Decisions

The maintainer decided on 2026-10-20:

| Question                         | Decision                                                                                                                                                             |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tracking                         | One tracking issue with a per-crate checklist in dependency order (leaves first). No sub-issue per crate; a crate that needs real pre-publish work gets its own sub-issue, linked from the checklist. |
| When                             | One crate at a time, at the end of EPIC #1669, after the API overhaul. This issue is opened now and stays `Blocked` until its prerequisites are met.                |
| First version of unpublished crates | `0.1.0`, their current value; no bump.                                                                                                                            |
| Root `torrust-tracker`           | Out of scope. The next tracker application release (`deployment.yaml`, `release-new-version` skill) publishes it, with the semver-major bump it owes.               |
| Version-bump pull requests       | One small pull request per crate whose version changes, right before that crate's publish.                                                                          |
| Console client `torrust-tracker-client` | Not published here. Its first publish comes from its own repository in the client-extraction issue.                                                          |
| crates.io owners                 | `josecelano` and `da2ce7`, as for the four published workspace crates.                                                                                              |
| Crates kept unpublished          | None beyond the ten `publish = false` members.                                                                                                                      |
| Other prerequisites              | EPIC #1488 (shutdown overhaul) must close first. Met: it closed on 2026-11-19 (see [EPIC #1488 closed](#epic-1488-closed)). The EPIC #1347 (package testing) part of this row was replaced on 2026-11-18 by a per-crate testing gate (see below). |
| `cargo package` failure          | Fix it in its own sub-issue (P1, #2582), created together with this issue.                                                                                                  |
| Stale publish docs               | Fix them in this issue before the first publish (T2).                                                                                                                |

The maintainer decided on 2026-11-18:

| Question                  | Decision                                                                                                                                                                                                 |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| EPIC #1347 prerequisite   | Per crate, not EPIC-wide. A crate may be published once its own unit-testing coverage was overhauled in EPIC #1347. This issue no longer waits for EPIC #1347 to close as a whole.                        |
| Tracking the testing gate | Per crate in this spec: the "Testing (#1347)" column of the [Per-Crate Checklist](#per-crate-checklist).                                                                                                 |

What follows from this decision, without any new decision:

- Publishing stays in dependency order. A crate can be published when its own testing gate is met
  **and** every crate it depends on or dev-depends on is `PUBLISHED`. A crate whose testing gate is
  met still waits for every dependency and dev-dependency that is not `PUBLISHED`.
- The other prerequisites did not change (see [Open Questions](#open-questions) OQ2 and OQ3).
- T2 (publish procedure check) was never blocked by EPIC #1347 and is still not blocked.

State on 2026-11-18 (EPIC #1347 `Subissues` table and the GitHub state of each sub-issue); only the
`primitives` bullet was updated since: on 2026-11-19 for EPIC #2912, and on 2026-11-21 because
prerequisite 3 is met. On 2026-12-09 `http-protocol` moved to the open bullet when #3192 was
created:

- **Testing gate met** (the crate's #1347 sub-issues are closed): `primitives` (#2824, #2876), `udp-core`
  (#1348), `http-core` (#1349), `axum-http-server` (#2136, #2140), `udp-server` (#2149, #2283),
  `axum-rest-api-server` (#2637) and `core` (#2902).
- **Testing sub-issue open** (not closed): `http-protocol` (#3192).
- **No #1347 sub-issue yet** (12 crates): `events`, `udp-protocol`,
  `rest-api-protocol`, `configuration`, `swarm-coordination-registry`, `client-lib`,
  `rest-api-application`, `rest-api-client`, `axum-server`, `test-helpers`,
  `rest-api-runtime-adapter` and `axum-health-check-api-server`.
- `primitives` (level 0, no workspace dependencies) is the only crate whose testing gate and
  dependency gate are both met. The five other crates with a met testing gate all depend on crates
  without one. `primitives` still waits for prerequisite 5 (prerequisite 3 is met since
  2026-11-19), and EPIC #2912 (remove source
  locations from errors) requires its SI-2 (#2914) to land before `primitives` 4.0.0 is
  published. PR #2955 implemented SI-2 and was merged on 2026-11-19, so this constraint is met; its breaking change is
  listed under "Semver bumps owed". That constraint comes from EPIC #2912; it is not a prerequisite decided in this issue.
- The client extraction (#2594) needs `http-protocol`, `udp-protocol` and `client-lib` published
  (rows 3, 4 and 8). `http-protocol` has an open #1347 sub-issue (#3192); `udp-protocol` and
  `client-lib` have none. The three depend only on each other, so meeting their testing gate is
  the shortest path to unblock #2594.

### EPIC #1488 closed

EPIC #1488 (shutdown overhaul) closed on 2026-11-19 08:07 UTC with its close-out PR #2951; the
follow-up PRs #2960 and #2967 (review audit of PR #2951) are merged. Prerequisite 3 is met for
every crate. Checked on GitHub and on `develop` on 2026-11-21. No crate's status changed: every
row stays `BLOCKED` on the other prerequisites.

What EPIC #1488 changed that is known to matter for publishing. This is not a full API diff of
the EPIC; T4 checks each crate again before its publish:

- **Published checklist crates.** SI-20 (#2668, PR #2678) added the public field
  `Configuration::application` to `torrust-tracker-configuration`, with the public
  `v3_0_0::application` and `v3_0_0::shutdown` modules. Every field of `Configuration` is public
  and the struct is not `#[non_exhaustive]`, so the new field is a breaking change: for the 4.0.0
  release notes of row 6. SI-21 (#2697, PR #2720) added the public `Readiness` type to
  `torrust-tracker-primitives` (row 1; additive).
- **Legacy shutdown API.** SI-18 (#2751) deprecated the legacy `Halted` shutdown API and SI-19
  (#2801) removed it. They moved the workspace to `torrust-server-lib` 0.5.0 and then 0.6.0 (an
  external crate, not a checklist row).
- **Error variants.** SI-25 (#2844, PR #2858) removed nine unused public error variants, three
  each from `axum-http-server` (`Error`), `axum-rest-api-server` (`Error`) and `udp-server`
  (`UdpError`). The maintainer decided on no version bump: the three crates stay `0.1.0` and the
  removal goes into the release notes of their first publish (rows 17, 18 and 20).
- **No checklist crate changed.** SI-26 (#2845, PR #2870) consolidated the shutdown supervisors
  without changing the public API of a checklist crate. Its public changes are in the root crate
  (out of scope here).
- **Root crate and one new member.** SI-28 (#2847, PR #2911) added `app::run_until_shutdown_signal`
  to the root crate (out of scope here) and the test-only crate
  `torrust-tracker-hung-component-tracker` (`packages/hung-component-tracker`). It is
  `publish = false`, so it is not a checklist row.

### Open Questions

Pending maintainer decisions, raised by the 2026-11-18 decision. They are not decided here; until
they are, the spec keeps the stricter reading (noted in each question). OQ2 is moot since
2026-11-19 and needs no decision; OQ1, OQ3 and OQ4 are still pending.

| ID  | Question | Until decided |
| --- | -------- | ------------- |
| OQ1 | Does every publishable crate need its own #1347 testing sub-issue, or can a small crate meet the gate with a recorded coverage review and no new tests? | A crate without a closed #1347 sub-issue does not meet the gate (`NONE` in the checklist). |
| OQ2 | Does the EPIC #1488 prerequisite also become per crate (only the crates whose API the shutdown overhaul changes), or does it stay EPIC-wide? (Asked on 2026-11-18, when EPIC #1488 was still open.) **Moot (2026-11-21), not decided:** EPIC #1488 closed on 2026-11-19, so prerequisite 3 is met for every crate under either reading. | Nothing to decide: prerequisite 3 is met. |
| OQ3 | Does prerequisite 5 (the rest of EPIC #1669's API work is done, so this is the last publishing step) stay as it is, or become per crate too? | As written: prerequisite 5 applies to every crate. |
| OQ4 | `test-helpers` is already published (3.0.0) and is a dev-dependency of six checklist crates and of the root crate. What is its testing gate? | Same as OQ1: not met. This blocks the six checklist crates that dev-depend on it. |

### Facts checked on 2026-10-20

> **Stale on 2026-11-18; T4 owns the update.** `cargo metadata --no-deps` on `develop` now lists 35
> workspace members, 13 with `publish = false` (still 22 publishable). On 2026-11-21 it lists 36
> and 14 (still 22 publishable). The `publish = false` members added since 2026-10-20 include
> `torrust-tracker-hung-component-tracker`, a test-only crate from EPIC #1488 (SI-28, #2847). `primitives` is `3.1.0`
> locally (3.0.0 on crates.io) and `axum-health-check-api-server` is `0.2.0`, while the checklist
> says `0.1.0`. `test-helpers` now depends only on `configuration`. Six crates list themselves as
> a path-only dev-dependency (no `version`) to enable their `testing` feature. The facts and the
> checklist's dependency and version columns below are kept as checked on 2026-10-20.

- **Publishable crates.** `cargo metadata --no-deps` lists 32 workspace members. 22 have no
  `publish = false`. The other 10 (`e2e-tools`, `persistence-benchmark`,
  `torrent-repository-benchmarking` and the seven `contrib/dev-tools/` members) are never published.
- **crates.io.** 4 of the 22 are published, all at 3.0.0 and owned by `josecelano` and `da2ce7`:
  `torrust-tracker`, `torrust-tracker-configuration`, `torrust-tracker-primitives` and
  `torrust-tracker-test-helpers`. The other 18 names return `404` from
  `https://crates.io/api/v1/crates/<name>`, so nobody else has taken them. The crates already
  extracted from this workspace (`torrust-clock`, `torrust-metrics` and others) are owned by
  `josecelano` only.
- **Local versions.** The 18 unpublished crates are `0.1.0`. `configuration`, `primitives` and
  `test-helpers` are `3.0.0`, the same number as their published version; the root crate is
  `3.0.0-develop`.
- **Dependencies.** Every path dependency between workspace crates also has a `version`
  requirement, and none points to a `publish = false` crate. `test-helpers` 3.0.0 on crates.io
  depends only on `configuration`; the local `test-helpers` also depends on `client-lib`,
  `http-protocol`, `primitives` and `udp-protocol`.
- **Dev-dependencies must be published first.** `cargo package` resolves dev-dependencies that
  have a `version` requirement against the registry, so a crate's workspace dev-dependencies must
  be on crates.io before it. A path-only dev-dependency (no `version`) would be removed from the
  published manifest instead.
- **Packaging check.** `cargo package --workspace --no-verify` (stable Rust toolchain, cargo
  1.99.0) packages crates in dependency order and fails on
  `torrust-tracker-axum-health-check-api-server`:

  ```text
  error: failed to prepare local package for uploading

  Caused by:
    no matching package named `torrust-tracker-axum-health-check-api-server` found
    location searched: crates.io index
    required by package `torrust-tracker-axum-health-check-api-server v0.1.0 (.../packages/axum-health-check-api-server)`
  ```

  The crate lists itself as a dev-dependency (inherited from before the #1816 rename), so it can
  only be packaged once it is already published. With that line removed locally, the same command
  packages all 32 members; the only warnings are missing metadata on `publish = false` dev tools.
  Removing the self dev-dependency is real pre-publish work, so it gets its own sub-issue (P1, #2582).
  `cargo package -p <crate> --no-verify` on a single unpublished crate fails until its workspace
  dependencies are on crates.io; that is expected and is why the order below matters.

### Semver bumps owed

[Pre-publish API checklist](../../open/1669-overhaul-packages/EPIC.md#pre-publish-api-checklist)
item 4: a crate whose public error enum gained `#[non_exhaustive]` since its last publish gets a
semver-major bump. #2454 marked such enums in `torrust-tracker`, `torrust-tracker-configuration`
and `torrust-tracker-primitives` (see its
[per-crate completion record](../../closed/2454-1669-mark-public-error-enums-non-exhaustive/error-enum-inventory.md#per-crate-completion)),
and removed `configuration::Error::Infallible`. `torrust-tracker-test-helpers` probably owes one
too after #2482. The 18 unpublished crates owe nothing: their first publish starts their history.
The root crate's major bump (3.0.0 to 4.0.0) is recorded here for the tracker release that
publishes it.

Breaking changes already in `torrust-tracker-primitives` for its 4.0.0 release notes, besides
the `#[non_exhaustive]` marks of #2454:

- #2914 (SI-2 of EPIC #2912): `peer::ParsePeerRoleError::InvalidPeerRole` and
  `peer::IdConversionError::{NotEnoughBytes, TooManyBytes}` no longer have a `location` field, and
  their messages no longer end in a source path. The `InvalidPeerRole` message changed from
  `invalid param x in <path>:<line>:<column>` to `invalid peer role "x", expected "seeder" or
  "leecher"`.

Breaking changes in `torrust-tracker-configuration` for its 4.0.0 release notes, besides the
`#[non_exhaustive]` marks of #2454, the removal of `Error::Infallible` and the public field
`Configuration::application` that SI-20 (#2668) added (see
[EPIC #1488 closed](#epic-1488-closed)):

- #2917 (SI-5 of EPIC #2912): the `source` of `Error::{UnableToProcessExplicitConfigFile,
  UnableToLoadFromEnvironmentVariable, UnableToLoadFromConfigFile, ConfigError}` changes type from
  `LocatedError<'static, dyn std::error::Error + Send + Sync>` to
  `Box<dyn std::error::Error + Send + Sync>`, and the messages no longer end in a source path
  (`<path>:<line>:<column>`). The crate no longer depends on `torrust-located-error`, and
  `From<figment::Error> for Error` no longer captures the caller location.

Removed by #2918 (SI-6 of EPIC #2912): the `torrust-located-error` crate leaves the workspace.
`torrust-tracker-client-lib` removes its dependency on it and the `From<Error> for DynError` impl
of `udp::Error`; it is unpublished (0.1.0), so it owes no bump and its first publish starts without
the dependency. No published crate depends on `torrust-located-error` any more.

## Prerequisites

The first publish of a crate starts only when all of these hold. Prerequisites 1, 2, 3 and 5
apply to every crate; prerequisites 4, 6 and 7 are per crate, so crates become publishable at
different times, always in dependency order (every dependency and dev-dependency first):

1. **#2482 is closed.** The test-support reorganisation can change public APIs (server
   `testing`/`environment` modules, `test-helpers`, `Mock*` types in `tracker-core`), change
   dev-dependencies, and add crates. Crates are published with their final API and dependency
   graph.
2. **#2576 is merged.** crates.io shows each published version's README and `Cargo.toml` metadata
   and they cannot be changed without a new release. #2576 states it must merge before the first
   publish of any unpublished crate.
3. **EPIC #1488 (shutdown overhaul) is closed.** It changed the server environments and shutdown
   API of the server crates. **Met:** it closed on 2026-11-19 (see
   [EPIC #1488 closed](#epic-1488-closed)).
4. **Per crate: its EPIC #1347 testing gate is met.** The crate's own unit-testing coverage was
   overhauled in EPIC #1347 (package testing): its #1347 sub-issues are closed. The gate is tracked
   in the "Testing (#1347)" column of the [Per-Crate Checklist](#per-crate-checklist). EPIC #1347
   does not need to be closed as a whole (maintainer decision of 2026-11-18). What meets the gate
   for a crate without a sub-issue, and for `test-helpers`, is pending
   ([Open Questions](#open-questions) OQ1 and OQ4).
5. **The rest of EPIC #1669's API work is done**, so this is the EPIC's last publishing step.
6. **Per crate:** the
   [Pre-publish API checklist](../../open/1669-overhaul-packages/EPIC.md#pre-publish-api-checklist)
   is satisfied, and any pre-publish sub-issue linked from the crate's checklist row is closed.
7. **Per crate: #3457 is closed**, that is, its implementation pull request is merged and not only
   its specification, for `torrust-tracker-swarm-coordination-registry`,
   `torrust-tracker-client-lib` and `torrust-tracker-rest-api-client`. Every publishable package
   carries the full text of the license its `Cargo.toml` declares, and these three do not yet
   (see the [#3457 specification](../3457-license-text-in-publishable-packages/ISSUE.md)). A
   published version cannot be changed, so a crate published without its license text stays
   without it until its next release (maintainer decision of 2026-12-30, Q2 of that
   specification). The commit a crate is published from holds the license files: `LICENSE`, and for
   the two LGPL crates also `LICENSE-GPL`.

## Scope

### In Scope

- Checking the checklist again when the prerequisites are met (crate set, dependency order, names,
  versions, packaging check, testing gates). #2482 and #1488 changed some of them while they were open;
  both are now closed. #1347 can still change them.
- Bringing the package publish procedure up to date before the first publish (T2).
- For each crate whose version changes: a small pull request that sets its version and every
  dependent's `version` requirement, right before its publish.
- Publishing each crate through `deployment-packages.yaml`, one at a time, in dependency order
  (every dependency and dev-dependency first), with a signed `pkg/<crate>/v<semver>` tag.
- Checking each publish on crates.io and docs.rs, including that the README links #2576 recorded
  as pending (each crate's own docs.rs page) now resolve.
- Making `josecelano` and `da2ce7` the crates.io owners of each newly published crate.
- Opening a sub-issue for each crate that needs real pre-publish work, and linking it from the
  checklist.

### Out of Scope

- Publishing the root `torrust-tracker` crate. The next tracker application release publishes it
  (`deployment.yaml`, `release-new-version` skill) with its owed bump to 4.0.0, after every crate
  in this checklist is published.
- Publishing the console client `torrust-tracker-client` and extracting it to its own repository
  (the client-extraction issue, blocked by this one because `client-lib`, `http-protocol` and
  `udp-protocol` must be on crates.io first).
- Changing any crate's public API, README or metadata beyond the version number (sub-issues,
  #2482 and #2576 own those changes).
- The ten `publish = false` members.
- Publishing a crate twice; a fix after publish is a new patch or minor version.

## Per-Crate Checklist

Order is dependency order, leaves first, counting normal, build and dev-dependencies between
workspace crates (it matches the order `cargo package --workspace` used). Crates in the same level
do not depend on each other and can go in any order within the level. The row and level numbers
only present that order: a crate waits for the crates it depends on or dev-depends on, not for
every crate in an earlier row or level. "Depends on" and
"Dev-depends on" drop the `torrust-tracker-` prefix. The root crate (level 9) is not listed: it
depends on 15 of these crates and is published by the tracker release after all of them.

Status values: `TODO`, `BLOCKED`, `IN_PROGRESS`, `PUBLISHED`, `DEFERRED`.

"Testing (#1347)" is the crate's testing gate (prerequisite 4), checked on 2026-11-18 against the
EPIC #1347 [`Subissues` table](../1347-overhaul-packages-testing/EPIC.md#subissues) and GitHub:

- `MET`: the crate's #1347 sub-issues are closed.
- `OPEN`: the crate has a #1347 sub-issue that is not closed.
- `NONE`: the crate has no #1347 sub-issue. What meets its gate is pending (OQ1; OQ4 for
  `test-helpers`).

How the rows of that table are counted: a crate's sub-issues are the rows about that package's
own tests, which are its "add tests", test-review and coverage rows and their test-support
follow-ups (#2876 for `primitives`). A bug found by the test work (#2838) and the coverage-tooling
rows (#2222, #2301, #2361) belong to no crate and do not count.

A `MET` gate alone does not unblock a row: every crate in its "Depends on" and "Dev-depends on"
columns must be `PUBLISHED` first, and prerequisites 1, 2, 3, 5, 6 and, for its three crates, 7 must hold. Update the column
when a #1347 sub-issue is created or closed; EPIC #1347 owns the sub-issues themselves.

| Order | Level | Crate | Depends on | Dev-depends on | Testing (#1347) | Version to publish | Pre-publish notes | Status |
| ----- | ----- | ----- | ---------- | -------------- | --------------- | ------------------ | ----------------- | ------ |
| 1 | 0 | `torrust-tracker-primitives` | - | - | `MET`: [#2824](../../closed/2824-1347-add-tests-primitives/ISSUE.md) and [#2876](../../closed/2876-1347-peer-id-test-helper/ISSUE.md) closed | 4.0.0 | Published 3.0.0. Major owed (#2454). EPIC #2912 requires #2914 (SI-2) to land before 4.0.0 is published: met, PR #2955 merged on 2026-11-19. | BLOCKED |
| 2 | 0 | `torrust-tracker-events` | - | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | `RecvError` stays exhaustive on purpose (#2454 E1). | BLOCKED |
| 3 | 0 | `torrust-tracker-http-protocol` | - | - | `OPEN`: [#3192](../3192-1347-add-tests-http-protocol/ISSUE.md) | 0.1.0 | Blocks the client extraction. | BLOCKED |
| 4 | 0 | `torrust-tracker-udp-protocol` | - | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | `RequestParseError` stays exhaustive on purpose (#2454 E2). Blocks the client extraction. | BLOCKED |
| 5 | 0 | `torrust-tracker-rest-api-protocol` | - | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | - | BLOCKED |
| 6 | 1 | `torrust-tracker-configuration` | primitives | - | `NONE`: no sub-issue (OQ1) | 4.0.0 | Published 3.0.0. Major owed (#2454; `Error::Infallible` removed). EPIC #2912 requires #2917 (SI-5) to land before 4.0.0 is published. | BLOCKED |
| 7 | 1 | `torrust-tracker-swarm-coordination-registry` | events, primitives | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | License text added by the implementation of #3457 (prerequisite 7). | BLOCKED |
| 8 | 1 | `torrust-tracker-client-lib` | http-protocol, udp-protocol | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | LGPL license links fixed by #2576. License texts added by the implementation of #3457 (prerequisite 7). Blocks the client extraction. | BLOCKED |
| 9 | 1 | `torrust-tracker-rest-api-application` | primitives, rest-api-protocol | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | - | BLOCKED |
| 10 | 1 | `torrust-tracker-rest-api-client` | rest-api-protocol | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | LGPL license links fixed by #2576. License texts added by the implementation of #3457 (prerequisite 7). | BLOCKED |
| 11 | 2 | `torrust-tracker-axum-server` | configuration | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | - | BLOCKED |
| 12 | 2 | `torrust-tracker-test-helpers` | client-lib, configuration, http-protocol, primitives, udp-protocol | - | `NONE`: no sub-issue (OQ1, OQ4) | 4.0.0 (probably) | Published 3.0.0. Major probably owed after #2482; decided in T4 against the published API. Dev-dependency of 6 crates below and of the root crate. | BLOCKED |
| 13 | 2 | `torrust-tracker-client` | client-lib, http-protocol, udp-protocol | - | - | - | Console CLI. Not published here: its first publish comes from its own repository in the client-extraction issue. | DEFERRED |
| 14 | 3 | `torrust-tracker-core` | configuration, events, primitives, swarm-coordination-registry | test-helpers | `MET`: [#2902](../../closed/2902-1347-add-tests-tracker-core/ISSUE.md) closed | 0.1.0 | #2482, which could change its `Mock*` types, is closed. #3095 breaks `PeerKey` with no version bump, for the release notes of this first publish: `PeerKey::valid_until` is an `Option<KeyExpiry>` (new `KeyExpiry` and `ExpiryTooLate`), so no `PeerKey` can expire after `MAX_KEY_EXPIRY`, and an expiry keeps whole seconds. Upgrade note: a stored `valid_until` above 8210266876799 now fails the key load (`MalformedDatabaseRecord`): a private tracker does not start and `GET /api/v1/keys/reload` fails. Repair the row before upgrading (`UPDATE keys SET valid_until = <seconds> WHERE key = '<key>'`) or remove it (`DELETE FROM keys WHERE key = '<key>'`). On MySQL, `keys` and `key` are reserved words: quote them (``UPDATE `keys` SET valid_until = <seconds> WHERE `key` = '<key>'`` and ``DELETE FROM `keys` WHERE `key` = '<key>'``). | BLOCKED |
| 15 | 4 | `torrust-tracker-http-core` | configuration, core, events, http-protocol, primitives, swarm-coordination-registry | test-helpers | `MET`: [#1349](../../closed/1349-1347-add-tests-http-core/ISSUE.md) closed | 0.1.0 | - | BLOCKED |
| 16 | 4 | `torrust-tracker-udp-core` | configuration, core, events, primitives, swarm-coordination-registry, udp-protocol | - | `MET`: [#1348](../../closed/1348-1347-add-tests-udp-core/ISSUE.md) closed | 0.1.0 | - | BLOCKED |
| 17 | 5 | `torrust-tracker-axum-http-server` | axum-server, configuration, core, http-core, http-protocol, primitives, swarm-coordination-registry | client-lib, test-helpers | `MET`: [#2136](../../closed/2136-1347-add-tests-axum-http-server/ISSUE.md) and [#2140](../../closed/2140-1347-review-axum-http-server-integration-tests/ISSUE.md) closed | 0.1.0 | #2482 and EPIC #1488 changed its public `testing`/`environment` module; both are closed. EPIC #1488 SI-25 (#2844) removed three unused public `Error` variants with no version bump: for the release notes of this first publish. | BLOCKED |
| 18 | 5 | `torrust-tracker-udp-server` | client-lib, configuration, core, events, primitives, swarm-coordination-registry, udp-core, udp-protocol | test-helpers | `MET`: [#2149](../../closed/2149-1347-add-focused-udp-server-package-tests/ISSUE.md) and [#2283](../../closed/2283-1347-increase-udp-server-package-coverage/ISSUE.md) closed | 0.1.0 | #2482 and EPIC #1488 changed its public `testing`/`environment` module; both are closed. EPIC #1488 SI-25 (#2844) removed three unused public `UdpError` variants with no version bump: for the release notes of this first publish. | BLOCKED |
| 19 | 6 | `torrust-tracker-rest-api-runtime-adapter` | configuration, core, http-core, primitives, rest-api-application, rest-api-protocol, swarm-coordination-registry, udp-core, udp-server | - | `NONE`: no sub-issue (OQ1) | 0.1.0 | - | BLOCKED |
| 20 | 7 | `torrust-tracker-axum-rest-api-server` | axum-server, configuration, core, http-core, primitives, rest-api-application, rest-api-client, rest-api-protocol, rest-api-runtime-adapter, swarm-coordination-registry, udp-core, udp-server | rest-api-client, test-helpers | `MET`: [#2637](../../closed/2637-1347-add-tests-axum-rest-api-server/ISSUE.md) closed | 0.1.0 | #2482 and EPIC #1488 changed its public `testing`/`environment` module; both are closed. EPIC #1488 SI-25 (#2844) removed three unused public `Error` variants with no version bump: for the release notes of this first publish. | BLOCKED |
| 21 | 8 | `torrust-tracker-axum-health-check-api-server` | axum-server, configuration, primitives | axum-http-server, axum-rest-api-server, test-helpers, udp-server | `NONE`: no sub-issue (OQ1) | 0.1.0 | The self dev-dependency is removed (sub-issue P1, #2582, closed). Its four workspace dev-dependencies go first. | BLOCKED |

### Pre-Publish Sub-Issues

| ID | Crate | Work | Issue | Status |
| -- | ----- | ---- | ----- | ------ |
| P1 | `torrust-tracker-axum-health-check-api-server` | Remove the self dev-dependency. Its tests pass without it (checked 2026-10-20: 3 unit and 8 integration tests). | [#2582](../../closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md) | DONE |

## Per-Crate Publish Procedure

For each crate, in dependency order (every dependency and dev-dependency first), follow
[Publishing a Workspace Package](../../../release-process/workspace-packages.md#publishing-a-workspace-package)
(the `deployment-packages.yaml` path), as updated by T2. In short, without repeating that
document:

1. Confirm its testing gate is `MET` in the "Testing (#1347)" column (check the sub-issue state
   on GitHub again), every crate it depends on or dev-depends on is `PUBLISHED` in this checklist
   and indexed on crates.io, and its pre-publish sub-issues are closed.
2. If its version changes, open a small pull request to `develop` that sets it and every
   dependent's `version` requirement, and wait for the merge.
3. `cargo package -p <crate>` passes (it now resolves its dependencies from crates.io).
4. Push `releases/pkg/<crate>/v<semver>` from `develop`; `deployment-packages.yaml` tests and
   publishes it. Then push the signed `pkg/<crate>/v<semver>` tag.
5. For a new crate, add the missing one of `josecelano` and `da2ce7` with
   `cargo owner --add <login> <crate>`; the account behind the publishing token becomes the first
   owner.
6. Check the crate page on crates.io (version, README, metadata, license, owners) and its docs.rs
   build, then set the row to `PUBLISHED` with the date and add a Progress Log entry.

## Architectural Decisions

- Related ADRs:
  [`20260629000000_adopt_independent_package_versioning.md`](../../../adrs/20260629000000_adopt_independent_package_versioning.md)
  (independent versions, one crate per publish, branch and tag conventions) and
  [`20261005145329_return_result_only_for_concretely_fallible_public_apis.md`](../../../adrs/20261005145329_return_result_only_for_concretely_fallible_public_apis.md)
  (the error-API rules behind the Pre-publish API checklist).
- ADRs to create: none known.

## Design and Ownership Review

Not applicable: release work, no runtime code.

## Bug-Fix Process

Not applicable to this issue. The `cargo package` failure is fixed in sub-issue P1.

## Regression Test Strategy

Not applicable: no runtime behaviour changes. Each publish is checked by `cargo package`, the
`deployment-packages.yaml` test job, and the crates.io and docs.rs checks below.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Open pre-publish sub-issue P1 | #2582 created with this issue on 2026-10-20, linked to #1669 and to its checklist row. It does not wait for the prerequisites. |
| T2 | TODO | Bring the publish procedure up to date | Not blocked. The release-process spec #2808 already fixed the pre-publish defects: the `pkg/...` push from `torrust/main` is gone, the tag is created on the published commit, and the `release-new-version` crate list and every-package version bump are gone. What remains for this issue is to confirm the procedure in `docs/release-process/workspace-packages.md` fits the first publish (publish order, and each crate's version together with its dependents' `version` requirements in one commit), and to fix any gap found there. |
| T3 | BLOCKED | Wait for the prerequisites | For every crate: #2482 closed (done), #2576 merged (done), #1488 closed (done, 2026-11-19), the rest of the EPIC's API work done (pending). Per crate: its "Testing (#1347)" gate `MET` and its dependencies `PUBLISHED`; #2582 closed (done) before row 21; #3457 closed by its implementation pull request, and the license files in the commit each crate is published from (pending), before rows 7, 8 and 10. EPIC #1347 does not need to close as a whole. |
| T4 | BLOCKED | Check the checklist again | Re-run the checks in "Facts checked" (crate set, order, crates.io names, versions, `cargo package --workspace --no-verify`) and update the checklist; record them in `manual-verification-evidence.md`. Decide the `test-helpers` version against its published 3.0.0 API. |
| T5 | BLOCKED | Publish each crate in dependency order | One crate at a time with the per-crate procedure; each row `PUBLISHED` with date and evidence. Dependency order means every dependency and dev-dependency first, not row or level order. A crate is published when its own gates are met; the task does not wait for every crate's testing gate before the first publish. |
| T6 | BLOCKED | Hand over | Tell the client-extraction issue (#2594) that `client-lib`, `http-protocol` and `udp-protocol` are published, and the next tracker release that every library crate is published and the root crate owes 4.0.0. |
| T7 | BLOCKED | Verify and review acceptance criteria | Automatic checks and manual scenarios recorded; acceptance criteria re-reviewed. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | P1 issue number in this spec and the EPIC | One `docs(issues)` commit. |
| T2 | Publish procedure in `docs/release-process/workspace-packages.md` and the `release-new-version` skill | One `docs(release)` commit, in its own pull request. |
| T4 | Checklist check and evidence | One `docs(issues)` commit. |
| T5 | One crate's version and its dependents' `version` requirements | One `chore(<package>)` commit in a pull request for that crate. |
| T5 | One crate's row set to `PUBLISHED`, with evidence | One `docs(issues)` commit per crate. |
| T7 | Final evidence and acceptance review | One `docs(issues)` commit. |

Every commit is a signed Conventional Commit. Publishing itself creates no commit; it pushes a
release branch and a signed tag.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/1669-first-publish-of-workspace-crates/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] #2482 and #1488 closed and #2576 merged before the first publish (all three are done; #1488 closed on 2026-11-19); each crate's #1347 testing gate `MET` before that crate's publish (pending, so this box stays open)
- [ ] Implementation completed (every checklist row `PUBLISHED` or `DEFERRED` with a reason)
- [ ] Automatic verification completed (`linter all`, `cargo package`, `deployment-packages.yaml` runs)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [ ] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-10-20 17:20 UTC - GitHub Copilot (Claude Opus 5.5) - Drafted the spec from the maintainer's
  2026-10-20 publishing decisions. Checked `cargo metadata` (22 publishable crates, 4 on
  crates.io), the crates.io API (the 18 other names are free), the dependency order including
  dev-dependencies, and `cargo package --workspace --no-verify` (fails only on the
  `axum-health-check-api-server` self dev-dependency; proposed sub-issue P1).
- 2026-10-20 17:37 UTC - GitHub Copilot (Claude Opus 5.5) - Applied the maintainer's answers (see
  Maintainer Decisions): first versions stay `0.1.0`; the root crate and the console client are out
  of scope; one pull request per version bump; owners `josecelano` and `da2ce7`; #1488 and #1347
  added as prerequisites; P1 drafted with this issue; T2 fixes the stale publish procedure.
  Corrected the member count to 32 (10 with `publish = false`).
- 2026-10-20 17:41 UTC - GitHub Copilot (Claude Opus 5.5) - The maintainer approved this spec and P1 and
  chose a CI packaging check for P1. Created #2583 (labels `task`, `packages`, `Blocked`) and P1 as
  #2582 (labels `Bug`, `packages`), linked both as subissues of #1669, and moved both specs to
  `docs/issues/open/` for one spec-only PR on branch
  `2583-1669-first-publish-of-workspace-crates-spec`.
- 2026-10-21 07:44 UTC - GitHub Copilot (Claude Opus 5.5) - The client-extraction issue is #2594, blocked by this
  issue on GitHub. With the maintainer's approval, T6 and the References name it and link its
  spec instead of the removed draft.
- 2026-11-11 12:34 UTC - Claude Code (Claude Sonnet 5.5) - PR torrust/torrust-tracker#2825 (issue #2808) re-scoped T2 to what the release-process spec #2808 left (the `torrust/main` push, the old step 6 and the `release-new-version` crate list were fixed there).
- 2026-11-18 09:47 UTC - Claude Code (Claude Fable 5.2) - Applied the maintainer's 2026-11-18 decision:
  the EPIC #1347 prerequisite is per crate (see Maintainer Decisions). Prerequisite 4, T3, T5, the
  procedure's step 1, AC7 and the workflow checkpoint changed; the checklist gained the
  "Testing (#1347)" column, filled from the EPIC #1347 `Subissues` table and the GitHub state of
  each sub-issue (6 crates `MET`, `core` `OPEN`, 13 `NONE`). Four questions are recorded as pending
  maintainer decisions (Open Questions OQ1-OQ4). Noted, without fixing them, the "Facts checked on
  2026-10-20" items that are stale on `develop` (T4 owns the update). Spec-only change; no crate's
  status changed.
- 2026-11-18 10:22 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of PR torrust/torrust-tracker#2935
  (audit: `docs/pr-reviews/pr-2935-review/PR-REVIEW.md`). "Checklist order" now reads "dependency
  order (every dependency and dev-dependency first)" in the prerequisites, the scope, the procedure
  and T5; the `primitives` state line and rows 1 and 6 name the EPIC #2912 constraints (#2914,
  #2917); row 1 lists #2876 and the column legend says how EPIC #1347 rows are counted; row 12 says
  six crates and the root crate; the dependency wait is stated in terms of `PUBLISHED`.
- 2026-11-18 18:56 UTC - Claude Code (Claude Opus 5.5) - Issue #2914 (SI-2 of EPIC #2912) recorded
  its breaking change of `primitives` under "Semver bumps owed", for the 4.0.0 release notes (T5 of
  its spec). No crate's status changed.
- 2026-11-19 07:41 UTC - Claude Code (Claude Opus 5.5) - Review of PR torrust/torrust-tracker#2955 (finding F3): the `primitives` state line no longer gives SI-2 as `TODO`; it and row 1 name PR #2955, which implements #2914.
- 2026-11-19 09:36 UTC - Claude Code (Claude Opus 5.5) - Close-out of #2914: PR #2955 merged on 2026-11-19, so the `primitives` state line and row 1 say the EPIC #2912 SI-2 constraint is met. No crate's status changed.
- 2026-11-19 10:18 UTC - Claude Code (Claude Opus 5.5) - Review of PR torrust/torrust-tracker#2965 (finding F1): the introduction of the state list says that only the `primitives` bullet changed since 2026-11-18.
- 2026-11-21 13:27 UTC - Claude Code (Claude Fable 5.2) - Recorded that EPIC #1488 closed on 2026-11-19
  08:07 UTC (close-out PR #2951; follow-ups #2960 and #2967 merged), checked on GitHub and
  `develop`. Prerequisite 3 is met; the decision row, T3, the workflow checkpoint, AC7, the
  `primitives` state line, two risks and the notes of rows 17, 18 and 20 say so, and a new
  "EPIC #1488 closed" section lists what the EPIC changed for publishing. OQ2 is marked moot, not
  decided. The stale-facts note gained the 2026-11-21 member count (36, 14 `publish = false`).
  Spec-only change; no crate's status changed and #2583 stays `Blocked` (prerequisite 5, the
  per-crate testing gates, #2917 before `configuration` 4.0.0, and OQ1, OQ3 and OQ4).
- 2026-11-21 15:24 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of PR torrust/torrust-tracker#2990
  (audit: `docs/pr-reviews/pr-2990-review/PR-REVIEW.md`). The "EPIC #1488 closed" section also lists
  SI-20 (`configuration`, breaking) and SI-21 (`primitives`, additive), says it is not a full API
  diff, and says SI-26 changed the root crate's public API, not a checklist crate's. Row 14 says
  #2482 is closed. Four sentences were reworded (OQ2, the "Other prerequisites" row, the In Scope
  bullet and the "Stale order" risk). No crate's status changed.
- 2026-11-23 13:32 UTC - Claude Code (Claude Sonnet 5.5) - Issue #2917 (SI-5 of EPIC #2912, PR torrust/torrust-tracker#3001) recorded its breaking change of `configuration` under "Semver bumps owed", for the 4.0.0 release notes (T3 of its spec), and the list now also names the SI-20 field `Configuration::application`. No crate's status changed.
- 2026-11-23 21:27 UTC - Claude Code (Claude Sonnet 5.5) - Issue #2918 (SI-6 of EPIC #2912) recorded under "Semver bumps owed" that the `torrust-located-error` crate leaves the workspace; `torrust-tracker-client-lib` is unpublished, so no bump is owed.
- 2026-12-09 16:22 UTC - Claude Code (Opus 5.5) - EPIC #1347 created the `http-protocol` testing sub-issue #3192 (PR torrust/torrust-tracker#3193): its "Testing (#1347)" cell is now `OPEN` and the state list counts 12 crates with no sub-issue. The client-extraction prerequisite says `http-protocol` has an open sub-issue. Its status stays `BLOCKED`.
- 2026-12-30 18:54 UTC - Claude Code (Claude Fable 5.2) - Added prerequisite 7 (per crate): #3457 is merged before `swarm-coordination-registry`, `client-lib` and `rest-api-client` are published, because those three packages do not carry the text of their declared license yet. Maintainer decision of 2026-12-30, recorded as Q2 of the #3457 specification, whose spec-only pull request makes this edit. Rows 7, 8 and 10, T3 and AC7 name it. No crate's status changed.
- 2026-12-30 19:08 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of PR torrust/torrust-tracker#3459 (audit: `docs/pr-reviews/pr-3459-review/PR-REVIEW.md`, F1). Prerequisite 7 now says that #3457 is closed by its implementation pull request, not only that its specification is merged, and that the published commit holds the license files. This corrects the wording "#3457 is merged" of the entry of 2026-12-30 18:54 UTC. Rows 7, 8 and 10, T3 and AC7 use the same condition.
- 2026-12-30 22:58 UTC - Claude Code (Claude Fable 5.2) - Review round 2 of PR torrust/torrust-tracker#3459 (audit finding F3): T3 and AC7 now also say that the commit each of the three crates is published from holds its license files, as prerequisite 7 does. The entry of 2026-12-30 19:08 UTC said that T3 and AC7 used the same condition as prerequisite 7; until this change they named only the merge of the implementation.
- 2026-12-30 23:06 UTC - Claude Code (Claude Fable 5.2) - Review round 3 of PR torrust/torrust-tracker#3459 (audit finding F5): the license-file part of AC7 applies to each of the three crates that was published, so a crate that AC1 allows to be `DEFERRED` does not fail AC7.

## Acceptance Criteria

- [ ] AC1: Every checklist crate is `PUBLISHED` on crates.io at the version in its row, or
      `DEFERRED` with a recorded reason and owner.
- [ ] AC2: Crates were published one at a time, each after every crate it depends on or
      dev-depends on.
- [ ] AC3: `torrust-tracker-configuration` and `torrust-tracker-primitives` were published with a
      semver-major bump, and `torrust-tracker-test-helpers` with the bump decided in T4.
- [ ] AC4: Each published crate has a signed `pkg/<crate>/v<semver>` tag and a successful
      `deployment-packages.yaml` run.
- [ ] AC5: Each published crate's crates.io page shows the #2576 README and metadata, its docs.rs
      build succeeded, and its README's docs.rs link resolves.
- [ ] AC6: Each newly published crate is owned on crates.io by `josecelano` and `da2ce7`.
- [ ] AC7: No crate was published before #2482 and #1488 closed and #2576 merged, nor before its
      own #1347 testing gate was `MET`, nor, for the three crates of prerequisite 7, before the
      implementation of #3457 merged; each of the three that was published (a `DEFERRED` crate is
      not counted) was published from a commit that holds its license files. (The first part holds: all three are done, #1488 since
      2026-11-19, and this issue has published no crate yet. The testing-gate part is checked per
      crate.)
- [ ] AC8: The package publish procedure in `docs/release-process/workspace-packages.md` and the
      `release-new-version` skill match the ADR and both workflows before the first publish (T2).
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all` for each spec and evidence commit.
- `cargo package --workspace --no-verify` (stable Rust toolchain) at T4, and
  `cargo package -p <crate>` (with verification) before each publish.
- The `deployment-packages.yaml` test and publish jobs for each crate.
- `cargo build --workspace` and `cargo test --doc --workspace` after each version-bump commit.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario                          | Human-oriented command/steps                                                                                                       | Expected Result                                                                 | Status  | Evidence                                     |
| -- | --------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ------- | -------------------------------------------- |
| M1 | Check again before the first publish | Run the "Facts checked" commands again: `cargo metadata --no-deps`, `curl https://crates.io/api/v1/crates/<name>` for each crate, `cargo package --workspace --no-verify` | Checklist matches the tree; every unpublished name is still free; packaging passes | BLOCKED | `manual-verification-evidence.md` section V1 |
| M2 | Each crate as a crates.io user sees it | After each publish open `https://crates.io/crates/<crate>` and `https://docs.rs/<crate>`; check version, README, license, owners (`cargo owner --list <crate>`) | Matches the checklist row and AC5/AC6                                           | BLOCKED | `manual-verification-evidence.md` section V2 |
| M3 | Use a published crate from outside the workspace | In a scratch crate outside the repository, `cargo add <crate>@<version>` for a leaf (`torrust-tracker-udp-protocol`) and a top crate (`torrust-tracker-core`), then `cargo build` | Builds from crates.io alone                                                     | BLOCKED | `manual-verification-evidence.md` section V3 |

Notes:

- Manual verification is mandatory even when automated checks pass.
- Record the toolchain for each command (for example `stable Rust toolchain` for `cargo package`).
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned. The crates.io name check is a `curl` loop recorded in the evidence.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | TODO                   |          |
| AC8   | TODO                   |          |

## Risks and Trade-offs

- **Irreversible.** A published version cannot be changed or deleted, only yanked. Mitigation: the
  prerequisites, a `cargo package` check per crate, and one crate at a time.
- **Stale order.** The checklist dates from 2026-10-20. #2482 and #1488 are now closed, and #1488
  added one `publish = false` crate. #1347 can still add crates or change dependencies. Mitigation: T4 checks the checklist again before the first publish.
- **Publishing spread over time.** With a per-crate testing gate the workspace stays partly
  published for longer, and a crate published early can still change before its dependents are
  published, which costs it a new version. Mitigation: dependency order, and prerequisite 5
  still applies to every crate (OQ3 decides whether that stays). Prerequisite 3 is met.
- **Long tail.** 20 publishes, one at a time, can take days; crates.io also rate-limits how many new
  crates one account can publish in a short time. Mitigation: nothing depends on publishing fast;
  the checklist records where the work stopped.
- **Half-published workspace.** If a crate fails mid-way, its dependents wait. Mitigation: the
  failing crate gets a sub-issue; crates already published stay valid.
- **Name squatting.** The 18 names are free today but not reserved. Mitigation: T4 re-checks them;
  reserving them early would publish placeholder crates, which this issue does not do.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory.
- If no retrospective is needed, add a concise progress-log entry explaining why.
- Independent reviewers record results in `agent-review-reports.md` using
  `docs/templates/AGENT-REVIEW-REPORTS.md`.

## References

- Parent EPIC: #1669, [`EPIC.md`](../../open/1669-overhaul-packages/EPIC.md)
- Prerequisites: #2482
  ([`EPIC.md`](../../closed/2482-1669-reorganize-shared-test-support/EPIC.md)), #2576
  ([`ISSUE.md`](../../closed/2576-1669-update-all-package-readmes/ISSUE.md)), #1488
  ([`EPIC.md`](../../closed/1488-overhaul-tracker-shutdown/EPIC.md)), #1347
  ([`EPIC.md`](../../open/1347-overhaul-packages-testing/EPIC.md))
- Semver input: #2454
  ([error enum inventory](../../closed/2454-1669-mark-public-error-enums-non-exhaustive/error-enum-inventory.md))
- Pre-publish sub-issue: #2582
  ([`ISSUE.md`](../../closed/2582-1669-remove-health-check-self-dev-dependency/ISSUE.md))
- Blocks: #2594, the client extraction
  ([`ISSUE.md`](../2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md))
- Procedure: [`docs/release-process/workspace-packages.md`](../../../release-process/workspace-packages.md#publishing-a-workspace-package);
  the root crate's tracker release: `release-new-version` skill
- Cargo reference: [Publishing on crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html)
