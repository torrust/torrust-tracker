---
semantic-links:
  related-artifacts:
    - .claude/agents/task-reviewer.md
    - .claude/agents/pr-reviewer.md
    - docs/agents/orchestration.md
---

# Agent Review Reports - Issue #2183 Adopt a calendar-based MSRV policy

> Append one completed independent-review entry at a time. Do not modify, reorder, or remove
> earlier entries. A correction is a new entry that names the earlier conclusion.

## Reports

### 2026-12-11 14:17 UTC - task-reviewer (pre-PR task review)

- Invocation scope: the whole implementation of [`ISSUE.md`](ISSUE.md), acceptance criteria AC1 to
  AC8 and the five generic criteria. The change is the six commits of the branch over
  `torrust/develop` (`docs(adrs): [#2183] add ADR for the calendar-based MSRV policy` to
  `docs(issues): [#2183] record the manual verification and the completion review`) plus one
  uncommitted edit of `manual-verification-evidence.md` (the `derive_more` count, 26 to 24).
- Inputs: the specification, `git diff torrust/develop...HEAD` (36 files), the ADR
  `docs/adrs/20261211135832_adopt_calendar_based_msrv_policy.md`, `evidence/`,
  `manual-verification-evidence.md`, `implementation-retrospective.md`, the root `AGENTS.md`, and
  the `review-task` skill.
- Evidence (all commands run by the reviewer on the branch):
  - Calendar: `evidence/rust-release-dates.txt` gives 1.98.0 on 2026-08-20, 1.99.0 on 2026-10-01
    and 1.100.0 on 2026-11-12. Three calendar months before 2026-12-11 is 2026-09-11, so 1.98 is
    the newest qualifying release; 1.99 qualifies from 2027-01-01. The ADR table and its
    "from 2027-01-01" statement agree. The dates themselves were not fetched again (no GitHub
    call in this review).
  - `sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml` prints one line, `1.98`.
  - `cargo metadata --no-deps --locked`: 37 packages, all with `rust_version` `1.98`.
    `git grep -c 'rust-version.workspace = true'` lists 37 manifests; the only literal is
    `Cargo.toml` line 90. The five tracked manifests with no `rust-version` are not workspace
    members (four under `contrib/dev-tools/experiments/sccache-docker/`, one under
    `docs/issues/closed/`).
  - `cargo +1.98 check --locked --workspace --all-targets --all-features`, own target directory,
    `RUSTC_WRAPPER` empty: exit `0` in 23 s. The same with `+1.97`: exit `101`,
    "rustc 1.97.1 is not supported by the following packages".
  - `git diff --exit-code torrust/develop -- Cargo.lock`: exit `0`. The only manifest in the diff
    is the root `Cargo.toml`, one line.
  - `testing.yaml`: the `msrv` job has no `needs`, reads the pin with the extraction command of
    the specification into a step output, and passes it to `dtolnay/rust-toolchain@stable`. Its
    four `uses:` values (`actions/checkout@v7.0.1`, `dtolnay/rust-toolchain@stable`,
    `mozilla-actions/sccache-action@v0.0.11`, `./.github/actions/enable-sccache`) are all in the
    file on `torrust/develop`, and the set of distinct `uses:` values of the file is unchanged.
    The number `1.98` is not in the workflow. The job on GitHub was not observed: no pull request
    exists yet.
  - Sweep `git grep -n -i -e msrv -e rust-version -- . ':!docs/issues/closed'`: 479 hits now.
    Outside this issue folder there are 167, identical to the stored `evidence/m5-msrv-sweep.txt`.
    Every one was read: 37 inheritance lines, the pin, the ADR and its index row, the job, the
    changed documents (all say `1.98`, the rule, or point at the manifest), historical records
    (`docs/pr-reviews/`, ADR `20261021190318` line 133, the I2P discussion evidence line 36), 24
    `derive_more` lines in 10 files, `project-words.txt` and `cspell.json`.
  - `linter all`: exit `0`.
  - Tests of the seven packages with changed Rust files (`cargo +1.98 test --locked --lib --bins`
    for `wait-for-pr-review`, `frontmatter-validator`, `torrust-tracker-axum-health-check-api-server`,
    `torrust-tracker-axum-http-server`, `torrust-tracker-axum-rest-api-server`,
    `torrust-tracker-axum-server`, `torrust-tracker-core`): exit `0`, 1010 passed, 0 failed. The
    full workspace test suite was not run.
  - Rust diff: 19 changed expressions in 10 files, all `Duration::from_secs` to
    `from_mins`/`from_hours` with the same value or `.map(..).unwrap_or_default()` to
    `.map_or_default(..)`. No function was added; no `use` line changed.
  - `cargo machete`: exit `1`, three findings (see finding 5).
- Acceptance-criteria matrix:
  - AC1 `PASS`: the ADR has the scope (repository-level), the rule with the three-month window and
    the month-end case, the dated table, alternatives A to G, the recomputation moments (point 3),
    the security exception (point 6), the held list (point 7), the reconsideration condition
    (point 8), the consequences, and no `- Status:` header; `docs/adrs/index.md` has its row.
  - AC2 `PASS`: `rust-version = "1.98"`; the reviewer's own computation gives 1.98; the progress
    log entry of 14:00 UTC records the computation.
  - AC3 `PASS`: 37 of 37 packages inherit; one literal in the tree.
  - AC4 `PASS`: job shape as specified, no new `uses:` value, the stated command exits `0` on
    1.98 locally. The run on GitHub belongs to the pull request and is not part of this result.
  - AC5 `PASS`: no hit of the sweep states a current floor other than `1.98`.
  - AC6 `PASS`: the split-policy paragraph is gone from `AGENTS.md` (lines 11 to 13 now state the
    rule and link the ADR); the ADR's last consequence records the supersession.
  - AC7 `PASS`: step 1b of the `update-dependencies` skill (both outcomes, the security
    exception), the held list after `cargo update`; `docs/release-process/tracker.md` steps 1 and
    7 and `docs/release-process/workspace-packages.md` "MSRV Floor" (both outcomes, the
    `git log -G` list since the previous tag "also when the recomputation was a no-op", release
    notes or changelog entry); both release skills point at them.
  - AC8 `PASS`: `Cargo.lock` equals `torrust/develop`.
  - `linter all` exits `0`: `PASS`.
  - Relevant tests pass: `PASS` (focused run above).
  - Manual scenarios executed and documented: `PASS`. M1 to M5 are recorded with commands and
    output, and the reviewer reproduced each result.
  - Acceptance criteria re-reviewed: `PASS` (this review).
  - Documentation updated: `PASS`.
- Findings:
  - 1 (Minor, repository convention): the recomputation step does not name the two prose copies
    of the number. `AGENTS.md` line 7 ("MSRV 1.98") and
    `.claude/skills/setup-dev-environment/SKILL.md` line 56 ("**1.98** since 2026-12-11") hold the
    literal, and step 1b of `.claude/skills/update-dependencies/SKILL.md` says only to raise
    `rust-version` in `Cargo.toml`. The first raise (possible from 2027-01-01) leaves both stale,
    which is the state AC5 forbids. The specification asked for the literal in both places, so
    this is not a failed criterion today. Remediation: add both files to the "Higher than the
    pin" bullet of step 1b, or drop the literals and point at the manifest.
  - 2 (Nit, contradicted statement): `manual-verification-evidence.md` line 162 says "220 hits".
    `evidence/m5-msrv-sweep.txt` has 220 lines, and the first is the command; the hits are 219.
  - 3 (Nit, contradicted statement): `implementation-retrospective.md` line 42 says "as five
    other issue folders do". `cspell.json` lines 27 to 34 have seven other issue-folder
    `evidence/*.txt` entries.
  - 4 (Nit): the uncommitted edit of `manual-verification-evidence.md` (24 lines, verified
    correct: 24 lines in 10 files, 12 sites) left `last-updated-utc` at "2026-12-11 14:12",
    before the edit. The M5 row of `ISSUE.md` still carries the specification's earlier figure
    ("26 lines at 13 sites when this specification was last verified"), which is a dated
    statement and was left.
  - 5 (Note, not caused by this change): the `cargo machete` baseline written in the
    specification (Out of Scope, and Automatic Checks) does not match the tree. The run reports
    three findings: `torrust-tracker` in `packages/e2e-tools/Cargo.toml`, `torrust-tracker` in
    `packages/hung-component-tracker/Cargo.toml`, and `torrust-tracker-client-lib` in a manifest
    under `docs/issues/closed/1348-1347-add-tests-udp-core/`; none in
    `packages/test-helpers/Cargo.toml`. The branch changes no dependency table and no `use`
    line, so the result cannot differ from `torrust/develop`; the reviewer did not run the tool
    on `torrust/develop` to confirm it. No implementer document claims a machete run.
  - 6 (Suggestion): the ADR's point 4 leaves out one sentence of the specification's rule ("Each
    published package version also carries its floor in the `rust-version` field crates.io
    shows"). Nothing in AC1 or T1 requires it.
  - Scope: the items beyond the plan are each explained. The Clippy fixes in 10 Rust files, the
    `cspell.json` entry and the v1 frontmatter of the PGO draft are in the progress log (14:03 and
    14:12 UTC) and the retrospective; the section added to
    `docs/templates/CARGO-DEPENDENCY-UPDATE-PR.md` is in the 14:12 entry and serves T5. The lint
    name `map_unwrap_or` was checked with `cargo clippy --explain`. The reviewer did not reproduce
    the Clippy failure on the bare one-line raise.
  - Function length, nesting and test design: nothing to report; the Rust changes replace
    expressions inside existing functions and test cases, with equal values.
  - Completion review: `implementation-retrospective.md` exists in the folder-style
    specification and records the material discovery (Clippy reads `rust-version`). Accepted,
    with finding 3.
- Specification updates: AC1 to AC8 and the five generic criteria ticked; the Acceptance
  Verification table filled; the checkpoints "Reviewer validated acceptance criteria and updated
  checkboxes" and "Independent reviewer reports recorded" ticked. Other checkpoints left to the
  implementer.
- Verdict: REVIEW PASSED
- Follow-up actions:
  - Implementer: decide finding 1 before the pull request (one bullet in step 1b, or remove the
    literals).
  - Implementer: correct the statements of findings 2 and 3 and the timestamp of finding 4.
  - Maintainer or spec author: the machete baseline of finding 5 is a statement of the
    specification; correct it or leave it as dated.
  - The `msrv` job must be seen green on the pull request (Automatic Checks); the workflow as a
    whole must not end as `startup_failure`.

### 2026-12-11 21:42 UTC - task-reviewer (close-out review: AC4 and the skill fix)

- Invocation scope: only what changed since the entry of 14:17 UTC: the hosted result of the `msrv`
  job (AC4), the post-merge claim in section V5, and the commit `docs: [#2183] stop the
  update-dependencies workflow when the first cargo update fails`. Other criteria were not re-reviewed.
- Inputs: section V5 of `manual-verification-evidence.md`, `evidence/ci-msrv-job-pr-3226.txt`,
  the `msrv` job of `.github/workflows/testing.yaml`, the "Job shape" section of `ISSUE.md`, and
  read-only GitHub API output (GET only) for runs 48845110602, 48829660424 and 48880285416 and jobs
  150198450785 and 150319716198.
- Evidence:
  - Run 48845110602: `Testing`, `pull_request`, attempt 2, head `ec5127d909dd`, conclusion
    `success`. Job `MSRV` (150198450785): conclusion `success`, started 2026-12-11T18:39:14Z,
    completed 18:42:28Z. Steps 1 to 7 and the post steps 13 to 15 are `success`, with the names V5
    lists (3 "Read MSRV from Cargo.toml", 4 "Setup Toolchain", 7 "Check Workspace on MSRV"). Matches.
  - Job log (1507 lines): line 132 "HEAD is now at 61ba85d Merge ec5127d... into 47790a4..."; the
    read step is the anchored `sed` of `rust-version`; `toolchain: 1.98` appears; line 234
    "1.98-x86_64-unknown-linux-gnu installed - rustc 1.98.1 (48a229cea 2026-09-01)"; line 393 runs
    `cargo check --locked --workspace --all-targets --all-features`; line 1373 "Finished `dev`
    profile ... in 2m 52s"; 493 lines are Compiling or Checking. Matches.
  - Run 48829660424: the head of the pull request before its rebase onto `develop`, attempt 2, `MSRV` job 150152599954 conclusion `success`
    (17:18:15Z to 17:21:45Z). Matches. That it was "the first run of the job on GitHub" was not
    checked beyond this run.
  - `msrv` job against Job shape: no `needs`; key read by the anchored `sed` and `head -1`; toolchain
    from the step output; `--locked --workspace --all-targets --all-features`; sccache steps as in the
    sibling jobs; every `uses:` form (`actions/checkout@v7.0.1`, `dtolnay/rust-toolchain@stable`,
    `mozilla-actions/sccache-action@v0.0.11`, `./.github/actions/enable-sccache`) is already used by
    other jobs of the file; no literal of the version. Matches.
  - Post-merge claim: GitHub shows run 48880285416, `Testing`, `push` on `develop`, head `74861bcd0`
    (the merge commit of PR 3226), created 21:32:47Z, status `queued`; job 150319716198 `MSRV`
    status `queued`, conclusion null. At the time of this read (about 21:40 UTC) it was still queued.
    The statement in V5 is what GitHub shows; the run has no result yet, so no claim about it can be
    made. State: PENDING for that run only; it is not a condition of AC4.
  - The commit `docs: [#2183] stop the update-dependencies workflow when the first cargo update fails`: `set -o pipefail` now stands before the first `cargo update` in the Quick
    Reference code block (SKILL.md line 61 area) and before it in Step 2 (line 161 area), and was
    removed from before the dry run; the added text says to stop if the update fails; the metadata
    version is 1.8 (was 1.7). The only other `cargo update` of the workflow code blocks is the dry
    run, covered by the same shell option. The commit touches only that file.
  - `linter all`: exit 0 ("All linters passed").
- Acceptance criteria matrix (scoped):
  - AC4: PASS. The job derives the toolchain from the manifest, adds no new `uses:` reference, and
    passed on GitHub on floor toolchain 1.98 (rustc 1.98.1).
- Findings:
  - 1 (Nit, imprecise statement): `manual-verification-evidence.md` line 224 and the evidence file
    say `toolchain: 1.98` appears "in the three toolchain steps". The log has `toolchain: 1.98`
    nine times, in the `dtolnay/rust-toolchain` action and its eight internal steps (lines 146 to
    329), not in three steps of the job. The conclusion (the toolchain input is `1.98`) holds.
  - 2 (Nit, formatting): in `.claude/skills/update-dependencies/SKILL.md` Step 2 the commit
    re-wraps one paragraph but leaves a very long line ("... reach `develop`. Skip the dependency
    commit of Step 5, and run Step 4, ..."). It passes `linter all`; only the wrap is untidy.
  - 3 (Note): the two review threads this commit answers (CodeRabbit, `da2ce7`) were not read; the
    reviewer checked the text of the change only.
- Completion-review finding: unchanged from the entry of 14:17 UTC.
- Specification updates: AC4 checkbox ticked; AC4 row of the Acceptance Verification table set to
  `DONE` with its evidence. No other row, status, checkpoint or progress-log entry touched.
- Verdict: REVIEW PASSED (for this scope)
- Follow-up actions:
  - Implementer: optionally correct the "three toolchain steps" wording (finding 1).
  - The run on `develop` for `74861bcd0` should be seen green when it finishes; it does not block AC4.
