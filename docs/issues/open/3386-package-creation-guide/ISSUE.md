---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: null
github-issue: 3386
spec-path: docs/issues/open/3386-package-creation-guide/ISSUE.md
branch: "3386-package-creation-guide"
related-pr: 3422
last-updated-utc: "2026-12-29 12:09"
semantic-links:
  skill-links:
    - create-issue
    - add-workspace-member
    - add-new-skill
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/add-workspace-member/SKILL.md
    - .claude/skills/add-new-skill/SKILL.md
    - .claude/skills/README.md
    - packages/AGENTS.md
    - docs/packages.md
    - docs/templates/PACKAGE-README.md
    - docs/release-process/workspace-packages.md
    - docs/adrs/20260629000000_adopt_independent_package_versioning.md
    - docs/adrs/20260830124000_place_adrs_by_decision_scope.md
    - docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md
    - docs/adrs/20261021190318_share_workspace_test_support_through_testing_features.md
    - docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md
    - deny.toml
    - Cargo.toml
    - .dockerignore
---

<!-- skill-link: create-issue -->

# Issue #3386 - Add a `create-workspace-package` skill: the one ordered checklist for a new workspace package

## Goal

One skill, `create-workspace-package`, holds the whole ordered checklist for adding a crate to the
Cargo workspace, for each kind of crate. Every other text that describes part of that procedure
today becomes a link to it.

## Background

The maintainer asked for this while reviewing PR 3083 (issue #2766): the process of creating a
package should be documented in one place. That PR adds no package; this task is independent of
it.

### The rules exist, but in five places

First verified against `develop` on 2026-11-27 and verified again on 2026-12-28 (commit
`bd4d189bf`). None of the five gives the whole procedure.

| Source                                                | What it covers                                                                                                                                                                                                                   |
| ----------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `.claude/skills/add-workspace-member/SKILL.md`        | Root `Cargo.toml` `members`; the `default-members` decision; the `.dockerignore` line for a crate outside `packages/`, `console/`, `src/`, `tests/`; README and metadata of a publishable crate; removal; verification commands |
| `packages/AGENTS.md`, "Adding or Modifying a Package" | Directory, `members`, catalog entry, naming, crate-level doc comment, one test, `cargo machete`, `linter all`, the `deny.toml` layer check                                                                                       |
| `docs/packages.md`                                    | Naming by prefix, layers and forbidden edges, how `deny.toml` works, the Package Catalog                                                                                                                                         |
| `docs/templates/PACKAGE-README.md`                    | README sections and rules (absolute links, doctest hook, license wording)                                                                                                                                                        |
| `docs/release-process/workspace-packages.md`          | Own `version`, version requirements in dependents, dry run, publish order                                                                                                                                                        |

Four ADRs hold decisions the procedure depends on:

- Versioning: [`20260629000000_adopt_independent_package_versioning.md`](../../../adrs/20260629000000_adopt_independent_package_versioning.md).
- Package-local ADR collections: [`20260830124000_place_adrs_by_decision_scope.md`](../../../adrs/20260830124000_place_adrs_by_decision_scope.md).
- Container build and `default-members`: [`20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md`](../../../adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md).
- `testing` features: [`20261021190318_share_workspace_test_support_through_testing_features.md`](../../../adrs/20261021190318_share_workspace_test_support_through_testing_features.md).

### Artifacts that name packages

These may need an edit when a package is added. The skill must say for each one when it applies.

| Artifact                                                                                                                         | Applies when                                                                                                    |
| -------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Root `Cargo.toml` `members`                                                                                                      | Always                                                                                                          |
| Root `Cargo.toml` `default-members`                                                                                              | The crate is part of the tracker or its tests (tested inside the container image)                               |
| `.dockerignore` allow line                                                                                                       | The crate is outside `packages/`, `console/`, `src/`, `tests/`                                                  |
| `docs/packages.md` Package Catalog                                                                                               | Always (the table that matches the kind)                                                                        |
| `docs/packages.md` directory trees (`packages/`, `console/`, `contrib/`)                                                         | A directory is added under one of them                                                                          |
| `packages/AGENTS.md` layer diagram and per-layer notes                                                                           | The package belongs to a layer; a tool is added to the "not part of these layers" sentence                      |
| `deny.toml` `[bans].deny` entries and `wrappers` lists                                                                           | The package is in a restricted layer or depends on a restricted crate                                           |
| `docs/packages.md` forbidden-edge tables                                                                                         | A new `deny.toml` entry adds a new kind of forbidden edge                                                       |
| `docs/media/packages/dependencies-workspace-packages.md`                                                                         | The package has normal dependencies on, or dependents among, workspace packages or external `torrust-*` crates  |
| `Cargo.toml` and README ("Where it fits") of dependent packages                                                                  | Another package depends on the new one                                                                          |
| `src/AGENTS.md` container table                                                                                                  | The root application wires the package's container                                                              |
| `tests/AGENTS.md`, `docs/architecture/` pages                                                                                    | They describe the area the package takes over                                                                   |
| `.claude/skills/release-new-version/SKILL.md`                                                                                    | The package depends on the root crate `torrust-tracker` (the skill names those manifests)                       |
| `.github/workflows/db-benchmarking.yaml`, `db-compatibility.yaml` and `contrib/dev-tools/checks/ci-gate/src/change_detection.rs` | The package needs a dedicated CI job group or path filter                                                       |
| `project-words.txt`                                                                                                              | The name or its docs add a word `cspell` does not know                                                          |
| A root ADR                                                                                                                       | The package is a new architectural boundary                                                                     |

Checked and found to need no per-package edit:

- `Containerfile`: it has no per-package list (it reads `default-members`).
- `codecov.yaml`, `.github/workflows/coverage.yaml` and `generate_coverage_pr.yaml`: coverage runs
  on the whole workspace, and `package-coverage-check` finds the packages by itself.
- `.github/workflows/testing.yaml`, `container.yaml`, `os-compatibility.yaml`,
  `platform-behaviour.yaml`: workspace-wide.
- `.github/workflows/external-link-check.yaml`: globs (`packages/*/README.md`, `console/**/*.md`,
  `contrib/**/*.md`) already cover a new package.
- `.github/workflows/deployment-packages.yaml`: takes the crate name as input.
- `.github/labels.json`, `.github/CODEOWNERS`, `.github/dependabot.yaml`, `cspell.json`,
  `lychee.toml`: no per-package entry.
- `.claude/skills/commit-changes/SKILL.md`: it has no list of scopes. The scope is the package
  directory name, and the skill only shows examples.
- `.claude/skills/add-rust-dependency/SKILL.md`: about external crates; the new skill links it.

### What each kind of crate looks like today

Compared: `packages/events` (library), `packages/udp-server` (server),
`packages/hung-component-tracker` (unpublished tool), `console/tracker-client` (console tool) and
`contrib/dev-tools/checks/ci-gate` (developer tool), plus a count over all 25 crates under
`packages/` and `console/`.

| Property                                | Library (`events`)           | Server (`udp-server`)                     | Unpublished tool (`hung-component-tracker`) | Console tool (`console/tracker-client`) | Developer tool (`ci-gate`)  |
| --------------------------------------- | ---------------------------- | ----------------------------------------- | ------------------------------------------- | --------------------------------------- | --------------------------- |
| Crate name                              | `torrust-tracker-<dir>`      | `torrust-tracker-<dir>`                   | `torrust-tracker-<dir>`                     | `torrust-tracker-client`                | `<dir>` (no prefix)         |
| `publish`                               | `publish.workspace = true`   | `publish.workspace = true`                | `publish = false`                           | `publish.workspace = true`              | `publish = false`           |
| `version`                               | own, `0.1.0`                 | own, `0.1.0`                              | own, `0.1.0`                                | own, `0.1.0`                            | own, `0.1.0`                |
| `[lints] workspace = true`              | yes                          | yes                                       | yes                                         | yes                                     | yes                         |
| `license`                               | workspace (`AGPL-3.0-only`)  | workspace                                 | workspace                                   | `LGPL-3.0-only`                         | not set                     |
| `LICENSE` file                          | yes                          | yes                                       | no                                          | no                                      | no                          |
| `description`, `keywords`, `categories` | all three                    | all three                                 | no `categories`                             | all three                               | `description` only          |
| README                                  | template sections            | template sections plus "Design Decisions" | free form ("Tests", "Manual run")           | free form (user manual)                 | none                        |
| Crate-level doc comment                 | no                           | yes                                       | yes (`main.rs`)                             | no                                      | not checked                 |
| `default-members`                       | yes                          | yes                                       | no                                          | no                                      | no                          |
| `.dockerignore` line                    | not needed                   | not needed                                | not needed                                  | not needed                              | yes                         |
| `deny.toml`                             | banned crate with `wrappers` | banned crate with `wrappers`, self entry  | none                                        | none                                    | none                        |
| `testing` feature                       | no (mock is crate-private)   | yes (rule A)                              | no                                          | no                                      | no                          |
| `tests/`, `benches/`, `examples/`       | none                         | all three                                 | `tests/`                                    | `tests/`                                | `tests/`                    |
| Package-local `docs/adrs/`              | no                           | yes                                       | no                                          | yes                                     | no                          |
| Catalog table                           | main table                   | main table                                | main table, _(unpublished)_                 | "Console tools"                         | "Workspace developer tools" |

Where the standard is not uniform today:

1. **`LICENSE` file.** Of the 21 publishable crates, 18 declare `AGPL-3.0-only` and 17 of those
   carry a copy of the license text. `swarm-coordination-registry` has none and its README links
   the root `LICENSE` on GitHub. The three `LGPL-3.0-only` crates (`tracker-client`,
   `rest-api-client`, `console/tracker-client`) have none; the README template tells LGPL crates to
   link `gnu.org`. The four unpublished packages have none. No document states the rule. See
   [Q4](#q4-which-packages-carry-a-license-file).
2. **Crate-level doc comment.** `packages/AGENTS.md` requires it, but 11 library crates have none
   in `src/lib.rs` (`axum-health-check-api-server`, `axum-server`, `events`, `http-core`,
   `rest-api-client`, `swarm-coordination-registry`, `torrent-repository-benchmarking`,
   `tracker-client`, `udp-core`, `udp-protocol`, `console/tracker-client`). See
   [Q5](#q5-follow-up-issues).
3. **README of an unpublished tool or a developer tool.** Unpublished tools under `packages/` have
   a free-form README; some developer tools have none. The template is written for crates.io.
4. **`.gitignore` inside a package.** Three packages have one (`events`,
   `swarm-coordination-registry`, `tracker-core`); it ignores `.coverage`. The skill will not ask
   for one.
5. **`categories`.** Publishable crates set them; unpublished ones do not.

Two gaps named in the request are already answered by ADRs, so the skill links them and decides
nothing new:

- **Package-local `docs/adrs/`**: created with the first ADR that meets the three placement
  criteria of ADR `20260830124000` (decision limited to the package, owned by it, stays with it
  after extraction). The collection has a `README.md` and an `index.md`. A new package does not
  start with an empty collection.
- **`testing` feature**: added only when rule A (a server environment other packages' tests
  start) or rule D (a mock, or any other test fixture, that other packages' tests use; the
  amendment of 2026-11-16 extends the rule from mocks to fixtures) of ADR `20261021190318`
  applies. The same ADR gives the self dev-dependency (path only, with no `version`), the
  `deny.toml` self entry, the `cargo machete` ignore entry for a package whose own targets do not
  name the crate, and the comment on the feature.

### Design rule the skill must state first

A package must be highly cohesive, loosely coupled, and usable on its own by a third-party
project. The first step of the checklist is the decision "is a new package the right boundary?",
before any file is created: one responsibility, the smallest set of workspace dependencies, no
dependency on the root crate (tools excepted), a name and a README that make sense outside the
tracker. The rule itself is architecture, so it is written in `docs/packages.md` and the skill
links it.

### Where procedures live today

No ADR says whether a procedure belongs in a skill or in a document, and the existing cases differ:

| Process                       | Where the steps are                                                                      |
| ----------------------------- | ---------------------------------------------------------------------------------------- |
| Release a workspace package   | `docs/release-process/workspace-packages.md`; the `release-workspace-package` skill only points to it |
| Release the tracker           | Twice: `docs/release-process/tracker.md` and the `release-new-version` skill             |
| Add a workspace member        | Only the `add-workspace-member` skill                                                    |

What the repository does say: skills and canonical documents are both authoritative workflow
sources and must not duplicate each other (`AGENTS.md`, engineering policy 6); skills "provide
repeatable repository procedures" (ADR `20260821172000`); a `SKILL.md` stays short and moves
detail to a `references/` folder (`add-new-skill` skill).

## Decisions

Each decision lists the alternatives that were considered and the maintainer's answer.

### Q1. Where does the guide live?

- **A: a new page `docs/creating-a-package.md`**, with a skill that points to it.
  - Pros: one purpose per page; `docs/packages.md` stays a description of the architecture.
  - Cons: two files (page and pointer skill) that can drift.
- **B: a new section of `docs/packages.md`.**
  - Pros: naming, layers, `deny.toml` and the catalog are in the same file.
  - Cons: mixes reference with procedure; the file (352 lines) grows by about a third.
- **C: `packages/AGENTS.md`**, extending "Adding or Modifying a Package".
  - Pros: already where agents look.
  - Cons: it does not cover `console/` or `contrib/dev-tools/`.
- **D: the skill is the guide.** `SKILL.md` holds the ordered checklist; `references/` files in
  the skill folder hold the detail tables; reference material (naming, layers, the design rule)
  stays in `docs/packages.md`, which links to the skill.
  - Pros: one file, so no drift between a document and a pointer skill; agents load it by trigger;
    the repository's rules accept a skill as the home of a procedure.
  - Cons: a reader of `docs/` follows a link into `.claude/skills/`.

Answer (maintainer, 2026-12-28): **D**. AI agents are the primary users of the development
documentation. It must stay understandable for humans, but a link from `docs/` into
`.claude/skills/` is not a cost. A pure procedure belongs in a skill; the skill stays simple and
detail moves to other Markdown files.

### Q2. A new skill, or an extension of `add-workspace-member`?

- **A: a new skill `create-workspace-package`.** `add-workspace-member` stays, narrowed to the
  workspace-membership mechanics (`members`, `default-members`, `.dockerignore`, removal, the
  container verification commands), and is one step of the new skill. Step 4 of
  `add-workspace-member` (README and metadata of a publishable crate) moves to the new skill.
  - Pros: an agent asked to "create a package" finds a skill with that name; `Cargo.toml`,
    `.dockerignore` and the container ADR already carry `skill-link: add-workspace-member` for the
    membership rules, and those links stay correct; removal of a member keeps its home.
  - Cons: two skills; the border between them must be written clearly.
- **B: extend `add-workspace-member`** into the full checklist.
  - Pros: one skill.
  - Cons: the name does not say "create a package"; the skill also serves removal and developer
    tools, where most steps do not apply; it becomes long.
- **C: rename `add-workspace-member` to `create-workspace-package`.**
  - Pros: one skill with the right name.
  - Cons: breaks the `skill-link` markers and adds a permanent redirect stub; the removal case no
    longer fits the name.

Answer (maintainer, 2026-12-28): **A**, read with the answer to Q1: the new skill
`create-workspace-package` is the guide itself, not a pointer.

### Q3. Which kinds of workspace member does the skill cover?

- **A: all five kinds**, with one checklist and a "kinds" column: library package, server package,
  unpublished tool or benchmark under `packages/`, console tool under `console/`, developer tool
  under `contrib/dev-tools/` (and a skill-owned tool).
  - Pros: every kind shares most steps; the differences are exactly what is undocumented today.
  - Cons: the developer-tool crates may leave the workspace, and that part is then removed.
- **B: only `packages/` and `console/`.**
  - Pros: shorter; nothing to remove if the harness workspace is separated.
  - Cons: the rules for a developer tool stay unwritten.
- **C: only publishable packages.**
  - Pros: the shortest; the case where the standard matters most.
  - Cons: unpublished tools are created fairly often and their rules differ.

Answer (maintainer, 2026-12-28): **A**, all five kinds now. The code of the AI harness is planned
to move to its own Cargo workspace; when crates move, the skill is updated. Skills for the tracker
and skills for the harness stay together in `.claude/skills/`, so one skill may describe both.

State of that split on 2026-12-28, as read from `develop`: only the draft
`docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md` exists (no GitHub issue, no
date). It waits for five open decisions of EPIC #2003: where the workspace lives, what counts as
harness, binary shape, scripts versus Rust, ownership and versioning. For a crate that moves, these
rules would change: root `Cargo.toml` `members`, the source of its metadata and lints, its
`.dockerignore` line, and every `cargo run -p <tool>` in hooks and CI. The skill writes the
developer-tool rules as they are today and names that draft as the known future change.

### Q4. Which packages carry a `LICENSE` file?

`cargo publish` packs only the package directory, so a published crate contains a license text
only if a file sits in that directory.

- **A: every publishable package carries the full text of the license its `Cargo.toml`
  declares.** Unpublished packages carry none: the root `LICENSE` covers them.
  - Pros: one rule; each published crate is complete on its own, which fits "usable by
    third-party projects"; matches 17 of the 21 publishable crates today.
  - Cons: four existing packages need a file and the README template's LGPL line changes.
- **B: only publishable AGPL packages carry `LICENSE`; LGPL crates link `gnu.org`** (what the
  README template says today).
  - Pros: no change except `swarm-coordination-registry`.
  - Cons: two rules; the LGPL crates ship without a license text.
- **C: no per-package `LICENSE`; every README links the license.**
  - Pros: no copies to keep.
  - Cons: 17 files to delete; a published crate has no license text.

Answer (maintainer, 2026-12-28): **A**. The follow-up that fixes the three LGPL crates decides the
file names for the LGPL text (LGPL-3.0 is written as additions to GPL-3.0, so a complete copy is
two texts), and the skill then names them. A license text a package carries for code derived from
another project is outside this rule and stays: `packages/udp-protocol/LICENSE-APACHE` is there
because the crate was derived from an Apache-2.0 crate, as its README says.

### Q5. Follow-up issues

The skill states the standard for new packages. Existing packages that do not meet it are outside
this issue.

- **F1**: bring existing packages to the `LICENSE` rule of Q4 (four packages, the license lines of
  the README template, the LGPL file names).
- **F2**: add the missing crate-level doc comment to the 11 crates listed above.
- **F3**: an automated check that every workspace member is in the Package Catalog (today only
  review catches a missing row).

Answer (maintainer, 2026-12-28): file **F1** and **F2**, each as its own issue with its own
specification. Do not file **F3** now: it is a guardrail tool, and where such tools live is an open
decision of EPIC #2003, so it is offered to that EPIC as a candidate.

Order: neither follow-up has to be implemented before the skill. The skill states the standard for
new packages and does not depend on the old ones meeting it. Two couplings are handled like this:

- The license lines of `docs/templates/PACKAGE-README.md` and the LGPL file names belong to F1
  only. This issue does not edit those lines. If F1 is merged first, the skill names the files; if
  not, the skill says "the full text of the declared license" and F1 updates that line.
- F1 should be merged before the first publish of the workspace crates (#2583).

### Q6. Record the rule "a procedure lives in a skill"?

The answer to Q1 is a rule the repository does not state (see
[Where procedures live today](#where-procedures-live-today)).

- **A: a short ADR**, linked from the `add-new-skill` skill, as its own issue.
  - Pros: a real decision with alternatives; it can be cited in reviews; its specification can list
    the existing cases that break the rule and decide whether to fix them.
  - Cons: its own issue and review.
- **B: only a paragraph in `add-new-skill`.**
  - Pros: small.
  - Cons: no record of why; missed by someone who writes a document and not a skill.
- **C: nothing; this specification records the answer for this one case.**
  - Cons: the question comes back.

Answer (maintainer, 2026-12-28): **A**, as follow-up **F4** with its own issue. It is not part of
this issue.

## Scope

### In Scope

- **The skill** `.claude/skills/create-workspace-package/`, created with the `add-new-skill`
  skill and listed in `.claude/skills/README.md`:
  - `SKILL.md`: when to use it, the link to the design rule, the ordered checklist with a "kinds"
    column (see [Checklist](#checklist-the-skill-will-contain)), the verification commands, and
    links to the ADRs, the README template, `add-workspace-member`, `add-rust-dependency`,
    `create-adr` and the release process.
  - `references/package-kinds.md`: the standard of each kind (the comparison table above, written
    as the standard and not as today's state), with the `LICENSE` rule of Q4.
  - `references/artifacts-that-name-packages.md`: the "applies when" table.
- **`docs/packages.md`**: a short section with the design rule, and a link to the skill for "how
  to add a package". "Package Conventions" and "Layer Boundary Enforcement" stay as reference.
- **Texts that become links:**
  - `packages/AGENTS.md` "Adding or Modifying a Package": the eight steps become a link to the
    skill. The section keeps only what is specific to modifying a package. Its "Testing Packages"
    section gives `cargo test --doc -p <package-name>` with no condition; it gains the same note
    that the command needs a library target.
  - `.claude/skills/add-workspace-member/SKILL.md`: step 4 moves to the new skill; the skill says
    it is one step of `create-workspace-package` when a crate is new.
  - `docs/templates/PACKAGE-README.md`: its header comment links the skill. Its license lines are
    not edited here (F1).
- The `semantic-links` of the touched files.

### Out of Scope

- Creating, renaming or removing any package.
- Fixing existing packages that do not meet the standard (F1, F2).
- The rule on skills versus documents (F4), and removing the duplicated tracker release procedure.
- Changes to `deny.toml`, workflows, `Containerfile` or `.dockerignore`.
- The release procedure: the skill links `docs/release-process/workspace-packages.md`.
- Extracting a package to its own repository (EPIC #1669), and the AI-harness workspace (EPIC
  #2003).
- The branch and files of issue #2766.

## Checklist the skill will contain

This is the content contract for `SKILL.md`, not its final wording. "All" means every kind.

| Step | What                                                                                                                                                                                                                                                                  | Kinds                                    |
| ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------- |
| 1    | Decide that a package is the right boundary (design rule). Write a root ADR with `create-adr` when it is a new architectural boundary.                                                                                                                                | All                                      |
| 2    | Choose kind, layer, directory and crate name (prefix conventions in `docs/packages.md`), license, and publishable or `publish = false`.                                                                                                                               | All                                      |
| 3    | Create the directory and `Cargo.toml`: fields inherited from `[workspace.package]`, own `version = "0.1.0"`, `[lints] workspace = true`, `readme`, `description`; for a publishable crate also `keywords` (5 at most) and `categories`, and no `documentation` field. | All                                      |
| 4    | Declare dependencies: external ones with `add-rust-dependency`; workspace ones with `version` and `path`. The one exception is a package's dev-dependency on itself (step 10), which has `path` only.                                                                 | All                                      |
| 5    | `src/lib.rs` (or `src/main.rs`) with a crate-level doc comment that names purpose and layer; at least one test.                                                                                                                                                       | All                                      |
| 6    | `README.md` from `docs/templates/PACKAGE-README.md`.                                                                                                                                                                                                                  | Publishable (others: short free form)    |
| 7    | The full text of the declared license in the package directory.                                                                                                                                                                                                       | Publishable                              |
| 8    | Workspace membership with `add-workspace-member`: `members`, `default-members`, `.dockerignore`.                                                                                                                                                                      | All                                      |
| 9    | Layer enforcement: add the `deny.toml` entry the layer needs, and add the crate to the `wrappers` list of every restricted crate it depends on; update the forbidden-edge table if a new edge kind appears.                                                           | Any kind: a crate in a restricted layer, or one that depends on a restricted crate |
| 10   | Test support: a `testing` feature only under rules A or D of ADR `20261021190318` (a server environment, or a mock or fixture that other packages' tests use), with the path-only self dev-dependency, its `deny.toml` self entry when the crate has a ban entry, and, when needed, its `cargo machete` ignore entry. | Server; library with a shared mock or fixture |
| 11   | Documentation: Package Catalog row; `packages/AGENTS.md` diagram and notes; dependency diagram; `src/AGENTS.md` container table; README and `Cargo.toml` of dependents; `project-words.txt`.                                                                          | All (each item when it applies)          |
| 12   | CI: nothing by default. A dedicated job needs a path filter in the workflow and in `ci-gate`. A crate that depends on the root crate is added to the list in `release-new-version`.                                                                                   | When it applies                          |
| 13   | Verify: `cargo metadata --no-deps`, `cargo machete --with-metadata`, `cargo deny check bans`, `cargo test -p <crate>`, `cargo test --doc -p <crate>` only for a crate with a library target (Cargo rejects it for a binary-only crate), the container `recipe` build, `linter all`, the pre-commit script; for a publishable crate the workspace packaging check.               | All                                      |
| 14   | First release: link to `docs/release-process/workspace-packages.md`.                                                                                                                                                                                                  | Publishable                              |

## Architectural Decisions

- Related ADRs: the four listed in [Background](#the-rules-exist-but-in-five-places), and
  [`20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`](../../../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md)
  for what a skill is.
- ADRs to create: none in this issue. The rule of Q1 is recorded by follow-up F4.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Classification: `task`. It adds a skill and edits documentation; it fixes no defect and adds no
product capability.

Strategy: progressive, in one implementation PR after the spec PR is merged. The work is
documentation only and the tasks depend on each other in order, so there are no parallel streams.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                    | Notes / Expected Output                                                                                                                                                                             |
| --- | ------ | --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T0  | DONE   | Compare this specification with the code | The tables of Background are checked against `develop` at the start of implementation and corrected here first. Also checks the state of the specifications that name `add-workspace-member` or `docs/packages.md` (#2981, #2982, #2594, #2763, #3124). |
| T1  | DONE   | Write the skill                         | `SKILL.md` with the 14 steps and the two `references/` files; row in `.claude/skills/README.md`; skill validators pass. Verified by AC1 to AC4. Depends on T0.                                      |
| T2  | DONE   | Add the design rule to `docs/packages.md` | A short section and the link to the skill. Verified by AC5. Depends on T1.                                                                                                                        |
| T3  | DONE   | Replace duplicated procedure with links | `packages/AGENTS.md`, `add-workspace-member`, the header of `PACKAGE-README.md`, `semantic-links`. Verified by AC6. Depends on T1.                                                                  |
| T4  | BLOCKED | Dry run of the skill                    | Scenarios M1 to M3; evidence in `manual-verification-evidence.md`; the skill is corrected where a step failed or was unclear. Depends on T1 to T3.                                                  |

## Commit Points

| Task | Coherent change set                                       | Commit policy                                       |
| ---- | --------------------------------------------------------- | --------------------------------------------------- |
| T0   | Corrections to this specification, if any                 | Commit after `linter all` passes.                   |
| T1   | The skill folder and the skills index row                 | Commit after the skill validators and `linter all`. |
| T2   | The design-rule section of `docs/packages.md`             | Commit after `linter all` passes.                   |
| T3   | The texts that become links                               | Commit after `linter all` passes.                   |
| T4   | Evidence file and any correction to the skill             | Commit after the scenarios are recorded.            |

Use a Conventional Commit message with the narrow scope (`docs`, `skills`) and sign every commit
with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/package-creation-guide/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [ ] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-27 08:51 UTC - Claude Code (Claude Fable 5.2) - Investigated the current rules against `develop` and drafted this spec with five open decisions for the maintainer.
- 2026-12-28 11:26 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answers to Q1 to Q6, checked the findings again against `develop` at `bd4d189bf` (the `LICENSE` counts were corrected: 17 of 18 AGPL crates, 21 publishable crates) and rewrote the scope for a skill that is the guide.
- 2026-12-28 12:07 UTC - Claude Code (Claude Fable 5.2) - Maintainer approved the draft; GitHub issue #3386 created; spec moved to `docs/issues/open/`. A spec-only pull request comes first.
- 2026-12-28 12:15 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3389.
- 2026-12-28 12:29 UTC - Claude Code (Claude Fable 5.2) - Addressed the first reviews of pull request #3389 (Greptile and CodeRabbit, five findings): steps 4, 9, 10 and 13 of the checklist corrected. Audit record: `docs/pr-reviews/pr-3389-review/PR-REVIEW.md`.
- 2026-12-29 11:42 UTC - Claude Code (Claude Sonnet 5.6) - Implemented the skill, the design rule and the links. T0: `git diff` from `bd4d189bf` to `c794303fd` changes none of the artifacts the tables name except `tests/AGENTS.md`, and #2981, #2982, #2594, #2763 and #3124 are still open, so no correction was needed. Running M1 corrected two verification commands: `cargo machete --with-metadata` and the workspace packaging check replace `cargo machete` and `cargo publish --dry-run` for a single crate. M1 and M2 passed; M3 is blocked. AC7 waits for the follow-up issues, which do not exist yet. No retrospective: nothing else differed from the plan.
- 2026-12-29 11:47 UTC - Claude Code (Claude Sonnet 5.6) - Opened the implementation pull request #3422.
- 2026-12-29 12:09 UTC - Claude Code (Claude Sonnet 5.6) - Addressed the reviews of pull request #3422 (Greptile and CodeRabbit, nine findings). Audit record: `docs/pr-reviews/pr-3422-review/PR-REVIEW.md`.

## Acceptance Criteria

- [ ] AC1: The skill `create-workspace-package` exists, is listed in `.claude/skills/README.md`, and its `SKILL.md` holds the 14 ordered steps of this specification with the kinds each step applies to.
- [ ] AC2: `references/package-kinds.md` states the standard for each of the five kinds, including the `LICENSE` rule of Q4, and names the AI-harness workspace draft as the known future change for developer tools.
- [ ] AC3: `references/artifacts-that-name-packages.md` holds every artifact of "Artifacts that name packages" with its "applies when" condition.
- [ ] AC4: `SKILL.md` is under 150 lines; detail is in the `references/` files.
- [ ] AC5: `docs/packages.md` states the design rule (cohesive, loosely coupled, usable alone by a third-party project) and links to the skill.
- [ ] AC6: `packages/AGENTS.md` and `add-workspace-member` no longer hold steps that the new skill holds; they link to it. No step of the procedure is written in two places.
- [ ] AC7: The follow-ups F1, F2 and F4 exist as GitHub issues (Type: Task) and are linked from this specification.
- [ ] `linter all` exits with code `0`
- [ ] The skill and frontmatter validators pass (`frontmatter-validator --skill-layout`, `--skill-descriptions`)
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout`
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-descriptions`
- The pre-commit script `./contrib/dev-tools/git/hooks/pre-commit.sh`

No Rust code changes, so no test suite is added. No coverage is measured.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                   | Human-oriented command/steps                                                                                                                                                                                                 | Expected Result                                                                                           | Status | Evidence                                     |
| --- | ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Follow the skill for a publishable library | On a throwaway branch that is never pushed, create `packages/example-skill-check` reading only the skill and what it links; run every verification command of step 13 (stable Rust toolchain of the workspace).              | Every step can be done without another source; every command exits `0`; the branch is deleted afterwards. | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Follow the skill for an unpublished tool   | Same branch: create a `publish = false` binary crate under `packages/` and one under `contrib/dev-tools/`; run the `recipe` container build.                                                                                 | The skill says which steps are skipped; `cargo metadata` and the `recipe` build pass.                     | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | The request leads to the skill             | Start a fresh agent session with the request "create a new package for X" and no other hint; read which skill it loads first.                                                                                                | It loads `create-workspace-package`.                                                                      | BLOCKED | `manual-verification-evidence.md` section V3 |

Notes:

- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`
  when executing these scenarios. Record the commands and their output.
- If a scenario fails, record the failure in the progress log and correct the skill.

### Disposable Verification Scripts

None planned.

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

## Risks and Trade-offs

- **The skill goes stale.** It names artifacts (workflows, `ci-gate`, `release-new-version`) that
  can change. Mitigation: it gives the condition and links the artifact instead of copying its
  content; the touched artifacts get a `semantic-links` entry for the skill.
- **Two skills with a blurred border.** Mitigation: each skill's description states its trigger,
  and `add-workspace-member` says it is one step of `create-workspace-package`.
- **The developer-tool part changes** when the AI-harness workspace is separated. Mitigation: that
  part is a few lines in `references/package-kinds.md` and names the draft that will change it.
- **The packaging dry run may not pass for a new crate** whose workspace dependencies are not on
  crates.io yet (issue #2583 tracks the first publish). Mitigation: T4 finds the command that
  works today and the skill records it with that limit.
- **Other specifications edit the same files** (#2981, #2982, #2594, #2763, #3124 name
  `add-workspace-member` or `docs/packages.md`; #3124 creates a new crate). Mitigation: T0 checks
  their state before any edit.
- **Assumption:** the four ADRs stay in force. A rule the skill needs and no ADR or document holds
  is raised with the maintainer during implementation, not invented.

## Implementation Completion Review

- Retrospective: not needed; the corrections found by the scenarios are in the skill and the progress
  log.
- If no retrospective is needed, add a progress-log entry explaining why.

## References

- Related issues: #1669 (overhaul packages), #2003 (guardrails and automation; AI-harness workspace
  draft), #2583 (first publish of workspace crates), #2576 (package READMEs, closed), #2766 (where
  the request came up)
- Follow-ups: F1, F2, F4 (issue numbers to be added)
- Related PRs: #3389 (specification), #3422 (implementation)
- Related ADRs: see [Architectural Decisions](#architectural-decisions)
