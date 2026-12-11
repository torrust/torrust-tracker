---
semantic-links:
  skill-links:
    - create-adr
    - update-dependencies
    - release-new-version
    - release-workspace-package
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - Cargo.toml
    - .github/workflows/testing.yaml
    - .claude/skills/update-dependencies/SKILL.md
    - .claude/skills/release-new-version/SKILL.md
    - .claude/skills/release-workspace-package/SKILL.md
    - docs/release-process/tracker.md
    - docs/release-process/workspace-packages.md
    - "issue #2183"
---

<!-- skill-link: create-adr -->

# Adopt a Calendar-Based MSRV Policy

## Scope

Repository-level. The decision sets the one `rust-version` value in `[workspace.package]` that the
root package and every workspace member inherit, it binds packages that are published
independently, and it adds a job to a shared workflow. Under the
[ADR placement rule](20260830124000_place_adrs_by_decision_scope.md) that is a root decision, even
though the manifest change touches one file.

## Description

The Minimum Supported Rust Version (MSRV) of this workspace was set by its dependency tree. The
edition-2024 migration moved `rust-version` from `1.72` to `1.85` because edition 2024 needs 1.85
([issue #1778](../issues/closed/1778-migrate-to-rust-edition-2024/ISSUE.md)). The next evaluation
moved it to `1.88` because below it `cargo update` downgraded several dependencies
([issue #1787](../issues/closed/1787-evaluate-msrv-bump/ISSUE.md)). In both cases the workspace
asked its dependencies what the floor had to be.

That has costs:

- Nobody who builds this software can predict when the floor moves, or by how much.
- A third-party crate decides the schedule.
- Every raise is argued from scratch, with its own evaluation and its own record.
- Between raises the MSRV-aware resolver (resolver 3, the default of edition 2024) silently holds
  back every dependency whose newest release needs a newer Rust, and with it its fixes.

Issue #1787 deferred a split policy to be applied after the `bittorrent-*` crates are extracted:
the application would follow "a recent stable" and each library "the lowest floor that compiles".
Neither is a number until someone picks one.

The floor was also not enforced: no workflow built the workspace on the declared `rust-version`.

Who builds this software matters for the answer. The users the maintainers know of are operators
who run the whole tracker, from the published container image or from source, normally on a
dedicated server; installing a recent toolchain costs them little. Not all workspace packages are
published yet, and no external consumer of the published ones is known.

## Agreement

### The rule

The workspace `rust-version` is the newest stable Rust release that was published at least three
months before the day the pin is computed.

A release is a minor release, `1.N`, and its publication date is the date of `1.N.0`. Point
releases do not count, and the pin has no patch component. Three months are calendar months: a
release published on day D of a month qualifies from day D of the third month after it. When that
month has no day D, the release qualifies from the last day of that month: a release published on
30 November qualifies from the last day of February.

1. **The floor is computed, not negotiated.** It is a function of the calendar and the Rust release
   history. No dependency requirement, feature wish or reviewer preference enters it.
2. **The floor only rises.** A recomputation can yield a value lower than the pin only after a
   security raise (point 6); the pin then stays until the calendar value reaches or passes it.
3. **Recomputation moments.** The floor is recomputed at every release of the tracker, at every
   release of a workspace package, and in every maintenance pass that touches dependencies or the
   toolchain. A recomputation that yields the pin, or a lower value, is a no-op. The rule names
   these moments; it does not require the pin to equal the calendar value on every day, or on the
   day something is published. Between two of them the pin can lag behind the calendar value. A
   lower floor is still a floor the workspace builds on, which the MSRV job verifies, and the next
   recomputation raises it.
4. **Recording a raise.** A raise is recorded with the old floor, the new floor and this policy as
   the reason, in every place that applies: the message of the commit that changes `rust-version`
   (every raise has it); the notes of the GitHub release of the next tracker release; and, for a
   workspace package, which has no GitHub release, the changelog entry of its next release when the
   package keeps a changelog. Each published package version also carries its floor in the
   `rust-version` field that crates.io shows. A raise is not a semver-breaking change and does not by itself
   require a major version of any package: the rule is published, so a raise is the announced
   behaviour, as is common in the Rust ecosystem. A raise needs no ADR of its own.
5. **Dependencies do not move the floor.** A dependency that needs more than the floor is held at
   its newest floor-compatible release, which the resolver does by itself, or it is replaced.
6. **Security exception.** When a published security advisory affects a dependency and no fixed
   release of it is compatible with the floor, the pin may be raised early, to the lowest release
   that admits the fix. The raise is recorded as in point 4, with the advisory identifier. The pin
   is not lowered afterwards.
7. **Held dependencies are visible.** Every maintenance pass that touches dependencies lists what
   the floor holds back, with `cargo update --dry-run --ignore-rust-version`, and reports the list.
   The list is the evidence for judging the window.
8. **Reconsidering the window.** The window is reconsidered when the workspace packages are
   published and have known external consumers, or when the list of held dependencies shows that
   three months is too long or too short. Changing it needs a new ADR that supersedes this one.

### Computation

Applied on 2026-12-11, the day the pin was raised:

| Release | Published  | At least three months old on 2026-12-11 |
| ------- | ---------- | --------------------------------------- |
| 1.98.0  | 2026-08-20 | Yes, and the newest such release        |
| 1.99.0  | 2026-10-01 | No                                      |
| 1.100.0 | 2026-11-12 | No                                      |

The rule yields **1.98**. The dates come from the GitHub releases API for `rust-lang/rust`, read
on 2026-12-11 (`gh api 'repos/rust-lang/rust/releases?per_page=20'`). From 2027-01-01, three
months after 1.99.0, the rule yields 1.99.

To recompute: list the `1.N.0` releases with their dates, take the newest one whose date is at
least three calendar months before today, and compare it with `rust-version` in the root
`Cargo.toml`.

### Enforcement

The `msrv` job in `.github/workflows/testing.yaml` reads `rust-version` from the root `Cargo.toml`,
installs exactly that toolchain, and runs
`cargo check --locked --workspace --all-targets --all-features`. The manifest is the only place
that holds the number. The job checks that the workspace compiles on the floor with the committed
`Cargo.lock`; it does not run the tests, the formatter or the lints there, which the `stable` and
`nightly` jobs cover.

A raise is more than the manifest edit. Clippy reads `rust-version` and only suggests a
replacement the floor supports, so a raise can enable lints that were silent before: run
`linter clippy` and fix what it reports in the commit of the raise. Two documents repeat the
number and are updated in that commit: the Project Overview of `AGENTS.md` and the Rust Toolchain
step of the `setup-dev-environment` skill.

### Alternatives Considered

| Alternative                                            | Why not                                                                                                                                                                              |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A. Dependency-driven floor, the status quo             | Unpredictable in timing and size, and a third party sets the schedule. This produced `1.88`.                                                                                          |
| B. Track the latest stable release                     | No time for a regression in a fresh release to be fixed in a point release, and every build fails on the day the pin moves until the toolchain is updated. It holds no dependency, which is its merit. |
| C. A fixed number of releases behind the latest        | At the six-week cadence it is the calendar rule stated in a unit builders do not plan in.                                                                                            |
| D. A pinned floor changed only by explicit decision    | The status quo renamed: a negotiation for every raise.                                                                                                                               |
| E. Per-class split, application and libraries          | Two undefined targets instead of one computed number, with discovery and enforcement for each crate. This is the policy issue #1787 deferred.                                        |
| F. Newest stable at least one year old                 | The policy of the sibling `torrust/torrust-index`. Too long here: it protects consumers on old toolchains that nobody has observed, while the resolver holds dependencies back for up to a year. |
| G. Newest stable at least three months old, **chosen** | Predictable, computable by anyone, independent of dependency churn, the same for the application and the libraries. Short enough that dependencies are rarely held, with a buffer of about two releases. |

### Consequences

- `rust-version` rises from `1.88` to `1.98`, and from now on it moves at about every Rust
  release, roughly every six weeks.
- A toolchain at most three months old keeps building the workspace. The one exception is after a
  security raise, when the floor can be newer than that until the calendar value catches up.
- A consumer on an older toolchain can no longer build. This is accepted for the users described
  above, and point 8 names when it is reconsidered.
- The floor can still hold a dependency back. The held list of point 7 shows it on every
  maintenance pass, and point 6 covers a held security fix.
- The committed `Cargo.lock` is resolved for the floor, so the released binary and the container
  image use the held dependency versions too, although they are built with a current toolchain.
- The window differs from the one-year window of `torrust/torrust-index`. Aligning the two is a
  decision for that repository.
- The recomputation depends on documented steps: they are in the `update-dependencies` skill, the
  tracker release process and the workspace package release process.
- This policy supersedes the split policy that issue #1787 deferred until the extraction of the
  `bittorrent-*` crates (issue #1669). An extracted crate takes the rule with it.

## Date

2026-12-11

## References

- Earlier floor raises: [#1778](../issues/closed/1778-migrate-to-rust-edition-2024/ISSUE.md),
  [#1787](../issues/closed/1787-evaluate-msrv-bump/ISSUE.md)
- [Adopt independent package versioning](20260629000000_adopt_independent_package_versioning.md)
- [Adopt sccache for CI bare builds](20260612000000_adopt_sccache_for_ci_bare_builds.md)
- [Cargo: the `rust-version` field](https://doc.rust-lang.org/cargo/reference/rust-version.html)
- [Cargo: resolver versions](https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions)
