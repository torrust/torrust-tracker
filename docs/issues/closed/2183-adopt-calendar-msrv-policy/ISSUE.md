---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 2183
spec-path: docs/issues/closed/2183-adopt-calendar-msrv-policy/ISSUE.md
branch: "2183-adopt-calendar-msrv-policy"
related-pr: 3226
last-updated-utc: "2026-12-14 09:43"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - Cargo.toml
    - AGENTS.md
    - .github/workflows/testing.yaml
    - .claude/skills/setup-dev-environment/SKILL.md
    - .claude/skills/update-dependencies/SKILL.md
    - .claude/skills/release-new-version/SKILL.md
    - docs/release-process/tracker.md
    - docs/release-process/workspace-packages.md
    - .claude/skills/release-workspace-package/SKILL.md
    - docs/adrs/index.md
    - docs/issues/closed/1787-evaluate-msrv-bump/ISSUE.md
    - docs/issues/closed/1778-migrate-to-rust-edition-2024/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #2183 - Adopt a calendar-based MSRV policy

## Goal

Replace the workspace's dependency-driven Minimum Supported Rust Version with a computed one: `rust-version` becomes the newest stable Rust release published at least three months before the day the pin is computed, recorded as a repository-wide ADR, enforced by a continuous-integration job that reads the manifest, and recomputed at the maintenance moments the policy names.

## Background

The workspace has raised its floor twice in recorded history, and neither number was chosen. The edition-2024 migration moved `rust-version` from `1.72` to `1.85` because edition 2024 was stabilised in Rust 1.85 and would not compile below it ([1778-migrate-to-rust-edition-2024/ISSUE.md](../../closed/1778-migrate-to-rust-edition-2024/ISSUE.md)). The following evaluation moved it from `1.85` to `1.88` on the explicit ground that 1.88 was "the minimum floor that avoids `cargo update` regressions on the current lockfile": below it, `cargo update` downgraded bollard, tonic, testcontainers, serde_with, time and ureq ([1787-evaluate-msrv-bump/ISSUE.md](../../closed/1787-evaluate-msrv-bump/ISSUE.md)). In both cases the workspace asked its dependency tree what the floor had to be and wrote the answer into the manifest.

That has three costs.

The first is unpredictability for downstream builders. This workspace publishes crates, independently per package, and ships a tracker that operators build from source; distributions freeze a toolchain and operators often pin one. A floor that can move whenever an unrelated crate publishes a release gives those builders nothing to plan against, neither the timing of the next raise nor its size.

The second is that the schedule belongs to third parties. A single dependency deciding to use a newly stabilised feature moves this workspace's floor for no benefit to this workspace, and the floor then sits higher than anything in the first-party sources requires. The 1.88 raise is precisely that: the sources needed 1.85 for edition 2024, and 1.88 came from `time`.

The third is that every raise is argued from scratch. With no rule, each bump needs its own evaluation, its own review and its own record. Issue #1787 is that negotiation written down, and it ended by deferring the actual policy question to a follow-up.

The dependency-driven floor also conflates two questions that have separate answers. "Which toolchains do we promise to support?" is a compatibility commitment to whoever builds this software. "Which dependency versions can we resolve?" is a build-time selection problem, and Cargo already solves it: the workspace root package declares `edition = "2024"` and no explicit `resolver`, so Cargo uses resolver version 3, the MSRV-aware resolver, which selects the newest dependency versions compatible with the declared `rust-version`. A dependency that wants a newer toolchain is a reason to select an older release of that dependency, not a reason to move the promise. The 1.88 rationale reads as a resolution argument used to settle a compatibility question.

There is a second reason to settle this now. Issue #1787 deferred a split policy to be applied after the `bittorrent-*` crates are extracted ([#1669](https://github.com/torrust/torrust-tracker/issues/1669)): the tracker application would track a recent stable release, while each extracted library would carry the lowest floor that compiles it. That split assumes the two crate classes need different answers, and it inherits the problem it was meant to solve. "A recent stable release" is undefined until someone picks one, and "the lowest floor that compiles" is discovered from the dependency tree, which is the status quo applied per crate instead of per workspace, with per-crate discovery and per-crate enforcement to pay for. A calendar floor answers both classes with one computed number: contributors and the application are never obstructed by a floor at least three months old, because development happens on current stable or nightly; and an extracted library gets a bounded, published promise external consumers can plan against, which an undefined "recent stable" and a discovered minimum are not. A crate extracted from this workspace then carries the rule with it rather than a number, and the single `rust-version.workspace = true` inheritance across the root package and all 30 workspace members stays intact.

The length of the window follows from who builds this software today. The users the maintainers know of are operators who run the whole tracker, from the container image this repository publishes or from source, normally on a dedicated server, and for them installing a recent toolchain costs little. Not all workspace packages are published yet, and no external consumer of the ones that are is known. A long window would therefore protect an audience nobody has observed, and the workspace would pay for it continuously: the MSRV-aware resolver holds every dependency whose newest release needs a toolchain newer than the floor, and many widely used crates raise their own floor faster than once a year. An earlier version of this specification chose one year; the maintainer shortened it to three months on 2026-12-11, because held dependencies had already become a recurring cost under the dependency-driven `1.88` floor and a one-year window would make them the normal state. Three months is about two Rust releases: enough for a regression in a fresh release to be found and fixed in a point release, and enough for contributors and runners not to need the newest toolchain on the day it ships. The ADR records the conditions for reconsidering the window, which the rule below gives: published workspace packages with known external consumers, or a list of held dependencies that shows three months is too long or too short.

Finally, the promise is currently unenforced. No workflow builds this workspace on the declared floor: every job in `.github/workflows/` installs `stable` or `nightly` through `dtolnay/rust-toolchain`, and no workflow mentions the pin at all. `rust-version` is therefore an assertion that nothing checks, and it can drift out of truth without any run turning red. The sibling `torrust-index` repository already runs the enforcing job this workspace lacks, reading the value out of `Cargo.toml` so the manifest stays the single source.

## Scope

### In Scope

- Record the calendar rule, its computation, the alternatives considered, and its consequences as a repository-wide ADR in `docs/adrs/`.
- Raise `[workspace.package] rust-version` in the root `Cargo.toml` to the value the rule computes on the day the change lands, and record the lockfile evidence for that raise.
- Add an MSRV job to `.github/workflows/testing.yaml` that reads `rust-version` from `Cargo.toml`, installs exactly that toolchain, and runs the workspace build checks on it.
- Update every live prose statement of the MSRV so none disagrees with the manifest, and replace the deferred split-policy note in `AGENTS.md` with the rule and a pointer to the ADR.
- Document the recomputation procedure at the maintenance moments the policy names, in the `update-dependencies` skill and in the release processes of the tracker and of the workspace packages, so the recomputation actually happens rather than depending on someone remembering the ADR.

### Out of Scope

- Changing the Rust edition. The workspace stays on edition 2024; the floor and the edition are independent, and a calendar floor will never fall below the edition's own requirement.
- Extracting `bittorrent-*` crates or any other package. This issue makes the extraction's MSRV question answerable in advance; it does not perform the extraction, and it does not introduce per-package floors.
- Changing dependency versions beyond whatever the resolver selects on its own. No `cargo update` is run for the purpose of this issue, and no dependency is added, removed, held, or replaced here.
- Fixing any pre-existing finding of the unused-dependency check. A plain `cargo machete` run already exits `1` on the `develop` baseline, reporting `torrust-tracker` in `packages/e2e-tools/Cargo.toml` and `torrust-tracker-client-lib` in `packages/test-helpers/Cargo.toml`. This change adds no dependency, so that result must be unchanged; those two findings are a separate condition and are not resolved here.
- Pinning a toolchain for local development. No `rust-toolchain.toml` is introduced; contributors keep building on current stable or nightly, and the container image keeps tracking the upstream `rust:slim-trixie` tag.
- Backfilling the floor's history. The closed specifications that recorded `1.72`, `1.85` and `1.88` are records of what the floor was when those decisions were made and are left as written.
- Upgrading `derive_more` or removing the `clippy::redundant_field_names` allowances whose comments and reasons call its locked release "MSRV-compatible". After the raise that release may become upgradable and the allowances removable; that is a follow-up candidate, and those comments are an expected category of the AC5 sweep here.

## Architectural Decisions

- Related ADRs: [`docs/adrs/20260830124000_place_adrs_by_decision_scope.md`](../../../adrs/20260830124000_place_adrs_by_decision_scope.md) determines the collection; [`docs/adrs/20260629000000_adopt_independent_package_versioning.md`](../../../adrs/20260629000000_adopt_independent_package_versioning.md) establishes that publishable packages are released independently, which makes the floor a published promise rather than an internal setting; [`docs/adrs/20260612000000_adopt_sccache_for_ci_bare_builds.md`](../../../adrs/20260612000000_adopt_sccache_for_ci_bare_builds.md) governs caching for bare builds in `testing.yaml` and therefore constrains the new job's shape.
- Related records that are not ADRs: the edition-2024 migration and the two floor raises are recorded as issue specifications, not decision records, so this issue's ADR is the first ADR the workspace has on its MSRV.
- ADRs to create: one root ADR, `docs/adrs/{YYYYMMDDHHMMSS}_adopt_calendar_based_msrv_policy.md`.

The decision is repository-wide. It sets one value in `[workspace.package]` that every member inherits, it binds packages that are published independently, and it constrains a shared workflow; under the placement ADR that is a root decision, not one owned by any extractable package, even though the immediate manifest change touches a single file.

The ADR states the rule, shows the computation as a dated table, restates the alternatives below with the reason each is rejected for this workspace, and records the consequences: the raise itself, how a raise is versioned and recorded, the enforcement job, the guaranteed forward compatibility window, the security exception, the list of held dependencies, and the supersession of the split policy deferred by #1787. It also names the recomputation moments and the condition for reconsidering the window, so a reader who finds only the ADR learns when the number is expected to move and when the rule itself may change.

### The rule

The workspace `rust-version` is the newest stable Rust release that was published at least three months before the day the pin is computed.

A release here is a minor release, `1.N`, and its publication date is the date of `1.N.0`. Point releases do not enter the computation, and the pin is written without a patch component. Three months are calendar months: a release published on day D of a month qualifies from day D of the third month after it. When that month has no day D, the release qualifies from the last day of that month: a release published on 30 November qualifies from the last day of February.

- The floor is computed, not negotiated: a function of the calendar and the Rust release history alone. No dependency requirement, no feature wish and no reviewer preference enters it.
- The floor only ever rises. A recomputation can yield a value lower than the current pin only after a security raise (see below); the pin then stays as it is until the calendar value reaches or passes it.
- It is recomputed at every release of the tracker, at every release of a workspace package, and in any maintenance pass that touches dependencies or the toolchain. A recomputation that yields the current pin, or a lower value, is a no-op needing no record. The rule names the moments of recomputation; it does not require the pin to equal the calendar value on every day, or on the day something is published. Between two of those moments the pin can lag behind the calendar value, and a release prepared before a newer Rust release qualifies can be published after it with the pin it was checked with. That is expected: a lower floor is still a floor the workspace builds on, which the MSRV job verifies, and the next recomputation raises it.
- A recomputation that raises the pin is recorded, naming the old and the new floor and the policy as the reason, in every place that applies: the message of the commit that changes `rust-version`, which is the record every raise has; the notes of the GitHub release of the next tracker release; and, for a workspace package, which has no GitHub release, the changelog entry of its next release when the package keeps a changelog. Each published package version also carries its floor in the `rust-version` field crates.io shows. It is not a semver-breaking change and does not by itself require a major version of any package: the rule is published, so a raise is the announced behaviour, and this follows the common practice of the Rust ecosystem. It needs no ADR of its own: the rule was decided once, and applying a rule is not a decision.
- A dependency requiring more than the computed floor is not a reason to raise it. The response is to hold that dependency at its newest floor-compatible release, which the MSRV-aware resolver already does, or, where that is untenable, to replace the dependency.
- The one exception is security. When a published security advisory affects a dependency and no fixed release of it is compatible with the floor, the pin may be raised early, to the lowest release that admits the fix. The raise is recorded in the same places as any raise, with the advisory identifier. The raised pin is not lowered afterwards: it stays until the calendar value reaches or passes it, and from then on the calendar rule moves the pin again.
- Held dependencies are made visible. Every maintenance pass that touches dependencies lists the dependencies the floor is holding back, with `cargo update --dry-run --ignore-rust-version`, and reports the list. The list is the evidence for judging whether the window is too long.
- The window is reconsidered when the workspace packages are published and have known external consumers, or when the list of held dependencies shows that three months is too long or too short. Changing the window is a decision and needs a new ADR that supersedes this one.

### Computation

Applied on 2026-12-11, the day the window was changed to three months:

| Release | Published  | At least three months old on 2026-12-11 |
| ------- | ---------- | --------------------------------------- |
| 1.98.0  | 2026-08-20 | Yes, and the newest such release        |
| 1.99.0  | 2026-10-01 | No                                      |
| 1.100.0 | 2026-11-12 | No                                      |

The pin the rule yields today is therefore **1.98**. The publication dates above were verified on 2026-12-11 against the GitHub releases API for `rust-lang/rust`, which reports 1.98.0 published at 2026-08-20T18:05:33Z, 1.99.0 at 2026-10-01T12:41:12Z and 1.100.0 at 2026-11-12T18:19:42Z. The implementer still recomputes against the Rust release history on the day the change is implemented, because the rule's result is a function of that day.

The value is a function of the implementation date, not of this specification. From 2027-01-01, three months after the publication of 1.99.0, the same rule yields **1.99**. The implementer recomputes on the day the change lands and uses that result; a value copied from this table without recomputation is a defect, not a shortcut.

### Alternatives considered

| Alternative                                          | How it sets the floor              | Why not                                                                                                                                                                                          |
| ---------------------------------------------------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A. Dependency-driven floor, the status quo           | Whatever the transitive tree demands | Unpredictable in timing and size, hands the schedule to third parties, and settles a compatibility promise with a resolution argument the resolver already handles. This is what produced 1.88.   |
| B. Track the latest stable release                   | The newest release                 | Leaves no time for a regression in a fresh release to be fixed in a point release, and makes every contributor, runner and operator build fail on the day the pin moves until the toolchain is updated. It holds no dependency, which is its merit; three months keeps almost all of that merit with a buffer. |
| C. A fixed number of releases behind the latest      | Latest minus N                     | Expressed in a unit downstream builders do not plan in; at the six-week release cadence it approximates the calendar rule anyway, so it is the same policy stated less legibly.                    |
| D. A pinned floor changed only by explicit decision  | Whatever was last agreed           | The status quo renamed: it reintroduces a per-raise negotiation and still leaves downstream with no way to anticipate the next move.                                                               |
| E. Per-class split, application and libraries        | Recent stable, and lowest that compiles | Two undefined targets instead of one computed number, requiring per-crate discovery and per-crate enforcement, and reproducing the dependency-driven floor inside each published library.       |
| F. Newest stable at least one year old               | The calendar                       | The earlier choice of this specification, and the policy of the sibling `torrust/torrust-index`. Too long for this workspace: it protects consumers on old toolchains that nobody has observed, while the resolver holds back dependencies, and with them their fixes, for up to a year. |
| G. Newest stable at least three months old, **chosen** | The calendar                     | Predictable, computable by anyone without consulting the maintainers, independent of dependency churn, and identical for both crate classes. Short enough that dependencies are rarely held, long enough to keep a buffer of about two releases. |

## Design and Ownership Review

Not applicable. This issue changes a manifest value, a workflow job, an ADR and prose. It introduces no child process, no asynchronous I/O, no network readiness wait, no resource whose lifetime must be reasoned about, and no reusable test fixture.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                          | Notes / Expected Output                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| --- | ------ | --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Write the ADR and register it                 | `docs/adrs/{YYYYMMDDHHMMSS}_adopt_calendar_based_msrv_policy.md` created from `docs/templates/ADR.md`, stating the scope as repository-wide, the rule, the dated computation table, alternatives A to G, the recomputation moments, the security exception, the list of held dependencies, the condition for reconsidering the window, and the consequences including the supersession of the split policy deferred by #1787. A row is added to `docs/adrs/index.md`. The ADR carries no `- Status:` header.                                                                                            |
| T2  | DONE   | Recompute the pin and raise `rust-version`    | Recompute the floor on the implementation date against the Rust release history, record the computation in the progress log, and set `[workspace.package] rust-version` in the root `Cargo.toml` to that value. Confirm every member still inherits it: `git grep -c 'rust-version.workspace = true' -- '*/Cargo.toml' 'Cargo.toml'` covers all members and no member declares its own `rust-version`. Capture `git diff --exit-code Cargo.lock` showing the lockfile unchanged by the raise, and `cargo update --dry-run` output recording which packages a later maintenance pass would then be free to advance. |
| T3  | DONE   | Add the MSRV job to `testing.yaml`            | A new independent job `msrv` reads the pin from `Cargo.toml` into a step output with the extraction command given under Job shape, installs exactly that toolchain, and runs `cargo check --locked --workspace --all-targets --all-features`, so it checks exactly the dependency set committed in `Cargo.lock`. Actions are reused in the exact `uses:` forms of the sibling jobs in `testing.yaml` at implementation time. The job does not duplicate the literal version anywhere.                                                                                                                                   |
| T4  | DONE   | Align every live prose MSRV statement         | In `AGENTS.md`, the MSRV figure in the **Project Overview** paragraph carries the recomputed value, and the separate **MSRV policy** paragraph below it is replaced by a one-sentence statement of the rule and a link to the ADR. In `.claude/skills/setup-dev-environment/SKILL.md`, the sentence stating the project MSRV carries the recomputed value and points at the ADR instead of restating a bare number. In the unopened draft `docs/issues/drafts/1840-workflow-performance-pgo-optimization/ISSUE.md`, the T1 row's "current MSRV" refers to the floor as a value to read from the manifest rather than the literal `1.88`, since it is a forward instruction that would otherwise be executed against a stale number. In `docs/issues/open/1669-overhaul-packages/EPIC.md`, the out-of-scope item "MSRV changes (tracked under #1787)" is repointed to this issue and the new ADR, since this policy supersedes the follow-up #1787 deferred. |
| T5  | DONE   | Document the recomputation procedure          | A short recomputation step is added to `.claude/skills/update-dependencies/SKILL.md` before the dependency update, to the tracker release process in `docs/release-process/tracker.md` and `.claude/skills/release-new-version/SKILL.md`, and to the workspace package release process in `docs/release-process/workspace-packages.md` and `.claude/skills/release-workspace-package/SKILL.md`, because a package is released independently and does not follow the tracker procedure. In the package procedure the step comes before the version-bump pull request, and no second check is made at publication: see the rule on the pin lagging behind the calendar value. Each states the rule in one sentence, links the ADR, and says what to do with the result: no-op when the computed value is not higher than the pin, otherwise raise the pin and record the raise, naming the old and the new floor, where the rule says: in the message of the commit that changes `rust-version`, in the notes of the GitHub release for a tracker release, and in the package changelog entry, when the package keeps a changelog, for a package release, because a package gets no GitHub release. A raise can also happen between two releases, in a maintenance pass or as a security raise, and the recomputation at the next release is then a no-op. So each release step also lists every change of the pin since the previous release of the tracker, or of that package, with `git log -G'^rust-version = ' -- Cargo.toml` over the commits since the previous release tag, and carries each change into the release notes or the changelog entry with its reason and, for a security raise, the advisory identifier. The step in the `update-dependencies` skill also runs `cargo update --dry-run --ignore-rust-version` after the dependency update, reports the dependencies the floor is holding back, and states the security exception: an advisory with no floor-compatible fix allows an early raise, recorded with the advisory identifier. |
| T6  | DONE   | Verify, review the criteria, and record       | Run the automatic checks, execute every manual scenario and attach its evidence, re-review the acceptance criteria against observed behavior, and complete the implementation completion review.                                                                                                                                                                                                                                                                                                  |

### Job shape

The job belongs in `.github/workflows/testing.yaml`, alongside the existing `unit`, `layer-bans` and `docker-e2e` jobs, because it is a build check on the workspace and shares that workflow's documentation-only skip policy. It runs independently, with no `needs`, so a floor failure surfaces without waiting on any other job.

The step that reads the pin extracts it from the manifest rather than restating it:

```bash
sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml | head -1
```

The pattern is anchored at the start of the line, so the members' `rust-version.workspace = true` declarations cannot match it and only the literal `[workspace.package]` value is read.

Two constraints come from this repository rather than from the sibling implementation the job is modelled on.

Caching follows the sccache ADR, not the sibling's `Swatinem/rust-cache`. That ADR replaced the cache action with `mozilla-actions/sccache-action` for bare CI builds in this workflow specifically, and the existing jobs in the file set `RUSTC_WRAPPER`, `SCCACHE_GHA_ENABLED` and `CARGO_INCREMENTAL=0` accordingly. The MSRV job is a bare build in that same workflow and uses the same mechanism, even though `Swatinem/rust-cache` is still used by other workflows in this repository.

Every `uses:` reference must already be permitted by the Torrust organization allowed-actions policy, or the whole workflow terminates as `startup_failure` before any job runs, which reads as a green check to anyone who only inspects job conclusions. The job therefore introduces no new action: it reuses the exact `uses:` forms of the sibling jobs in `testing.yaml` at implementation time for its checkout, `dtolnay/rust-toolchain` and sccache steps, copied from that file rather than from this specification, because the file's pins move while a specification's copy of them goes stale. If a future revision needs a reference this repository does not already use, the `update-github-workflow-actions` skill governs the allowlist step first.

### What the job runs, and why not more

The job runs build checks on the floor and does not execute the test suite there.

The MSRV is a compile promise: it says that a consumer on that toolchain can build this software. `cargo check --locked --workspace --all-targets --all-features` answers exactly that question for the dependency set consumers get from the committed `Cargo.lock`, because `--locked` fails the job instead of quietly re-resolving an out-of-date lockfile. `--all-targets` already compiles the test, bench and example targets, so a construct that the floor cannot compile is caught wherever it appears, including in test code. Executing the tests on the floor would answer a different question, whether the behavior differs between toolchains, which the stable and nightly jobs already cover and which no observed failure motivates. Buying that duplicate coverage costs a second long job on every push and adds a second place for an unrelated flake to fail the pipeline, while the promise itself would be no better enforced.

Formatting and lint checks are likewise not run on the floor. The repository's formatter of record is the nightly one, and the clippy configuration is exercised by the existing jobs; running either against an older compiler would test the old toolchain's diagnostics rather than this workspace's code.

## Commit Points

| Task | Coherent change set                                                                    | Commit policy                                                                                                              |
| ---- | -------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| T1   | The ADR and its index row.                                                             | Commit first, so the decision is reviewable before anything applies it. `docs(adrs): ...`                                   |
| T2   | The `rust-version` raise and its recorded lockfile evidence.                            | Commit after the ADR, on its own, so the manifest change is a one-line reviewable diff. `chore: ...`                        |
| T3   | The MSRV job in `testing.yaml`.                                                         | Commit separately; it is independently reviewable and independently revertible. `ci: ...`                                   |
| T4   | The prose alignment in `AGENTS.md`, the dev-environment skill, the PGO draft, and the EPIC #1669 out-of-scope pointer. | Commit after the manifest raise it must agree with. `docs: ...`                                                             |
| T5   | The recomputation step in the dependency-update skill and the two release processes.    | Commit separately from the prose alignment; it changes procedure rather than a stated value. `docs: ...`                    |

Record a justified no-change decision in the task's evidence without creating an empty commit. Use a Conventional Commit message with the narrow affected scope.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted and moved to `docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue [#2183](https://github.com/torrust/torrust-tracker/issues/2183) created and issue number added to this spec
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded (status + evidence)
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [x] Committer verified spec progress is up to date before commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-09-09 09:08 UTC - Spec author - Draft created after verifying the manifest pin `1.88` at `Cargo.toml` line 67 and its inheritance by all 25 members, the absence of any MSRV job or floor-toolchain reference across `.github/workflows/`, the three live prose statements of the floor, the recorded raises `1.72` to `1.85` and `1.85` to `1.88` with their dependency-driven rationale, the absence of a `CHANGELOG.md`, and the sccache and ADR-placement decisions that constrain the new job and the ADR's collection - This spec
- 2026-09-09 09:30 UTC - Spec author - GitHub issue #2183 created from the reviewed draft; specification moved to docs/issues/open/2183-adopt-calendar-msrv-policy/ISSUE.md - https://github.com/torrust/torrust-tracker/issues/2183
- 2026-10-09 10:28 UTC - Spec author - Rebased onto current `develop`; repointed the two closed-specification links and `related-artifacts` entries to the folder-style `docs/issues/closed/1778-migrate-to-rust-edition-2024/ISSUE.md` and `docs/issues/closed/1787-evaluate-msrv-bump/ISSUE.md`, and migrated the frontmatter to v1 (`schema-version: 1`, lifecycle `status: planned`, quoted `last-updated-utc`) - PR #2187 review 5466878644
- 2026-10-09 10:30 UTC - Spec author - Re-verified the implementation values against current `develop`: the root package and all 30 workspace members inherit `rust-version.workspace = true`, and only the root `Cargo.toml` declares the literal `1.88`; the job reuses the `uses:` forms of the sibling jobs in `testing.yaml` at implementation time instead of pins copied here; T4 names its targets instead of line numbers, uses the folder-style PGO draft path, and adds the EPIC #1669 out-of-scope pointer to #1787; AC5 and M5 name the 26 `derive_more::Constructor` comment and `#[allow]` reason lines at 13 sites and the `MSRV` dictionary entry as expected sweep hits, with upgrading `derive_more` out of scope; T3, M1, the job rationale and the local check use `cargo check --locked` - PR #2187 review 5466878644
- 2026-12-11 12:16 UTC - Spec author - Window changed from one year to three months by maintainer decision, with the reasons in the Background: the known users are operators of the whole tracker, no external consumer of the published packages is known, and held dependencies are a recurring cost. Added the security exception, the list of held dependencies in the maintenance pass, and the condition for reconsidering the window; a raise is recorded in the release notes and is no longer treated as a semver-breaking change. The one-year rule becomes alternative F and the chosen rule alternative G. Recomputed against the GitHub releases API for `rust-lang/rust`: the three-month rule yields `1.98` on 2026-12-11 (the one-year rule had yielded `1.89` on 2026-09-09) - This spec
- 2026-12-11 12:29 UTC - Spec author - Review round 1 on PR #3218: an early security raise is kept until the calendar value reaches it, and the three-month guarantee names that exception; T5 and AC7 add the recomputation step to the workspace package release process and its skill; the rule and T5 name where a raise is recorded for a package, which has no GitHub release - [`docs/pr-reviews/pr-3218-review/PR-REVIEW.md`](../../../pr-reviews/pr-3218-review/PR-REVIEW.md)
- 2026-12-11 12:44 UTC - Spec author - Review round 2 on PR #3218: the rule defines the month-end boundary of the window; the release steps carry every raise made since the previous release into the release record, also when the recomputation is a no-op; the rule states that the pin may lag behind the calendar value between two recomputation moments, so no second check is made when a package is published - [`docs/pr-reviews/pr-3218-review/PR-REVIEW.md`](../../../pr-reviews/pr-3218-review/PR-REVIEW.md)
- 2026-12-11 13:22 UTC - Spec author - Review round 3 on PR #3218: the Background names both conditions for reconsidering the window, as the rule does - [`docs/pr-reviews/pr-3218-review/PR-REVIEW.md`](../../../pr-reviews/pr-3218-review/PR-REVIEW.md)
- 2026-12-11 14:00 UTC - Implementer - T1 done: ADR `docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md` written and registered in `docs/adrs/index.md`.
- 2026-12-11 14:00 UTC - Implementer - T2 done. Recomputed on 2026-12-11 from the GitHub releases API for `rust-lang/rust` ([`evidence/rust-release-dates.txt`](evidence/rust-release-dates.txt)): three calendar months before today is 2026-09-11; 1.98.0 (2026-08-20) is the newest `1.N.0` on or before it, and 1.99.0 (2026-10-01) is not, so the pin is `1.98`. Set `rust-version = "1.98"` in the root `Cargo.toml`. `git grep -c 'rust-version.workspace = true' -- '*/Cargo.toml' 'Cargo.toml'` lists 37 manifests, which is the 37 packages of `cargo metadata --no-deps`, and only the root manifest declares a literal. `git diff --exit-code Cargo.lock` exits `0` after `cargo metadata --locked`. `cargo update --dry-run` with the old floor ([`evidence/cargo-update-dry-run-floor-1.88.txt`](evidence/cargo-update-dry-run-floor-1.88.txt)) and the new one ([`evidence/cargo-update-dry-run-floor-1.98.txt`](evidence/cargo-update-dry-run-floor-1.98.txt)): the raise frees `uuid` 1.26.1 to 1.29.3 and adds `parking_lot` 0.13.0 with `lock_api` 0.5.0 and `parking_lot_core` 0.10.0. With the new floor the output equals that of `cargo update --dry-run --ignore-rust-version` ([`evidence/cargo-update-dry-run-ignore-rust-version.txt`](evidence/cargo-update-dry-run-ignore-rust-version.txt)) except for its `Locking` line, so the floor holds nothing back. No dependency is updated by this issue.
- 2026-12-11 14:03 UTC - Implementer - Discovery in T2, not anticipated by this plan: Clippy reads `rust-version` and enables the lints whose suggested replacement needs a newer Rust. With the pin at `1.98` the pedantic lints `duration_suboptimal_units` and `map_unwrap_or` needed changes at 19 sites in 10 source files (`Duration::from_secs(900)` to `Duration::from_mins(15)`, `.map(..).unwrap_or_default()` to `.map_or_default(..)`), so `linter all` failed on the one-line raise. The fixes are in the same commit as the raise, because with the pin at `1.88` the new forms would trip `incompatible_msrv`. `linter clippy` passes on stable and `cargo +nightly clippy` with the same flags exits `0`. The evidence text files are excluded from the spell check in `cspell.json`, as other issue folders do.
- 2026-12-11 14:12 UTC - Implementer - T3 to T6 done: the `msrv` job is in `testing.yaml`; the prose statements are aligned (the PGO draft also moved to the v1 frontmatter, which the frontmatter check required); the recomputation step is in the `update-dependencies` skill, with the held list reported through the dependency-update PR template, and both release processes link to it; the five manual scenarios are `DONE` in [`manual-verification-evidence.md`](manual-verification-evidence.md); the completion review is in [`implementation-retrospective.md`](implementation-retrospective.md). The acceptance criteria are left for the reviewer to tick.
- 2026-12-11 14:19 UTC - Implementer - Independent task review recorded in [`agent-review-reports.md`](agent-review-reports.md): every criterion passes. Its findings are addressed: the recomputation step of the `update-dependencies` skill now names the two documents that repeat the number (`AGENTS.md` and the `setup-dev-environment` skill), so a later raise does not leave them stale; the ADR says that each published package version carries its floor on crates.io; two counts in the evidence and the retrospective are corrected. The reviewer also noted that the `cargo machete` baseline in the Out of Scope list is out of date on `develop`; this change adds no dependency, so it is left as found.
- 2026-12-11 14:34 UTC - Implementer - Review round 1 on PR #3226 (audit record: `docs/pr-reviews/pr-3226-review/PR-REVIEW.md`): AC4 is open again until the `msrv` job passes on the pull request, because the verification plan requires that run and a local check does not replace it. The `update-dependencies` skill no longer stops on an unchanged lockfile when the floor was raised, and its Quick Reference names the recomputation and the held list. The release processes list pin changes with `git log --remerge-diff`, which also finds a change made in a merge resolution; the tracker process updates local `develop` before staging, and the package process repeats the listing against the commit to be published. `testing.yaml` carries the `# adr:` marker of the policy.
- 2026-12-11 21:40 UTC - Implementer - Close-out after the merge of PR #3226 (merged 2026-12-11 21:32 UTC, merge commit `74861bcd0`; the issue was closed by it). The `msrv` job passed on GitHub on the last head of that pull request ([V5](manual-verification-evidence.md)), and the independent reviewer ticked AC4 on that evidence ([review report](agent-review-reports.md)). `linter all` and the pre-push gate passed on every push, and every workflow of the last head passed. The two review threads left open on the merged pull request (CodeRabbit and `da2ce7`, both about `pipefail` before the first `cargo update` in the `update-dependencies` skill) are fixed in the close-out pull request. The spec moves to `docs/issues/closed/`. The run of the `Testing` workflow on `develop` for the merge commit was still queued when this was written.
- 2026-12-14 09:43 UTC - Implementer - Correction to the entry of 2026-12-11 21:40 UTC: it reports that the independent reviewer ticked AC4, but the report that records the tick is stamped 2026-12-11 21:42 UTC ([review report](agent-review-reports.md)), so the entry was written before that event and its stamp is two minutes early. The entry stays as written; this note keeps the order of events.

## Acceptance Criteria

- [x] AC1: A repository-wide ADR in `docs/adrs/` states the calendar rule with its three-month window, its dated computation, alternatives A to G, the recomputation moments, the security exception, the condition for reconsidering the window, and the consequences, and is registered with a row in `docs/adrs/index.md`.
- [x] AC2: `[workspace.package] rust-version` equals the value the rule computes on the day the change lands, recomputed rather than copied from this specification, and the computation is recorded in the progress log.
- [x] AC3: Every workspace member still inherits the floor through `rust-version.workspace = true`, and no member declares a floor of its own.
- [x] AC4: `.github/workflows/testing.yaml` contains an MSRV job that derives the toolchain from `Cargo.toml` rather than from a duplicated literal, introduces no `uses:` reference this repository does not already pin, and passes on the floor toolchain.
- [x] AC5: No live prose reference to the MSRV disagrees with the manifest, evidenced by a `git grep -n -i -e msrv -e rust-version` sweep excluding `docs/issues/closed/`, whose remaining hits are manifest inheritance lines, historical records, statements that now agree with the pin, the `derive_more::Constructor` comments and `#[allow]` reasons that call the locked `derive_more` release "MSRV-compatible", and the `MSRV` entry in `project-words.txt`.
- [x] AC6: The deferred split-policy note is gone from `AGENTS.md`, replaced by the rule and a link to the ADR, and the ADR records that it supersedes the follow-up #1787 deferred.
- [x] AC7: The recomputation procedure is documented at the moments the policy names, in the `update-dependencies` skill, in the tracker release process and in the workspace package release process, each stating what to do when the recomputed value is not higher than the pin and when it is higher, and both release processes carry every raise made since the previous release into their record, also when the recomputation is a no-op; the `update-dependencies` skill also lists the dependencies the floor is holding back and states the security exception.
- [x] AC8: `Cargo.lock` is unchanged by the raise, or changed only as the resolver requires, with the diff recorded as evidence.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented (status + evidence)
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

Define verification before implementation starts and execute it before closing the issue.

### Automatic Checks

- `linter all`, which must exit `0`.
- The new MSRV job in `.github/workflows/testing.yaml`, green on the pull request.
- `cargo +{pin} check --locked --workspace --all-targets --all-features` run once locally on the floor toolchain, reproducing what the job does.
- `cargo machete`, whose result must be identical to the two-finding `develop` baseline recorded in the out-of-scope list; this change adds no dependency, so any difference is a finding of this issue and the baseline itself is not.
- The pre-commit gate, `./contrib/dev-tools/git/hooks/pre-commit.sh --format=json`.

Routine local gates in this workspace run on the nightly toolchain. The single floor-toolchain run above is deliberate and is the local counterpart of the CI job; it is not a change to the routine gate toolchain.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                     | Command/Steps                                                                                                                                                                    | Expected Result                                                                                                                                    | Status | Evidence                              |
| --- | -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------ | ------------------------------------- |
| M1  | The workspace compiles on the floor          | Install the pinned toolchain, then run `cargo +{pin} check --locked --workspace --all-targets --all-features` against a target directory dedicated to that toolchain and empty at the start. | The check completes with exit code `0`, proving the promise on a build that shares no artifacts with a newer toolchain.                              | DONE   | V1 of [the evidence](manual-verification-evidence.md); exit `0`, 25 s |
| M2  | Cargo enforces the pin                       | Run the same check with the stable toolchain one minor release below the pin.                                                                                                      | Cargo refuses before compiling, reporting that the package requires a newer rustc than the one in use, which shows the floor is enforced by Cargo itself rather than only asserted in prose. | DONE   | V2 of [the evidence](manual-verification-evidence.md); exit `101` |
| M3  | The raise moves no dependency                | After editing `rust-version`, run `git diff --exit-code Cargo.lock`, then `cargo update --dry-run`.                                                                                 | The lockfile is unchanged by the raise; the dry run records which packages a later maintenance pass would be free to advance, and nothing is advanced by this issue. | DONE   | V3 of [the evidence](manual-verification-evidence.md) |
| M4  | The job reads exactly one value              | Run `sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml` against the edited manifest.                                                                                              | Exactly one line is printed, the new pin. The workspace inheritance lines `rust-version.workspace = true` do not match, so the job's extraction cannot pick up the wrong value. | DONE   | V3 of [the evidence](manual-verification-evidence.md); prints `1.98` |
| M5  | The prose and the manifest agree             | Run `git grep -n -i -e msrv -e rust-version -- . ':!docs/issues/closed'` and read every hit.                                                                                           | No remaining hit states a floor other than the manifest's, and the surviving hits are inheritance lines, historical records, statements that agree, the `derive_more::Constructor` comments and `#[allow]` reasons in `primitives`, `http-protocol`, `axum-http-server`, `axum-rest-api-server` and `udp-server` (26 lines at 13 sites when this specification was last verified), and the `MSRV` entry in `project-words.txt`. | DONE   | V4 of [the evidence](manual-verification-evidence.md) |

Notes:

- Manual verification is mandatory even when automated tests pass.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.
- M1 and M2 use a target directory dedicated to the toolchain under test, so neither result can be produced by artifacts a different compiler left behind.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence           |
| ----- | ---------------------- | ------------------ |
| AC1   | DONE                   | ADR `docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md` read against T1; row in `docs/adrs/index.md`; [review report](agent-review-reports.md) |
| AC2   | DONE                   | `Cargo.toml` line 90 is `1.98`; reviewer recomputed 1.98 from `evidence/rust-release-dates.txt` for 2026-12-11; progress log entry of 14:00 UTC; [review report](agent-review-reports.md) |
| AC3   | DONE                   | `cargo metadata --no-deps --locked`: 37 of 37 packages with `rust_version` 1.98; one literal in the tree; [review report](agent-review-reports.md) |
| AC4   | DONE                   | `msrv` job read against Job shape; no new `uses:` value; `cargo +1.98 check --locked --workspace --all-targets --all-features` exit `0` (reviewer run); GitHub Testing run 48845110602 (head `ec5127d90`), job 150198450785 `MSRV`: conclusion `success`, rustc 1.98.1 installed, `Finished` in 2m 52s (reviewer read of the API and the job log); [review report](agent-review-reports.md) |
| AC5   | DONE                   | Sweep rerun and read: 167 hits outside this folder, equal to `evidence/m5-msrv-sweep.txt`; none states another current floor; [review report](agent-review-reports.md) |
| AC6   | DONE                   | `AGENTS.md` lines 11 to 13; last consequence of the ADR; [review report](agent-review-reports.md) |
| AC7   | DONE                   | Step 1b and step 2 of the `update-dependencies` skill; `docs/release-process/tracker.md` steps 1 and 7; "MSRV Floor" in `docs/release-process/workspace-packages.md`; both release skills; [review report](agent-review-reports.md) |
| AC8   | DONE                   | `git diff --exit-code torrust/develop -- Cargo.lock` exit `0` (reviewer run); [review report](agent-review-reports.md) |

Re-review every acceptance criterion against observed behavior before closing the issue, and update each row with the evidence that establishes it.

## Risks and Trade-offs

- A raise stops the build for any consumer on a toolchain below the new floor. This is inherent to any floor that moves; the policy bounds it instead of removing it, guaranteeing that a toolchain at most three months old keeps working and that every move is computable in advance from the Rust release history. The one exception is a security raise: after it the floor can be newer than three months, until the calendar value catches up. The raise is recorded in the places the rule names and is not treated as a semver-breaking change.
- Three months is a short notice for a consumer who pins a toolchain, and the floor moves at about every Rust release, roughly every six weeks. This is accepted because the known users are operators of the whole tracker and no external consumer of the published packages is known; the rule names the condition for reconsidering it.
- The window differs from the one-year window of the sibling `torrust/torrust-index`, so the two repositories give different promises. This specification does not change the sibling; aligning them is a decision for that repository.
- The floor can still hold a dependency back, and the resolver does it silently. Mitigation: the dependency maintenance pass lists the held dependencies on every run. A held security fix is the case that matters most, and the security exception covers it.
- The committed `Cargo.lock` is resolved for the floor, so the released binary and the container image also use the held dependency versions, although they are built with a current toolchain. With a three-month window the difference is expected to be small, and the held list measures it.
- The computed value drifts between drafting and implementation, and it next changes on 2027-01-01. Mitigation: T2 recomputes on the implementation day and records the computation, and AC2 fails a value copied from this specification.
- `--all-targets --all-features` compiles dev-dependencies, so a dev-dependency requiring more than the floor fails the job even though a consumer building the library would not be affected. This is the policy working as designed: the response is to let the resolver hold that dev-dependency at a floor-compatible release, or to replace it, not to raise the floor. The alternative, narrowing the job to non-test targets, would stop catching floor-incompatible constructs in test code, which is code this repository maintains.
- The job adds runner time on every non-documentation push. It is a check rather than a test run, it shares the workflow's sccache backend, and it replaces a promise that nothing currently verifies.
- The recomputation depends on people following a documented step. Mitigation: T5 places it inside the procedures that already run at exactly the moments the policy names, rather than leaving it in the ADR alone.
- A future revision of the job that needs an action this repository does not already pin would terminate the workflow as `startup_failure`, which presents as a green check to a reviewer who inspects only job conclusions. Mitigation: the job introduces no new action, and the constraint is stated in the job-shape section so a later editor meets it deliberately.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: [`implementation-retrospective.md`](implementation-retrospective.md), created because the raise was not a one-line change (Clippy lints that depend on the floor) and for three smaller deviations.
- Create `implementation-retrospective.md` in this directory from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` if the recomputed floor turns out not to compile the workspace, if the resolver moves the lockfile in a way this plan did not anticipate, or if the job's shape has to depart from what the job-shape section specifies.
- If none of those occur, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it records its result in `agent-review-reports.md` using `docs/templates/AGENT-REVIEW-REPORTS.md`.

## References

- Related issues: [#1787](https://github.com/torrust/torrust-tracker/issues/1787), whose deferred split policy this supersedes; [#1669](https://github.com/torrust/torrust-tracker/issues/1669), the package overhaul that excluded MSRV changes from its scope; [#1778](https://github.com/torrust/torrust-tracker/issues/1778), the edition-2024 migration that set `1.85`.
- Related specifications: [`docs/issues/closed/1787-evaluate-msrv-bump/ISSUE.md`](../../closed/1787-evaluate-msrv-bump/ISSUE.md), [`docs/issues/closed/1778-migrate-to-rust-edition-2024/ISSUE.md`](../../closed/1778-migrate-to-rust-edition-2024/ISSUE.md)
- Related ADRs: [`docs/adrs/index.md`](../../../adrs/index.md)
- Prior art: the sibling repository `torrust/torrust-index` adopted a calendar policy with a one-year window as its ADR-T-011 and already runs the manifest-reading MSRV job in its `testing.yaml`.
