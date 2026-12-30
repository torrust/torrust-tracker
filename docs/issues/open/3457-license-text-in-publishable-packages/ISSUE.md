---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: null
github-issue: 3457
spec-path: docs/issues/open/3457-license-text-in-publishable-packages/ISSUE.md
branch: "3457-license-text-in-publishable-packages-spec"
related-pr: 3459
last-updated-utc: "2026-12-30 19:08"
semantic-links:
  skill-links:
    - create-issue
    - add-workspace-member
    - create-workspace-package
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/add-workspace-member/SKILL.md
    - .claude/skills/create-workspace-package/SKILL.md
    - .claude/skills/create-workspace-package/references/package-kinds.md
    - docs/templates/PACKAGE-README.md
    - docs/licenses/LICENSE-AGPL_3_0
    - docs/licenses/LICENSE-MIT_0
    - docs/issues/open/2583-1669-first-publish-of-workspace-crates/ISSUE.md
    - docs/issues/open/2594-1669-extract-torrust-tracker-client-to-standalone-repo/ISSUE.md
    - docs/issues/open/269-review-dependency-licenses/initial-review.md
    - docs/issues/closed/2576-1669-update-all-package-readmes/ISSUE.md
    - LICENSE
---

<!-- skill-link: create-issue -->

# Issue #3457 - Every publishable package carries the full text of its declared license

## Goal

Each of the 21 publishable packages under `packages/` and `console/` has, in its own directory, the
full text of the license its `Cargo.toml` declares, so the tarball that `cargo publish` uploads
contains it. Four packages lack it today. The README template and the four READMEs say where the
text is.

## Background

### The rule

The maintainer decided the rule on 2026-12-28, in decision Q4 of the specification of issue #3386
(the `create-workspace-package` skill):

> Every publishable package carries the full text of the license its `Cargo.toml` declares.
> Unpublished packages carry none: the root `LICENSE` covers them.

The reason: `cargo publish` packs only the package directory, so a crate on crates.io contains a
license text only if a file sits in that directory, and a package must be usable on its own by a
third-party project. A license text that a package carries for code derived from another project is
outside the rule and stays: `packages/udp-protocol/LICENSE-APACHE` is there because that crate was
derived from an Apache-2.0 crate, as its README says.

Issue #3386 states the rule for new packages. It left the existing packages that break it, the
license lines of `docs/templates/PACKAGE-README.md` and the file names for the LGPL text to this
issue (its follow-up F1).

### Why now

The first publish of the workspace crates (#2583) uploads these packages to crates.io. A published
version cannot be changed, so a crate published without its license text stays without it until
its next release. The implementation of this issue, not only this specification, should be merged
before the first publish of any of the four packages.

### State on `develop`

Checked on 2026-12-28 against `develop` at `bd4d189bf` and again on 2026-12-30 at `6093bf78d`, with `cargo metadata --no-deps` and
`cargo package --list` (cargo 1.100.1, stable Rust toolchain of the workspace).

- 21 packages under `packages/` and `console/` are publishable (`publish` is not `false`).
- 18 declare `AGPL-3.0-only` through `license.workspace = true`. 17 of them have a `LICENSE` file
  that is byte-identical to the root `LICENSE` (the AGPL-3.0 text).
- 3 declare `license = "LGPL-3.0-only"` in their own `Cargo.toml`.
- No package sets `include`, `exclude` or `license-file`, so every tracked file of the package
  directory is packed, and nothing outside it.
- The unpublished packages (`publish = false`) have no license file, as the rule says.

The four packages that break the rule:

| Package                                | Crate                                         | Declared license | License files packed today      | README license link today                               |
| -------------------------------------- | --------------------------------------------- | ---------------- | ------------------------------- | ------------------------------------------------------- |
| `packages/swarm-coordination-registry` | `torrust-tracker-swarm-coordination-registry` | `AGPL-3.0-only`  | none                            | the root `LICENSE` on GitHub (`blob/develop/LICENSE`)   |
| `packages/tracker-client`              | `torrust-tracker-client-lib`                  | `LGPL-3.0-only`  | `docs/licenses/LICENSE-MIT_0`   | `https://www.gnu.org/licenses/lgpl-3.0.html`            |
| `packages/rest-api-client`             | `torrust-tracker-rest-api-client`             | `LGPL-3.0-only`  | `docs/licenses/LICENSE-MIT_0`   | `https://www.gnu.org/licenses/lgpl-3.0.html`            |
| `console/tracker-client`               | `torrust-tracker-client`                      | `LGPL-3.0-only`  | `docs/licenses/LICENSE-MIT_0`   | `https://www.gnu.org/licenses/lgpl-3.0.html`            |

Other facts that shape the work:

- The three LGPL READMEs have a "Legacy Exception" paragraph that grants MIT-0 to versions older
  than five years. Each of the three packages already carries `docs/licenses/LICENSE-MIT_0`, but the
  README links the copy in the repository root on GitHub, not the one that is packed.
- `docs/templates/PACKAGE-README.md` tells LGPL crates to link
  `https://www.gnu.org/licenses/lgpl-3.0.html`. Issue #2576 wrote that line because the repository
  had no LGPL text.
- The repository has no LGPL-3.0 text and no GPL-3.0 text anywhere. `docs/licenses/` holds
  `LICENSE-AGPL_3_0` and `LICENSE-MIT_0`.
- Issue #2594 (extract `console/tracker-client` to its own repository) already decided, in its Q3,
  that the new repository "carries the LGPL-3.0 text and the GPL-3.0 text it amends, plus the MIT-0
  legacy exception file". The file names chosen here are the ones that move there.

### The LGPL-3.0 text is two documents

LGPL-3.0 is not a complete license on its own. Its first paragraph says that it "incorporates the
terms and conditions of version 3 of the GNU General Public License, supplemented by the additional
permissions listed below". Its own text is 165 lines; the GPL-3.0 text it builds on is a second
document. So "the full text of the declared license" means both for an `LGPL-3.0-only` crate.

What others do:

- **GNU** recommends, in its "How to use GNU licenses for your own software" page, to ship the GPL
  text as `COPYING` and the LGPL text as `COPYING.LESSER`.
- **GitHub's license picker** writes one `LICENSE` file with the LGPL-3.0 text only.
- **crates.io** has no rule about license files. It reads the `license` field; it does not check
  that a license text is in the tarball.
- **Published Rust crates**: the two `LGPL-3.0` crates in this workspace's dependency graph,
  `bencode2json` 0.1.0 (a Torrust crate) and `openmetrics-parser` 0.4.4, each ship one `LICENSE`
  with the 165-line LGPL text and no GPL text (checked in the local cargo registry on 2026-12-28).
  Two crates are a small sample; no wider survey was made.

## Decisions

### Q1. Which files hold the LGPL-3.0 text in an LGPL package?

- **A: `LICENSE` (the LGPL-3.0 text, verbatim) plus `LICENSE-GPL` (the GPL-3.0 text, verbatim).**
  - Pros: every publishable package has a `LICENSE` that is exactly the license its `Cargo.toml`
    declares, so the README template and the future skill need one rule ("`LICENSE` in the package
    directory") with one addition for LGPL crates. Each file is an unmodified text, so tools that
    identify a license by its text (GitHub's detection, `cargo-deny`, `cargo-about`)
    recognize it. The suffix follows `LICENSE-APACHE` in `packages/udp-protocol`. After #2594, the
    root `LICENSE` of the client repository is detected by GitHub as LGPL-3.0.
  - Cons: not the names GNU recommends. A reader has to know why a GPL file is there (the README
    says so).
- **B: `COPYING` (GPL-3.0) plus `COPYING.LESSER` (LGPL-3.0).**
  - Pros: the GNU convention; known to people who package GNU software.
  - Cons: the file with the plain name, `COPYING`, holds the GPL, which is not the license the
    crate declares: a reader who opens it may think the crate is GPL. Three packages would follow
    a different naming scheme from the other 18 (`LICENSE`), so the template and the skill need two
    rules.
- **C: one `LICENSE` that holds both texts, one after the other.**
  - Pros: one file per package, the same name as in the other 18.
  - Cons: the file is no longer a verbatim copy of either text, so text-matching tools may not
    recognize it or may report GPL-3.0. It is harder to compare with the published texts.
- **D: one `LICENSE` with the LGPL-3.0 text only** (what `bencode2json`, `openmetrics-parser` and
  GitHub's picker do).
  - Pros: the simplest; the most common shape in the Rust ecosystem as far as the small sample
    shows.
  - Cons: the package does not carry the terms the LGPL text incorporates, so it does not meet "the
    full text" of the rule. It also differs from what #2594 Q3 decided for the client repository.

Recommendation: **A**.

A legal note, from an AI agent and not from a lawyer: whether shipping the LGPL text without the GPL
text (option D) meets the license's own conditions for people who redistribute the crate is a legal
question this specification does not answer. Options A, B and C all ship both texts, so the choice
among them is about naming and tooling, not about a legal point.

Answer (maintainer, 2026-12-30, in the session that drafted this specification): **A**. An LGPL
package holds `LICENSE` (the LGPL-3.0 text) and `LICENSE-GPL` (the GPL-3.0 text), both verbatim.

### Q2. How does the #2583 specification learn about this issue?

"This issue should merge before the first publish" was a sentence in this specification and in the
one of #3386, not a gate in the specification that publishes.

- **A: the spec-only pull request of this issue adds a prerequisite to the #2583 specification.**
  - Pros: whoever publishes works from that numbered list and cannot miss it.
  - Cons: this pull request changes the specification of another issue. #2594 did the same to
    #2583 in its own spec-only pull request.
- **B: only add this issue to the References of #2583.**
  - Pros: a smaller edit.
  - Cons: the order stays a sentence in two other specifications.

Answer (maintainer, 2026-12-30, in the session that drafted this specification): **A**. The
prerequisite is per crate. It applies to the three crates #2583 publishes that lack the text today:
`torrust-tracker-swarm-coordination-registry`, `torrust-tracker-client-lib` and
`torrust-tracker-rest-api-client`. The fourth package, `console/tracker-client`, is published from
its own repository by #2594, whose Q3 already requires both texts.

## Scope

### In Scope

- `packages/swarm-coordination-registry`: add `LICENSE`, byte-identical to the root `LICENSE`.
  Change the README license link to `./LICENSE`, as the other 17 AGPL packages write it.
- `packages/tracker-client`, `packages/rest-api-client` and `console/tracker-client`: add the
  LGPL-3.0 text as `LICENSE` and the GPL-3.0 text as `LICENSE-GPL` (Q1). Both are the plain-text versions
  published by the Free Software Foundation (`https://www.gnu.org/licenses/lgpl-3.0.txt` and
  `https://www.gnu.org/licenses/gpl-3.0.txt`), unmodified, and identical in the three packages.
- The READMEs of those three packages: the license section links the files in the package
  directory and says in one sentence why the GPL-3.0 text is there. The `MIT_0` link points to the
  package's own `docs/licenses/LICENSE-MIT_0`. The wording of the license notice and of the
  "Legacy Exception" does not change.
- `docs/templates/PACKAGE-README.md`: the license lines state the rule for both cases (AGPL crates
  link `LICENSE`; LGPL crates link `LICENSE` and `LICENSE-GPL`) and no longer send LGPL crates to `gnu.org`.
- A verification, recorded as evidence, that the tarball of each of the 21 publishable packages
  contains the text of its declared license (`cargo package --list`).
- The `create-workspace-package` skill (#3386, on `develop` since 2026-12-30): step 7 of its
  `SKILL.md` and the "License Text" section of its `references/package-kinds.md` say "the full text
  of the declared license" today. They name the files: `LICENSE` for every publishable package,
  plus `LICENSE-GPL` for an LGPL package.
- In the spec-only pull request of this issue, not in the implementation: the #2583 specification
  gets a new per-crate prerequisite ("this issue is closed", that is, its implementation is merged,
  for the three crates of Q2), a note in
  the checklist rows of those three crates, and a progress-log entry.
- New words for `project-words.txt`, if the spell checker asks for them.

### Out of Scope

- `packages/udp-protocol/LICENSE-APACHE`: outside the rule; it stays as it is.
- Changing the license any package declares, and the question of how the three LGPL crates relate
  to the AGPL crates they depend on (`http-protocol`, `udp-protocol`, `rest-api-protocol`). The
  dependency license review (#269) owns that.
- The `license-file`, `include` and `exclude` fields of `Cargo.toml`: none is needed, because the
  files sit in the package directory.
- An LGPL or GPL text in the root `docs/licenses/`: the root crate is AGPL and nothing would link
  it.
- An automated check that every publishable package has its license text. It is a guardrail tool,
  and where such tools live is an open decision of EPIC #2003; it is offered to that EPIC as a
  candidate.
- The unpublished packages and the developer tools under `contrib/dev-tools/`.
- Publishing any crate (#2583) and extracting the console client (#2594).

## Architectural Decisions

- Related ADRs: none. The rule is decision Q4 of issue #3386 and Q1 above; both are recorded in
  their specifications.
- ADRs to create: none known. The choice of file names is a convention, not an architectural
  decision.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. No behavior is broken: the rule did not exist when these packages were written.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Classification: `task`. It adds license files and edits documentation; it fixes no defect and adds
no product capability.

Strategy: one implementation PR after the spec PR is merged. The changes are small and independent
per package, but they share the template and the verification, so parallel streams would add
nothing.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                       | Notes / Expected Output                                                                                                                                                                                                              |
| --- | ------ | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T0  | TODO   | Compare this specification with the code   | The table of "State on `develop`" is checked again with the commands of M1 and corrected here first: a new publishable package, a changed `license` or a new `include`/`exclude` changes the list. Also reads the license lines of the `create-workspace-package` skill again. |
| T1  | TODO   | AGPL text in `swarm-coordination-registry` | `LICENSE` added, identical to the root `LICENSE`; README link is `./LICENSE`. Verified by AC1. Depends on T0.                                                                                                                         |
| T2  | TODO   | LGPL and GPL texts in the three LGPL packages | `LICENSE` and `LICENSE-GPL` in each package, with the SHA-256 of each file and the URL and date of download recorded in the evidence file. Verified by AC2. Depends on T0.                                                                    |
| T3  | TODO   | READMEs of the three LGPL packages         | License section and `MIT_0` link as In Scope says; `lychee` passes. Verified by AC3. Depends on T2.                                                                                                                                   |
| T4  | TODO   | README template and the skill | License lines of `docs/templates/PACKAGE-README.md`; step 7 and the "License Text" section of `create-workspace-package`; the skill validators pass. Verified by AC4 and AC5. Depends on T2.                                                                            |
| T5  | TODO   | Verify the 21 tarballs                     | Scenarios M1 and M2; evidence in `manual-verification-evidence.md`. Verified by AC6. Depends on T1 to T4.                                                                                                                             |

## Commit Points

| Task | Coherent change set                                      | Commit policy                                |
| ---- | -------------------------------------------------------- | -------------------------------------------- |
| T0   | Corrections to this specification, if any                | Commit after `linter all` passes.            |
| T1   | `LICENSE` and README link of `swarm-coordination-registry` | Commit after `linter all` passes.          |
| T2   | The license files of the three LGPL packages             | Commit after `linter all` passes.            |
| T3   | The three READMEs                                        | Commit after `linter all` passes.            |
| T4   | The template and the skill lines                         | Commit after `linter all` passes.            |
| T5   | Evidence file and specification progress                 | Commit after the scenarios are recorded.     |

Use a Conventional Commit message with the narrow scope (`docs`, or the package name) and sign
every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/license-text-in-publishable-packages/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-28 12:24 UTC - Claude Code (Claude Fable 5.2) - Checked the state against `develop` at `bd4d189bf` (21 publishable packages, four without the text of their declared license, no `include`, `exclude` or `license-file`) and drafted this spec with one open decision (Q1).
- 2026-12-30 17:48 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answer to Q1 (`LICENSE` plus `LICENSE-GPL`), given in the drafting session on 2026-12-30. Checked the state again against `develop` at `6093bf78d`: the four packages are unchanged, and the `create-workspace-package` skill now exists, so naming the files in it is in scope without a condition.
- 2026-12-30 17:57 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answer to Q2, given in the drafting session on 2026-12-30: the spec-only pull request adds this issue as a per-crate prerequisite of #2583.
- 2026-12-30 18:54 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft in the drafting session; GitHub issue #3457 created; spec moved to `docs/issues/open/`. The issue type `Task` was not stored (the contributor account cannot set it): a maintainer sets it. A spec-only pull request comes first; it also adds prerequisite 7 to the #2583 specification (Q2).
- 2026-12-30 19:00 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3459.
- 2026-12-30 19:08 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of PR #3459 (audit: `docs/pr-reviews/pr-3459-review/PR-REVIEW.md`, F1): the text now says that the implementation of this issue, not only its specification, is merged before the first publish, here and in prerequisite 7 of the #2583 specification.

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria
unticked.

- [ ] AC1: `packages/swarm-coordination-registry/LICENSE` exists and is byte-identical to the root `LICENSE`; the README of the package links `./LICENSE`.
- [ ] AC2: `packages/tracker-client`, `packages/rest-api-client` and `console/tracker-client` each hold the LGPL-3.0 text as `LICENSE` and the GPL-3.0 text as `LICENSE-GPL`; each text is identical in the three packages and identical to the plain-text version the Free Software Foundation publishes (SHA-256 recorded in the evidence).
- [ ] AC3: The README of each of the three LGPL packages links the license files and the MIT-0 file that sit in the package directory, and no longer links `gnu.org` or the repository root for a license text.
- [ ] AC4: The license lines of `docs/templates/PACKAGE-README.md` state the rule for AGPL and for LGPL crates and name `LICENSE` and `LICENSE-GPL`.
- [ ] AC5: Step 7 of the `create-workspace-package` skill and the "License Text" section of its `references/package-kinds.md` name `LICENSE`, and `LICENSE-GPL` for an LGPL package.
- [ ] AC6: For each of the 21 publishable packages under `packages/` and `console/`, `cargo package --list` shows the file or files that hold the text of its declared license.
- [ ] AC7: `packages/udp-protocol/LICENSE-APACHE` is unchanged, and no unpublished package gained a license file.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout`
  and `-- --skill-descriptions` (the skill is edited)
- `linter all` (it includes `lychee`, which checks the new relative links of the READMEs)
- The pre-commit script `./contrib/dev-tools/git/hooks/pre-commit.sh`

No Rust code changes, so no test is added and no coverage is measured.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                   | Human-oriented command/steps                                                                                                                                                                                                             | Expected Result                                                                                                                                         | Status | Evidence                                     |
| --- | ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Each tarball contains its license text     | On the committed branch, list the publishable packages under `packages/` and `console/` with `cargo metadata --no-deps --format-version 1`, and run `cargo package --list -p <crate>` for each (stable Rust toolchain of the workspace). | 18 AGPL crates list `LICENSE`; the 3 LGPL crates list `LICENSE`, `LICENSE-GPL` and `docs/licenses/LICENSE-MIT_0`; `torrust-tracker-udp-protocol` also lists `LICENSE-APACHE`. | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The texts are the published ones           | `sha256sum` of every added file, compared with the root `LICENSE` (AGPL) and with fresh downloads of the two `gnu.org` plain-text files.                                                                                                 | Every checksum matches its source.                                                                                                                      | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | A reader reaches the text from the README  | Open the README of each of the four packages on the branch on GitHub and follow each license link.                                                                                                                                       | Every link opens a file inside the same package directory.                                                                                              | TODO   | `manual-verification-evidence.md` section V3 |

Notes:

- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`
  when executing these scenarios. Record the commands, the cargo version and their output.
- If a scenario fails, record the failure and its diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned. M1 is a short shell loop; its exact text is recorded in the evidence file.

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

- **Copies drift.** 18 copies of the AGPL text and three copies of two more texts can diverge.
  Mitigation: license texts do not change; AC1, AC2 and M2 compare checksums. A permanent check is
  offered to EPIC #2003 (see Out of Scope).
- **A crate is published before the implementation of this issue merges.** Its first version would lack the text.
  Mitigation: this issue is a prerequisite in the #2583 specification (Q2), and #2583 is still
  blocked on other prerequisites.
- **The spell checker or the link checker reads the license texts.** The existing `LICENSE` files
  pass today. Mitigation: T2 runs `linter all`; an ignore entry is added only if a text fails.
- **Assumption:** the plain-text files on `gnu.org` are the reference texts of LGPL-3.0 and
  GPL-3.0.
- **Assumption:** the three LGPL crates keep their license. If #269 changes it, the files change
  with it.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a progress-log entry explaining why.

## References

- Related issues: #3386 (source of the rule, decision Q4, follow-up F1), #2583 (first publish of
  the workspace crates: the reason for the deadline), #2594 (client extraction, takes the same
  license files), #2576 (package READMEs, closed: wrote the current license lines), #269
  (dependency license review), #2003 (guardrails: candidate automated check)
- Related PRs: #3459 (specification)
- License texts: <https://www.gnu.org/licenses/lgpl-3.0.txt>, <https://www.gnu.org/licenses/gpl-3.0.txt>
- GNU naming recommendation: <https://www.gnu.org/licenses/gpl-howto.html>
