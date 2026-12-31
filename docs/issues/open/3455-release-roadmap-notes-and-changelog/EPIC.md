---
schema-version: 1
doc-type: epic
status: planned
epic: null
github-issue: 3455
spec-path: docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-31 10:52"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/release_process.md
    - docs/release-process/tracker.md
    - docs/release-process/workspace-packages.md
    - docs/templates/ISSUE.md
    - docs/templates/EPIC.md
---

<!-- skill-link: create-issue -->

# EPIC #3455 - Introduce a release roadmap, release notes and a changelog

## Goal

Give the tracker three release documents, each with one purpose, and the skills and checks that
keep them correct while the work goes on:

1. a **release roadmap** that says which work must be finished before a release and which waits;
2. **release notes** that say what an operator, a BitTorrent client author or a REST API user must
   know and do when upgrading;
3. a **changelog** that lists the merged changes of a release, of the types that decision D1 names.

Version 4.0.0 is the first release that uses them. It must not start its notes from scratch on the
day of the release.

## Why This Is Needed

Version 4.0.0 is planned, and it keeps being postponed: reviews keep finding bugs and security
issues that are fixed first, and several fixes bring breaking changes that belong in a major
release. Nothing tracks the scope of that release in one place, and nothing collects what its
users must know.

Findings of the research for this draft (read on `develop` at `7b94e011a`, 2026-12-30):

- **The scope of the release is scattered.** 82 specification files mention 4.0.0: 16 in
  `docs/issues/open/`, 29 in `docs/issues/drafts/` and 37 in `docs/issues/closed/`. Most of them say
  "in 4.0.0", "for 4.0.0" or "after 4.0.0" in their own prose or progress log; some mean the version
  of a package.
- **The GitHub milestone is stale.** The `v4.0.0` milestone has 24 closed issues and one open
  issue, #144, whose specification says that no implementation starts before 4.0.0 is released.
  The specification of EPIC #2491 links to that milestone as the roadmap.
- **Past releases had no written notes.** The body of the `v3.0.0` GitHub release, and of its
  pre-releases, is the list of pull request titles that GitHub generates. The `v2.3.0` release
  says "Release notes are a WIP".
- **The release is large.** Since `v3.0.0` (2024-10-02), `develop` has 1,354 merged pull requests
  and 10,923 non-merge commits: 8,002 `docs`, 763 `refactor`, 630 `fix`, 571 `test`, 473 `chore`,
  314 `feat`, 91 `ci` and 8 `perf`.
- **The breaking marker is not reliable.** 32 of those commits use `!` and 9 have a
  `BREAKING CHANGE` footer. The `commit-changes` skill describes neither.
- **Partial release notes already exist, in three places.** The section "Changes in 4.0.0" of
  `docs/logging.md` (10 points for operators), the configuration guide
  `packages/configuration/docs/migrate-v2-to-v3.md` (13 steps), and the specification of #2583,
  which lists the breaking changes of two packages "for its 4.0.0 release notes".
- **An ADR works around the gap.** The ADR
  `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  says "The tracker keeps no changelog", so a pull request that changes an error text lists the old
  and the new text in its description, "and the notes of the GitHub release summarize them".
- **The release process writes the notes last.** Step 7 of `docs/release-process/tracker.md` is
  the step that writes them, and it asks only for the raises of the MSRV, whose list step 1 keeps
  for it.
- **Packages have no notes.** A workspace package gets no GitHub release.
  `docs/release-process/workspace-packages.md` says "changelog entry (when the package keeps
  one)", and no package has a `CHANGELOG.md`.

## The Placement Rule

One question decides where a piece of information goes:

| The information is                                                 | It goes in        | Example                                                                                  |
| ------------------------------------------------------------------ | ----------------- | ---------------------------------------------------------------------------------------- |
| A decision about which release a piece of work belongs to          | The roadmap       | "Issue #3295 is in v4.0.0", "the rate-limiting design of EPIC #2411 is after v4.0.0"     |
| A change that a user of the tracker can see or must act on         | The release notes | "The configuration keys `max_connection_id_errors_per_ip` and `ip_bans_reset_interval_in_secs` were removed" |
| A merged change of a type the changelog lists (D1), and every breaking change | The changelog | A refactor, a fix, a feature; a change with a release note is here too only when its type is listed or it is breaking |

- A **user** is an operator who runs the tracker, the author of a BitTorrent client that talks to
  it, or a user of the REST API or the health check API. A developer who depends on a published
  workspace crate is a user of that package, not of the tracker; see subissue 8.
- A person who runs the console client `tracker_client` is a user of that tool, not of the tracker.
  A visible change of the tool goes in its own README, `console/tracker-client/README.md`, which
  already lists breaking changes, and moves with the tool when it gets its own repository. The
  release notes of the tracker have one fragment that links to that README, not one per change. It
  takes the number of EPIC #2758, which owns the breaking changes of the tool.
- A change is **visible** when it changes something one of those users reads, writes or relies
  on: a configuration key, its default or its validation; a command-line argument or an exit code;
  a log line or field covered by the logging convention; a response, a status code or a field of
  an API; the name, the type or the meaning of a metric; the behaviour of a tracker protocol; the
  container image; the minimum supported Rust version.
- A changed **error text** is a visible change too, because operators and API users read it, so it
  gets a short release note. The note does not make the text a contract: the error-texts ADR still
  says that any text may change in any release. The list of the old and the new texts stays in the
  description of the pull request, as that ADR asks, and the note summarizes it.
- A release note says what changed and what the user must do. The detail stays in its owning
  guide (for example `docs/logging.md` or the configuration migration guide), and the note links
  to it. The same text is not kept twice.
- The roadmap says **which release**. The specification of an issue says **what the work
  contains**. When they disagree about the release, the roadmap wins; about the content of the
  work, the specification wins.

## Scope

### In Scope

- An ADR that adopts the three documents and the placement rule, and amends the sentence of the
  error-texts ADR that says the tracker keeps no changelog.
- `docs/releases/README.md`, with the placement rule and the life of each document.
- The roadmap, `docs/releases/roadmap.md`, with a row for the current work.
- The release notes of v4.0.0 as one fragment file per change in `docs/releases/v4.0.0/notes/`,
  assembled when the release is cut.
- A root `CHANGELOG.md` generated when a release is cut, and the tool configuration that
  generates it.
- The changes to the templates, the skills and the release process that make agents and
  contributors keep the documents updated.
- The mechanical checks listed in [Guardrails](#guardrails).
- A backfill of the visible changes already merged for v4.0.0.
- A design for the notes of the published workspace packages.

### Out of Scope

- Releasing version 4.0.0, and bumping the version in `Cargo.toml`.
- Deciding the scope of 4.0.0 item by item. The roadmap records the maintainer's decisions; this
  EPIC only gives them a place.
- Rewriting the statements about 4.0.0 in existing specifications. They stay as history.
- Release notes or a changelog for releases before 4.0.0.
- A check that guesses from the changed paths of a pull request whether a release note is needed.
  See [Guardrails](#guardrails).
- The files of issue #3295, which its own session is editing.

## Decisions

The maintainer answered these questions on 2026-12-30, in the session that drafted this EPIC. He
accepted the recommended answer of each one.

**Changed on 2026-12-31, not confirmed yet.** The reviews of pull request #3456 led to changes that
the maintainer has not confirmed one by one. The author of the ADR (subissue 1) asks him before
copying them, unless this paragraph says that he confirmed them:

- D2: a fragment takes the number of its pull request when the change has no issue.
- D5: what an `undecided` row holds, and the three forms of the "Release notes" section.
- D6, through [Guardrails](#guardrails): G3 reads only specifications, so it does not see an open
  issue without one; G4 reads every issue specification that a change adds; G5 also asks for the
  section itself and for a fragment that is written; G4 and G5 leave EPICs out; and the review steps
  of `review-pr` for a subissue, `structured-runtime-logging`, `update-dependencies`,
  `cleanup-completed-issues` and `release-new-version` are new or say more.
- D7: the backfill also reads the descriptions of the pull requests, the README of the console
  client, the operator guide and the list of the raises of the MSRV.
- The [placement rule](#the-placement-rule): a changed error text needs a release note, and a
  visible change of the console client goes in its README.
- The order: subissue 8 is approved before #2583 publishes its first crate.

The other decisions, D1, D3, D4 and D8 to D10, decide the same as on 2026-12-30.

| ID  | Question                                                 | Decision                                                                                                                                                                                                                                   | Rejected, and why                                                                                                                                                                         |
| --- | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1  | Is the changelog generated or written by hand?           | Generated when the release is cut, with one entry per merged pull request, filtered by commit type, and committed as `CHANGELOG.md` in the release commit. It is not edited between releases. The subissue chooses the tool.               | A hand-written file with an "Unreleased" section: every pull request would edit the same file, and parallel work would conflict. The list GitHub generates: it is not in the repository and is not filtered. |
| D2  | Are the release notes one draft file or one file per change? | One fragment file per change, named `{number}-{slug}.md` after its issue, or after its pull request when it has no issue, with its audience and its kind, assembled into the final notes when the release is cut. The guides that exist stay as the detailed source.                                     | One draft file per release: merge conflicts, and no simple check. The text kept in the issue specification: specifications are archived, and collecting the texts would be manual.         |
| D3  | Where do the documents live?                             | `docs/releases/README.md` (the rule), `docs/releases/roadmap.md`, `docs/releases/v{version}/notes/` (the fragments), and `CHANGELOG.md` at the root.                                                                                        | A root `ROADMAP.md`: one more file at the root.                                                                                                                                           |
| D4  | Is there one roadmap, or one per package?                | One roadmap, for the tracker. The notes of the packages are designed in a late subissue, after the tracker's documents work.                                                                                                                | Leaving packages out: #2583 publishes about 20 crates, two or three of them at 4.0.0 and the others at 0.1.0. The three documents for every package now: too much before the design is proven.                                          |
| D5  | Which is the source for "in or out of the release"?      | The roadmap, written by hand, with one row per decision: an EPIC, or a subissue when its release differs from its EPIC's. Values: `v4.0.0`, `after v4.0.0`, `undecided`. A row holds the decision, its date and its reason; an `undecided` row holds the date it was listed and what the decision waits for. The `Subissues` table of an EPIC keeps order and status only. The need for a release note is recorded in the issue specification, not in the row. | A field in the frontmatter of each specification: it cannot hold work that has no specification yet, such as the rate-limiting design of EPIC #2411. The GitHub milestone: against Engineering Policy 9, and already stale. |
| D6  | Which guardrails are checks and which are review steps?  | As listed in [Guardrails](#guardrails).                                                                                                                                                                                                    | A path-based check in the first version: it would produce false alarms before the mechanism is proven.                                                                                    |
| D7  | Is the merged work for v4.0.0 backfilled?                | Yes: from the existing documents (the guides, the README of the console client, the lists of #2583, the commits marked as breaking, the closed specifications that say "breaking"), plus one pass over the titles and the descriptions of the merged `feat`, `fix` and breaking pull requests. | No backfill: the notes would miss the configuration overhaul. A backfill from the documents only: not complete enough.                                                                    |
| D8  | Is the decision recorded in an ADR?                      | Yes, written by subissue 1.                                                                                                                                                                                                                | -                                                                                                                                                                                         |
| D9  | Do the new checks wait for the architecture decision of EPIC #2003? | No. They go ahead of it as an approved exception, as issue #3374 did.                                                                                                                                                           | Review steps only until that decision: the documents would drift during the busiest period, as the milestone did.                                                                         |
| D10 | Is the check its own crate or a mode of an existing one? | A mode of `frontmatter-validator` for the parts that read specifications and the archive move, so two tools do not parse specifications. The subissue that adds the roadmap check decides, after reading the tool, whether it is the same tool or a small separate one. | A new crate for everything: a second parser of specifications.                                                                                                                            |

Notes on the decisions:

- **D1, the types.** The subissue fixes the list. The starting point is: `feat`, `fix`, `perf`,
  `refactor`, `revert` and `build` are listed, any breaking change is listed whatever its type,
  and `docs`, `test`, `ci`, `chore` and `style` are left out, so a dependency update titled
  `chore: update dependencies` is not in the changelog, also when it raises the MSRV and so has a
  release note. An entry per pull request, not per
  commit, because the repository keeps the intermediate commits of a branch, including a mistake
  and its correction.
- **D2, frontmatter.** A fragment gets frontmatter only when the frontmatter model of EPIC #2264
  has a profile for it. Until then its audience and its kind are in its body, in a fixed form that
  subissue 4 defines.
- **D2, a change without an issue.** Some visible changes have no issue, for example a security fix
  disclosed by its pull request (#3294) or a raise of the MSRV in a routine dependency update. Their
  fragment takes the number of the pull request, and its author adds it once the pull request is
  open, and then names it in the description. GitHub numbers issues and pull requests in one sequence, so two fragments cannot collide.
- **D5, the specification marker.** The need for a release note is a section "Release notes" of the
  body of the issue specification, not a frontmatter field, for the same reason. It has one of three
  forms: "not needed", with the reason; "needed, not written yet"; or the file name of the fragment.
  A draft has no issue number yet, so it uses one of the first two, and the implementation replaces
  the second with the third. The file name is written without its folder, because the folder names the
  release and only the roadmap says that.
- **D9.** The exception must also be recorded in the specification of EPIC #2003, under
  "Decisions Recorded on This EPIC". Subissue 3 does it in its spec-only pull request.

### Input From the Coordinator of EPIC #2003

The maintainer asked for the opinion of the session that coordinates EPIC #2003 (automation and
guardrails). Its answer of 2026-12-30 is input, not a decision:

- No conflict of purpose. A check for the roadmap fits the first design principle of that EPIC,
  to maximize determinism.
- **Frontmatter.** EPIC #2264 owns the frontmatter contract and `frontmatter-validator`. A new
  field, or frontmatter in a new class of document, needs a profile in its model first (its rows
  2.3 and 3).
- **Archiving.** Issue #3374 adds a mode of `frontmatter-validator` that fails when a
  specification is archived with unsettled boxes, in the pre-commit hook and in `Docs Lint`. The
  check "no archive while a required fragment is missing" has the same trigger: it reuses the
  detection of #3374 and lands after it.
- **Skills and templates.** Issues #3374, #2969 and #2980 edit `create-issue`,
  `open-pull-request`, `cleanup-completed-issues`, `implement-task`, `review-task`,
  `commit-changes` and `docs/templates/ISSUE.md`; issues #2503 and #2982 edit `review-pr`. One
  writer per file at a time: a subissue of this EPIC does not run while one of those is in
  progress on the same file.
- **Titles.** A changelog generated from pull request titles depends on the title rules, which
  `open-pull-request` owns.
- **Same shape.** The check that the draft specification of pull request #3442 proposes (every
  workspace member has a row in the Package Catalog) compares a table in a document with a generated list, as the roadmap coverage
  check does.

## Guardrails

Mechanical checks, run by the pre-commit hook and the `Docs Lint` workflow:

| ID  | Check                                                                                                                     | Added by   |
| --- | ------------------------------------------------------------------------------------------------------------------------- | ---------- |
| G1  | The roadmap parses: every row has an issue or the mark "no specification yet", a release value, a date and a reason. In an `undecided` row they are the date it was listed and what the decision waits for. | Subissue 3 |
| G2  | Every row that names a specification points to one that exists.                                                           | Subissue 3 |
| G3  | Every specification in `docs/issues/open/` and `docs/issues/drafts/` is covered by a row, its own or its EPIC's.          | Subissue 3 |
| G4  | Every issue specification that a change adds to `docs/issues/drafts/` or `docs/issues/open/`, or renames into them, has the "Release notes" section, with one of its three forms (see the note on D5). | Subissue 5 |
| G5  | An issue specification is not moved or added to `docs/issues/closed/` while its "Release notes" section is missing or says "needed, not written yet", or while no `docs/releases/v*/notes/` folder has the fragment it names. | Subissue 5 |
| G6  | Every fragment has the fixed form (audience, kind, issue or pull request) and a file name that starts with that number. | Subissue 5 |

G4 and G5 read what a change adds or renames, as the check of #3374 does, because a specification
does not record which template it was written from. A specification that is already open when they
land needs no edit until it is archived; then G5 asks for its section. This covers open work with
breaking changes, such as #3388 and #3405. Both checks read issue specifications only. An EPIC
specification has no "Release notes" section, because its subissues carry the notes.

How G3 finds the EPIC of a specification: from its `epic` field, or, for a draft, from its folder
name, which starts with the number of the EPIC or, when the EPIC is itself a draft, with the folder
name of that draft followed by `-si-` (for example `request-log-levels-si-1-...`).

Limits of G3, which reads only the tree:

- A subissue whose release differs from its EPIC's passes without its own row, because the EPIC's
  row covers it. The author (`create-issue`) and the reviewer (`review-pr`) ask that question.
- An open issue without a specification is not seen. It gets its row with its specification, or
  earlier when the maintainer adds one marked "no specification yet".

Review steps, written in the skills:

| Skill                                    | Step                                                                                                                                          | Added by      |
| ---------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| `create-issue`                           | Add or check the roadmap row of the new work, and link to the roadmap instead of stating the release in the specification.                    | Subissue 2    |
| `create-issue`                           | Fill the "Release notes" section of the specification.                                                                                        | Subissue 4    |
| `review-pr`                              | For the specification of a subissue, ask whether its release differs from its EPIC's, so that it needs its own roadmap row.                   | Subissue 2    |
| `implement-task`                         | Write the fragment in the implementation pull request, and update the owning guide.                                                           | Subissue 4    |
| `structured-runtime-logging`             | For a visible log change, keep the entry in `docs/logging.md` and add a fragment that only links to it.                                       | Subissue 4    |
| `update-dependencies`                    | When the update raises the MSRV, or its author finds another visible change, add the fragment under the number of the pull request once it is open. The description template asks for it. | Subissue 4    |
| `open-pull-request`                      | Say in the pull request body which fragment the pull request adds, or that none is needed. When the fragment takes the number of the pull request, add both right after opening it.                                                    | Subissue 4    |
| `review-pr`, `review-task`               | Ask whether the diff changes something a user can see while the specification says that no note is needed. Only a reviewer can judge this.    | Subissue 4    |
| `cleanup-completed-issues`               | Before archiving, confirm that the fragment exists and that the roadmap row is still right. When an older specification has no "Release notes" section, write it from the diff of the merged change, not from its title: for a visible change, name its fragment, or add the fragment in the same pull request when it does not exist yet.                                                   | Subissue 5    |
| `commit-changes`, `open-pull-request`    | Mark a breaking change with `!` in the commit subject and in the pull request title, which stays a single line, and with a `BREAKING CHANGE` footer in the commit message only. | Subissue 6    |
| `release-new-version`                    | Confirm that every raise of the MSRV that step 1 of the process lists has its fragment, assemble the notes, generate the changelog, and move the roadmap to the next release.                                                         | Subissues 2, 4, 6 |

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

No subissue has a specification yet. Each one is drafted, reviewed and created when the
maintainer schedules it.

| Order | Issue                                                                  | Local Spec  | Status | Notes                                                                                             |
| ----- | ---------------------------------------------------------------------- | ----------- | ------ | ------------------------------------------------------------------------------------------------- |
| 1     | #[To be assigned] - ADR and placement rule for the release documents   | Not drafted | TODO   | Documentation only. Everything else depends on it.                                                |
| 2     | #[To be assigned] - Release roadmap with the current work              | Not drafted | TODO   | After 1. Documentation, three skills, two templates, the release process.                         |
| 3     | #[To be assigned] - Check the roadmap                                  | Not drafted | TODO   | After 2. Code. Needs the exception of D9 recorded in EPIC #2003.                                  |
| 4     | #[To be assigned] - Release-note fragments and their review steps      | Not drafted | TODO   | After 1. Documentation, two templates, eight skills, the release process.                          |
| 5     | #[To be assigned] - Check the release notes                            | Not drafted | TODO   | After 4 and after issue #3374. Code.                                                              |
| 6     | #[To be assigned] - Generate the changelog when a release is cut       | Not drafted | TODO   | After 1. Tool configuration, three skills, the release process.                                   |
| 7     | #[To be assigned] - Backfill the release notes of v4.0.0               | Not drafted | TODO   | After 4. May be split by area when its specification is drafted. G6 checks its fragments once 5 is merged. |
| 8     | #[To be assigned] - Design the notes of the published packages         | Not drafted | TODO   | After 4, and before #2583 publishes its first crate. A design first; its implementation may become more subissues. |
| 9     | #[To be assigned] - Close-out                                          | Not drafted | TODO   | Last.                                                                                             |

### 1. ADR and placement rule

- **Artifacts:** an ADR in `docs/adrs/` that adopts the three documents, the placement rule and
  decisions D1 to D5; `docs/releases/README.md` with the rule and the life of each document; an
  entry in `docs/index.md`; an amendment of the sentence "The tracker keeps no changelog" in the
  error-texts ADR, as the `create-adr` skill says an accepted ADR is amended. The amendment keeps
  both halves of the ADR's rule: the pull request that changes a text still lists the old and the
  new one in its description, before and after the fragments exist, and the release notes summarize
  them, from subissue 4 on through a fragment. Also one prerequisite in the specification of #2583:
  subissue 8 is approved before the first crate is published, so that whoever starts the publication
  reads it there.
- **Skills:** none.
- **Checks:** none.

### 2. Release roadmap with the current work

- **Artifacts:** `docs/releases/roadmap.md`, with one section per release value and one row per
  decision (issue or "no specification yet", title, decision date, reason, link to the
  specification). It starts with a row for every EPIC and every issue that is not a
  subissue among the open and the draft specifications; a row whose release the maintainer has not
  decided is `undecided`. On 2026-12-31 that is between 60 and 70 rows.
  The first rows are those of issue #3295 (`v4.0.0`) and of the rate-limiting design of EPIC #2411
  (`after v4.0.0`, no specification yet). `docs/templates/EPIC.md` and `docs/templates/ISSUE.md`
  say that the roadmap decides the release and that the `Subissues` table keeps order and status.
  A step of `docs/release-process/tracker.md` moves the roadmap to the next release: the rows of
  finished work leave the table. Work that is still open keeps a row, for example an EPIC with
  subissues left for a later release: its row becomes `undecided` until the maintainer decides it, so
  G3 still passes. The rows after the released version are decided again.
  `docs/security/operator-guide.md` links to the roadmap for the release scope that it states today
  in "Planned Before 4.0.0" and "Known Gaps"; its advice to operators stays there.
- **Skills:** `create-issue` (add or check the row; link to the roadmap), `review-pr` (the row of a
  subissue whose release differs) and `release-new-version` (move the roadmap).
- **Checks:** none yet; the pull request is reviewed row by row by the maintainer, because each
  row is his decision.
- **Open question for its specification:** whether the GitHub milestone `v4.0.0` is kept as a
  mirror of the roadmap or closed. It is the maintainer's action on GitHub either way.

### 3. Check the roadmap

- **Artifacts:** the entry for the exception of D9 in the specification of EPIC #2003.
- **Skills:** `run-linters` or `run-pre-commit-checks`, where the new step is listed.
- **Checks:** G1, G2 and G3, in the pre-commit hook and in `Docs Lint`. The specification decides
  the tool (D10) after reading `frontmatter-validator` and the draft specification of pull request #3442.

### 4. Release-note fragments and their review steps

- **Artifacts:** `docs/releases/v4.0.0/notes/README.md` with the form of a fragment (audience:
  operator, client or API user; kind: breaking change, deprecation, behaviour change, addition, fix,
  security fix or upgrade step; issue or pull request; what changed; what to do; link to the owning
  guide), and the header that says the
  notes are incomplete until the release is cut; the "Release notes" section of
  `docs/templates/ISSUE.md`; the question about the fragment in
  `docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md`; the step of `docs/release-process/tracker.md` that
  confirms that every raise of the MSRV listed in its step 1 has a fragment, and the one that assembles the
  fragments into the body of the GitHub release and into `docs/releases/v4.0.0/release-notes.md`.
  The fragment of issue #3295 is the first example of the form: two removed configuration keys, four statistics
  of API v1 that are always `0`, and no reply to an invalid UDP connection ID under `strict`.
  If #3295 is not merged when this subissue lands, its implementation adds that fragment, and the
  example is a change that is already merged, such as the mandatory database TLS mode of #3356.
- **Which text leads:** the fragments until the release is cut. After that,
  `docs/releases/v4.0.0/release-notes.md` leads and the body of the GitHub release is a copy of it:
  a correction is made in the file first. The fragments stay as the record of the source and are not
  edited any more.
- **Skills:** `create-issue`, `implement-task`, `open-pull-request`, `review-pr`, `review-task`,
  `structured-runtime-logging`, `update-dependencies`, `release-new-version`.
- **Checks:** none; they are subissue 5.
- **Constraint:** `docs/logging.md` and the configuration migration guide stay the owners of
  their detail. The section "Changes in 4.0.0" of `docs/logging.md` is not moved. Section 8 of the
  ADR `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md` and step 5 of the
  `structured-runtime-logging` skill stay valid: a visible log change still gets its entry in that
  section. The skill gets one more step, a fragment that only links to the entry.

### 5. Check the release notes

- **Artifacts:** none besides the check and its documentation.
- **Skills:** `cleanup-completed-issues`, and the skill that lists the pre-commit steps.
- **Checks:** G4, G5 and G6. G5 reuses the detection of archive moves that issue #3374 adds, so
  it starts after #3374 is merged.

### 6. Generate the changelog when a release is cut

- **Artifacts:** the configuration of the tool the specification chooses (for example
  `git-cliff`), with the reason for the choice; the list of types of D1; the step of
  `docs/release-process/tracker.md` that generates `CHANGELOG.md` in the release commit; evidence
  of a trial run over `v3.0.0..develop`, with what the titles of that range do not classify.
- **Skills:** `commit-changes` and `open-pull-request` (the breaking marker and the title rules
  the tool relies on), `release-new-version`.
- **Checks:** the specification decides whether the configuration is checked in CI, for example
  with a dry run, or only when a release is cut.

### 7. Backfill the release notes of v4.0.0

- **Artifacts:** the fragments of the visible changes merged since `v3.0.0`, each linked to its
  issue or pull request, and a coverage record that says which sources were read and what was not
  covered.
- **Sources:** `packages/configuration/docs/migrate-v2-to-v3.md`, the section "Changes in 4.0.0"
  of `docs/logging.md`, `docs/security/operator-guide.md`, `console/tracker-client/README.md` (for
  the one fragment that links to it), the lists of #2583, the commits marked as breaking, the closed
  specifications that say "breaking", and one pass over the titles and the descriptions of the
  merged `feat`, `fix` and breaking pull requests. The descriptions are read too, because a title
  can hide a visible change: #3425 reads as a dependency migration. They also hold the lists of
  changed error texts. The raises of the MSRV have `chore` titles, so that pass misses them: the
  command in step 1 of `docs/release-process/tracker.md` lists them.
- **Skills:** none.
- **Checks:** G6 covers the fragments it adds, once subissue 5 is merged. G6 reads the whole folder, so
  this subissue does not have to wait for it.

### 8. Design the notes of the published packages

- **Artifacts:** a design, as an ADR or a section of `docs/releases/README.md`, for where the
  breaking changes of a published crate are recorded and what
  `docs/release-process/workspace-packages.md` means by "changelog entry". It moves the lists
  that #2583 keeps in its specification to that place.
- **Order:** #2583 publishes crates before the tracker release, so the design is approved before its
  first crate is published. If #2583 is ready earlier than the default order allows, this subissue
  moves forward: it needs subissue 4, not subissue 6.
- **Skills:** `release-workspace-package`, if the design changes its steps.
- **Checks:** decided by the design.

### 9. Close-out

- **Artifacts:** the acceptance criteria of this EPIC reviewed, the retrospective or the reason
  for none, and the specification archived.

## Delivery Strategy

The roadmap comes first, because until it exists nothing says which work belongs to the release whose
notes and changelog the other subissues prepare. No check compares those two documents with it.
The order of the table is the default order, one subissue at a time:

- Subissues 2, 4 and 6 each need only subissue 1, but they edit the same skills
  (`create-issue`, `open-pull-request`, `release-new-version`) and
  `docs/release-process/tracker.md`, so they do not run in parallel. Subissues 2 and 4 also both
  edit `review-pr`.
- A subissue that edits a skill or a template does not start while an issue of EPIC #2003 is in
  progress on the same file (#3374, #2969, #2980, #2503, #2982). The coordinator checks this
  before proposing each subissue.
- Subissue 5 waits for issue #3374. Subissues 6 and 7 do not wait for subissue 5.
- Subissue 8 is approved before #2583 publishes its first crate.
- Subissues 3 and 5 are code. All the others are documentation, templates and skills.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an
   issue-local retrospective for reusable lessons, material design changes, or
   meaningful deviations from the plan; otherwise record why one was unnecessary
   in the issue progress log.

### Phase 1 - The rule and the roadmap (subissues 1 to 3)

- Outcome: one place says what is in v4.0.0, and a check keeps it complete.
- Exit criteria: the ADR is accepted, the roadmap has a row for all current work, and G1 to G3
  run in the pre-commit hook and in CI.

### Phase 2 - Release notes and changelog (subissues 4 to 7)

- Outcome: every new visible change brings its note, and the changes already merged have theirs. A
  release can be cut with its notes and its changelog.
- Exit criteria: the review steps are in the skills, G4 to G6 run, the backfill has its coverage
  record, a trial changelog of `v3.0.0..develop` is recorded, and the release process has the new
  steps.

### Phase 3 - Packages and close-out (subissues 8 and 9)

- Outcome: the notes of the published packages have a design.
- Exit criteria: the package design is approved and the EPIC is closed out.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer
- [x] GitHub epic issue created and issue number added to this spec
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update at the end of this list, not at the end of the document.
When an AI agent did the work, name its model after the agent, for example
`GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to the
model that produced them.

The log is append-only: never change or delete an entry. Correct a wrong entry with a new dated entry
that names the one it corrects.

Spec progress logs follow the rules in "Statements in Your Own Records" of
`.claude/skills/process-pr-review/SKILL.md`, including when to write an entry about a push, reply
or resolution and where its time comes from.

Take `last-updated-utc` and the time of an entry from the clock (`date -u`), read right before the
edit. An entry about an event whose time Git, the command output or GitHub gives takes that time
instead. A decision given in a session takes `date -u` when it is recorded, and the entry also names
the date of the decision when that is another day. No time is later than the commit that records it.

- 2026-12-30 16:56 UTC - Claude Code (Claude Fable 5.2) - Drafted this EPIC after read-only research on `develop` at `7b94e011a`. The maintainer decided on 2026-12-30, in the session of issue #3295, to open it, and answered the ten design questions in the drafting session the same day by accepting the recommended answer of each (D1 to D10). The coordinator session of EPIC #2003 gave the input recorded in "Input From the Coordinator of EPIC #2003". No GitHub issue exists yet.
- 2026-12-30 17:58 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft on 2026-12-30 in the drafting session. Created issue #3455 as the contributor account; GitHub stored no `EPIC` label, because that account has no push access, so a maintainer has to add it. Moved the specification to `docs/issues/open/` on the branch `3455-release-roadmap-notes-and-changelog-spec` for a spec-only pull request. No subissue is created yet.
- 2026-12-31 09:47 UTC - Claude Code (Claude Opus 5.6) - Changed the specification after the review 6572498099 of da2ce7 on pull request #3456, at the maintainer's request in the drafting session on 2026-12-31. The changes refine the text of D2 (a fragment can take the number of a pull request), D5 (what an `undecided` row holds) and D7 (the backfill also reads the descriptions of the pull requests, the operator guide and the README of the console client). They also add the kinds addition, fix and security fix, state the limits of G3, and tie G4 and G5 to what a change adds. The wording is the agent's: the maintainer has not confirmed each refinement one by one.
- 2026-12-31 10:38 UTC - Claude Code (Claude Opus 5.6) - Three commits after the entry of 2026-12-31 09:47 UTC changed the specification and had no entry: AC3 names the `structured-runtime-logging` skill, G5 reads issue specifications only, and the changelog example follows the filter by type (the last two after the review 6572783018 of greptile-apps[bot]). The review 6573148832 of da2ce7 then led to these changes: the "Release notes" section has three forms, the archive step says who writes a missing section, `update-dependencies` writes the fragment of a raise of the MSRV, subissue 1 adds the order of subissue 8 to the specification of #2583, and "Decisions" lists what changed on 2026-12-31 and waits for the maintainer. That list completes the entry of 09:47 UTC, which named neither D6 nor the placement rule.
- 2026-12-31 10:52 UTC - Claude Code (Claude Opus 5.6) - After the review 6573275301 of coderabbitai[bot], the step that moves the roadmap keeps a row for work that is still open, and the EPIC has its own manual verification scenarios (M1 to M4).

## Acceptance Criteria

- [ ] AC1: An accepted ADR records the three documents, the placement rule and decisions D1 to D5, and the error-texts ADR no longer says that the tracker keeps no changelog.
- [ ] AC2: `docs/releases/roadmap.md` covers every specification in `docs/issues/open/` and `docs/issues/drafts/` with a row, its own or its EPIC's, within the limits stated in [Guardrails](#guardrails), and checks G1 to G3 fail in the pre-commit hook and in CI when one is missing or malformed.
- [ ] AC3: The issue template has the "Release notes" section, and `create-issue`, `implement-task`, `open-pull-request`, `review-pr`, `review-task`, `structured-runtime-logging`, `update-dependencies` and `cleanup-completed-issues` have the review steps of [Guardrails](#guardrails).
- [ ] AC4: Checks G4 to G6 fail in the pre-commit hook and in CI on a missing section in an added specification, a missing section or fragment at archive time, and a malformed fragment.
- [ ] AC5: `docs/releases/v4.0.0/notes/` has the fragments of the visible changes merged since `v3.0.0`, with a coverage record of the sources read.
- [ ] AC6: The release process and the `release-new-version` skill say how to assemble the release notes, how to generate `CHANGELOG.md` and how to move the roadmap to the next release, and a trial changelog of `v3.0.0..develop` is recorded as evidence.
- [ ] AC7: `commit-changes` and `open-pull-request` describe the breaking marker.
- [ ] AC8: A design for the notes of the published packages is approved, and the lists kept in the specification of #2583 have their place.
- [ ] AC9: All required subissues are created and linked, and their order and dependencies are current.
- [ ] AC10: Every completed subissue includes automated verification evidence, manual verification evidence, a post-implementation acceptance criteria review and an implementation completion review.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | -        |
| AC2   | TODO                   | -        |
| AC3   | TODO                   | -        |
| AC4   | TODO                   | -        |
| AC5   | TODO                   | -        |
| AC6   | TODO                   | -        |
| AC7   | TODO                   | -        |
| AC8   | TODO                   | -        |
| AC9   | TODO                   | -        |
| AC10  | TODO                   | -        |

### Manual Verification Scenarios

They check the EPIC as a whole, after subissue 7 and before the close-out. Each subissue has its own
scenarios. The commands that ran, their output and the result go in
`manual-verification-evidence.md`, next to this file.

| ID  | Scenario                              | Steps                                                                                                                                                                                                 | Expected result                                                                                                                        | Status | Evidence |
| --- | ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | ------ | -------- |
| M1  | New work cannot miss the roadmap      | On a scratch branch, add a draft specification without a roadmap row, stage it and run `./contrib/dev-tools/git/hooks/pre-commit.sh`. Add the row and run it again.                                      | The first run fails and names the specification. The second passes.                                                                     | TODO   | -        |
| M2  | A visible change cannot lose its note | On a scratch branch, move an open issue specification whose section says "needed, not written yet" to `docs/issues/closed/`, stage it and run the same hook. Add the fragment, name it and run it again. | The first run fails and names the missing fragment. The second passes.                                                                 | TODO   | -        |
| M3  | The documents of a release            | On a scratch branch, follow the steps of `docs/release-process/tracker.md` that assemble the notes, generate `CHANGELOG.md` and move the roadmap, for v4.0.0, without a tag or a push.                    | Every fragment is in the notes, the changelog lists only the types of D1 and the breaking changes, and G1 to G6 pass on the result.     | TODO   | -        |
| M4  | A reader finds what to do             | Pick three visible changes of the backfill, one of each audience. Starting from the assembled notes, follow the links to the owning guide.                                                             | Each note says what changed and what to do, and its link reaches the detail.                                                           | TODO   | -        |

## Risks and Trade-offs

- **The roadmap is a second place for scope.** Mitigation: the placement rule says which document
  wins on which question, the templates say it too, and G3 keeps the roadmap complete.
- **The roadmap becomes stale, as the milestone did.** Mitigation: G1 to G3, the step in
  `create-issue`, and the step of the release process that moves it to the next release.
- **A visible change is merged without a note.** No check can decide what is visible. Mitigation:
  the specification must say "not needed" with a reason, and the reviewers ask the question. A
  path-based check can be added later if notes are still missed.
- **The generated changelog is only as good as the titles.** Mitigation: the trial run of
  subissue 6 shows what the titles of the range do not classify, and the breaking changes are in
  the release notes, which do not depend on the titles.
- **The backfill is not complete.** 1,354 pull requests were merged since `v3.0.0`. Mitigation:
  its coverage record says what was read, and the notes carry the "incomplete" header until the
  release is cut.
- **More steps for every issue.** Each specification gets one more section, and each visible
  change one more file. Accepted: it is cheaper than writing the notes of a large release from
  the history.
- **Many sessions edit the same skills.** Mitigation: one subissue at a time, and the check
  against the issues of EPIC #2003 before each one starts.
- **The checks may have to move.** They go ahead of the architecture decision of EPIC #2003 (D9).
  Mitigation: they are modes of an existing tool where they read specifications (D10), so they
  move with it.

## References

- Related issues: #3295 (the first release note), #2411 (the first "after v4.0.0" row), #2003
  and #2264 (checks and the frontmatter model), #3374 (the archive check), #2583 (the breaking
  changes of the packages), #144 (the open issue of the stale milestone)
- Related PRs: #3442 (the draft specification of a check of the same shape)
- Related ADRs: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`,
  `docs/adrs/20260629000000_adopt_independent_package_versioning.md`,
  `docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md`
- Release process: `docs/release_process.md`, `docs/release-process/tracker.md`,
  `docs/release-process/workspace-packages.md`
- Existing partial notes: `docs/logging.md` ("Changes in 4.0.0"),
  `packages/configuration/docs/migrate-v2-to-v3.md`
- GitHub milestone: <https://github.com/torrust/torrust-tracker/milestone/5>
