---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3398
spec-path: docs/issues/closed/3398-migrate-configuration-to-figment-0-11/ISSUE.md
branch: "3398-migrate-configuration-to-figment-0-11"
related-pr: 3425
last-updated-utc: "2026-12-30 16:19"
semantic-links:
  skill-links:
    - create-issue
    - update-dependencies
    - handle-secrets
    - write-unit-test
  related-artifacts:
    - packages/configuration/Cargo.toml
    - packages/configuration/src/secret_options.rs
    - packages/configuration/src/v3_0_0/mod.rs
    - packages/configuration/src/v2_0_0/mod.rs
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/update-dependencies/SKILL.md
    - docs/issues/closed/3398-migrate-configuration-to-figment-0-11/manual-verification-evidence.md
---

<!-- skill-link: create-issue -->

# Issue #3398 - Migrate `torrust-tracker-configuration` to `figment` 0.11

## Goal

`torrust-tracker-configuration` builds and works with `figment` 0.11, and a configuration error
still never shows the value of a secret option.

## Background

`figment` 0.11.0 was published on 2026-12-27. The package does not build against it: the
`redact_one` function in `packages/configuration/src/secret_options.rs` moves out of `error.kind`
(E0507), and `figment::Error` now boxes its contents.

PR #3395 defers the release by changing the requirement in `packages/configuration/Cargo.toml` from
`"0"` to `"0.10"`. When this specification was drafted, that PR was open and `develop` still had
`"0"`. This issue lifts the pin, or replaces `"0"` if the pin was never merged.

`secret_options.rs` was added by #2999. It replaces the value of a secret option in a `figment`
error with a fixed text, because `figment` reports a value of the wrong type together with the
value. The migration changes the type that this code inspects, so the guarantee of #2999 has to be
proven again on the new version. A build that only compiles is not enough.

### What changes in `figment` 0.11

Read from the "Breaking Changes" section of the 0.11.0 `CHANGELOG.md` and from the source of both
versions.

Errors:

- `Error` holds a `Box<ErrorInner>` and dereferences to it. `path` and `kind` stay public fields.
- `error::Kind` is `#[non_exhaustive]` and has a new variant, `FileNotFound(PathBuf)`.
- The `metadata` and `profile` fields of `Error` are gone. An error has a private context and
  `Error::origins()` returns the providers (and profiles) it comes from.
- `Display` changed. The key path is written as `for key "core" > "database" > "password"`, and
  each origin follows on its own line, for example
  `from TOML source string (profile "default", key "default.core.database.password")`.
- `Debug` prints the context: the provider name, the code location where the provider was added,
  the file path for a file source, and `emitted`. It does not print configuration values.
- `Error::chain()` no longer drops errors chained before.

Loading:

- The TOML parser is `toml_edit` 0.25 (TOML 1.1) instead of `toml` 0.8.
- The environment variable parser was rewritten. Observed differences: a value of `[ ]` is an
  empty array (it was an array with one empty string); surrounding whitespace is removed also when
  the value is kept as a string (`"  a,b  "` gives `a,b`).
- A key path can address a key that contains a dot, and can index into an array. A path such as
  `"a..b"` now means `["a", "", "b"]`.
- `Figment::find_value()` reports a missing key with only the last segment in `MissingField`.
- A relative path given to `Toml::file()` is resolved when the provider is added to the figment.
- The `env` feature is no longer needed.

### Where the new error can carry a configured value

Checked on a prototype built against 0.11.0:

| Place                                          | Carries a value?                               | Handling                                         |
| ---------------------------------------------- | ---------------------------------------------- | ------------------------------------------------ |
| `Kind::InvalidType`, `InvalidValue`            | Yes (`Actual`)                                 | Replaced today; keep                             |
| `Kind::Unsupported`, `UnsupportedKey`          | Yes (`Actual`)                                 | Replaced today; keep                             |
| `Kind::UnknownVariant`                         | Yes (the string found)                         | Not replaced today; replace                      |
| `Kind::ISizeOutOfRange`, `USizeOutOfRange`     | Yes (the number)                               | Not replaced today; replace                      |
| `Kind::Message`                                | Yes, when a deserializer writes the value      | See the decision below                           |
| A variant that a later `figment` adds          | Unknown                                        | Replace: the catch-all arm hides the value       |
| `Kind::InvalidLength`                          | No (a length)                                  | Keep                                             |
| `Kind::UnknownField`, `MissingField`           | No (a key name)                                | Keep                                             |
| `Kind::DuplicateField`, `FileNotFound`         | No (a key name, a file path)                   | Keep                                             |
| `path`                                         | No (key names)                                 | Keep                                             |
| Origins in `Display`                           | No (provider name, profile, interpolated key)  | Keep; covered by a test                          |
| Context in `Debug`                             | No (provider metadata)                         | Keep; covered by a test                          |
| TOML syntax error (`Kind::Message`)            | Yes (the source line)                          | Location kept, line dropped today; keep and test |

One gap exists on both versions and is fixed here (maintainer decision, see
[Architectural Decisions](#architectural-decisions)): when `core.database` is written as an array,
the error is `UnknownVariant` for the first string, at the path `core.database.0`. That path is not
a secret path today, so a DSN with a password written as `database = ["mysql://..."]` is shown.

## Scope

### In Scope

- Change the `figment` requirement to `"0.11"` and remove the `env` feature.
- Update `Cargo.lock` for `figment` only.
- Make `redact_one` build and keep its behavior on 0.11.
- Hide the value for every `Kind` that can carry one on a secret path, including variants added
  by a later `figment`.
- Treat every path below `core.database` that the configuration schema does not name as a secret
  path, so the array form is covered.
- Treat a table that contains a secret option as a secret when it is written as another type, such as
  `http_api` written as a string or as an array (added after the first task review).
- Tests for each row of the table above, and for the loading behavior that changed.
- Update the module documentation of `secret_options.rs` and any user documentation that quotes a
  configuration error.

### Out of Scope

- Changes to the configuration schema.
- Using new `figment` features (`Env::parser()`, `Data::required()`, `preserve_order`).
- Reporting a TOML syntax error as such instead of as a missing mandatory option.
- The `v2_0_0` loader beyond what is needed to build: it shares `From<figment::Error>`.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none known.

Decisions:

- **The catch-all arm hides the value.** On a secret path, a `Kind` that is not known to be free
  of values is replaced by a message with the fixed text. A new `figment` variant is then safe by
  default, and the price is a less precise error for that variant until the code names it.
- **`Kind::Message` on a secret path.** The messages at exactly `core.database` are written by
  this package (`build_network_database`, `reject_network_fields`) from fixed strings, and they
  tell the user what to fix. They are kept. A `Message` below a `WithEverythingBelow` secret path
  comes from a deserializer that this package does not control, and it is replaced. The
  implementation confirms this rule with a test for each side; if it cannot be held, all messages
  on secret paths are replaced and the fixed messages are restored another way.
- **The array form of `core.database` is fixed in this issue.** Maintainer decision, 2026-12-28,
  given in the implementation session: the gap belongs to the work of #2999 (EPIC #2993), the fix
  is small, and it is folded into the migration instead of a separate subissue.
- **A path is secret by its relation to a secret option.** Added on 2026-12-29 after the first task
  review, which found that `http_api` written as a string or as an array, and a table written in
  `core.database.driver`, still showed the secret. The Goal covers these shapes. An error is about a
  secret when its path is above, at or below a secret option, or leaves the way to one at an array
  index. This replaces a list of exceptions for each table; only the database table keeps one.
- **Accepted limitations.** A secret written as a key name is shown, because the path is shown. A DSN
  written as the value of an option that is not a secret, such as `core.database.driver`, is shown,
  because these options keep their value in the error (AC5). The module documentation says both.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

The migration is a task. The array form of `core.database` is a defect in unreleased code, so that
part follows `.claude/skills/fix-bug/SKILL.md`:

- analysis: done, see Background;
- reproduction: done with the tracker binary and classified as reproduced, see section V0 of
  `manual-verification-evidence.md`. A configuration with
  `database = ["mysql://db_user:<password>@host/db"]` prints the string in the error;
- regression-test boundary: a unit test in `secret_options.rs` through `Configuration::load`;
- red evidence before the fix, green after, and a final recheck with the tracker binary, recorded
  in `manual-verification-evidence.md`.

## Regression Test Strategy

Unit tests in `packages/configuration/src/secret_options.rs`, at the boundary the user meets:
`Configuration::load` for errors that come from loading, and `redact_secret_values` directly for
errors that loading cannot produce today (a hand-built `Kind`, a chained error, a TOML syntax
error). Each test asserts on both `Display` and `Debug`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                              | Notes / Expected Output                                                                                                                                                  |
| --- | ------ | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T1  | DONE   | Raise the requirement and make the package build  | `figment = "0.11"`, no `env` feature, `Cargo.lock` updated for `figment` only, `redact_one` borrows `error.kind`. The existing tests pass, with the one below adjusted. |
| T2  | DONE   | Hide the value for every kind that can carry one  | `UnknownVariant`, `ISizeOutOfRange`, `USizeOutOfRange`, `Message` (as decided) and the catch-all arm. One test per kind.                                                 |
| T3  | DONE   | Cover the array form of `core.database`           | Red test first, then the secret-path change. Depends on T2.                                                                                                              |
| T4  | DONE   | Prove `Display`, `Debug`, origins and chains      | Tests: value from TOML, from an environment override, from both sources at once; a chain of two errors keeps both, redacted, in order.                                   |
| T5  | DONE   | Pin the loading behavior that changed             | Tests: `[ ]` and surrounding whitespace in an override; an access-token label with a dot; a mandatory option that is missing; a TOML 1.1 construct loads.                |
| T6  | DONE   | Documentation and evidence                        | Module docs of `secret_options.rs`; user docs that quote an error; `manual-verification-evidence.md`.                                                                    |
| T7  | DONE   | Cover the shapes the task review found            | Red tests first. The rule of the paths, and a clearer text in place of the value.                                                                                        |
| T8  | DONE   | Keep the errors of `core.database.tls` readable   | Red tests first. `tls`, `tls.mode` and `tls.ca_cert_path` are named as options that are not secrets; anything else below `tls` stays hidden.                              |

Note for T1: the test case `a_boolean_access_token` uses `true` as the secret value and fails on
0.11 because `Debug` now prints `emitted: Some(true)`. That text is provider metadata, not the
configured value, and a boolean has no value that cannot collide with it. The case stays and
asserts on the full `Display` and on the `Debug` of the error's `kind`, the only field that can
hold the value. Every other case uses a value that provider metadata cannot contain and keeps the
assertions on the full `Display` and the full `Debug`.

Note for T5: PR #3393 adds `core.database.tls` (a mode and a certificate path, no secret). If it
merges first, check that its errors stay readable under the rule of T3. It merged first: see T8.

## Commit Points

| Task | Coherent change set                                    | Commit policy                                        |
| ---- | ------------------------------------------------------ | ---------------------------------------------------- |
| T1   | Requirement, lockfile, borrow fix, adjusted test       | Commit after focused validation and required review. |
| T2   | Redaction of the remaining kinds, with their tests     | Commit after focused validation and required review. |
| T3   | Red test and fix for the array form                    | Commit after focused validation and required review. |
| T4   | Tests for display, debug, origins and chains           | Commit after focused validation and required review. |
| T5   | Tests for loading behavior                             | Commit after focused validation and required review. |
| T6   | Documentation and manual verification evidence         | Commit after focused validation and required review. |
| T7   | Red tests and fix for the shapes of the task review    | Commit after focused validation and required review. |

Tests are written with the `write-unit-test` skill, with the design review after each passing
increment recorded in the progress log.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/migrate-configuration-to-figment-0-11/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-28 17:47 UTC - Claude Code (Claude Sonnet 5.6 for the analysis, Claude Fable 5.2 for the draft) - Drafted the specification from the 0.11.0 changelog, a source comparison of 0.10.19 and 0.11.0, and an uncommitted prototype built against 0.11.0 (168 package tests pass, 1 fails as described in the note for T1). Recorded the maintainer's decision of 2026-12-28, given in the implementation session, to fix the array form of `core.database` in this issue.
- 2026-12-28 17:55 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft in the implementation session on 2026-12-28. Created issue #3398 as the contributor account; GitHub stored no issue type, because the account has no push access, so the `Task` type is left for a maintainer to set. Moved the specification to `docs/issues/open/`. The spec-only PR is kept (the default): the task was not proposed as really simple.
- 2026-12-28 18:03 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only PR #3400.
- 2026-12-28 18:15 UTC - Claude Code (Claude Fable 5.2) - Reproduced the array form of `core.database` with the tracker binary at 18:12 UTC and recorded it in section V0 of `manual-verification-evidence.md`. The bug-fix process asks for this before the specification is reviewed; it was done after the maintainer's approval, in answer to a review of PR #3400. Until then the defect had only been observed through `Configuration::load` in a temporary test. Also in answer to that review: the note for T1 and AC2 now say how the boolean case is asserted, and scenario M4 names its override and its check.
- 2026-12-29 12:15 UTC - Claude Code (Claude Opus 5.6) - PR #3400 was merged into `develop` on 2026-12-29 at 12:01 UTC. Implemented T1 to T6 on `3398-migrate-configuration-to-figment-0-11`, one commit per task. The array case failed before the fix of T3 and passes after it. PR #3395 is still open, so this issue replaces `"0"` and the pin is no longer needed. PR #3393 is still open too: the options of `core.database.tls` are not in the list of non-secret options of the database table, so once it is merged an error about them hides the value until the list names `tls`.
- 2026-12-29 12:15 UTC - Claude Code (Claude Opus 5.6) - Test design. The single test of a password from an override became the first of five cases of a table; no behavior was dropped. A missing mandatory option (T5) was already tested in `lib.rs`, so no test was added. Each clause of the redaction rule was broken on purpose and `cargo test -p torrust-tracker-configuration --lib` (stable Rust toolchain) failed every time: `UnknownVariant` kept (5 tests failed), the catch-all arm printing the kind (6), every `Message` kept (2), this package's own messages replaced (1), only the table itself secret (2), the chain order reversed (1), `port` treated as a secret (2). The package has 210 tests, all passing. The Arrange, Act and Assert of each new test were compared with its name by reading; no temporary prose was written in the files.
- 2026-12-29 12:15 UTC - Claude Code (Claude Opus 5.6) - No user documentation quotes a configuration error (`grep` for `for key "` and `invalid type: found` over the documentation outside `docs/issues` and `docs/pr-reviews`), so only the module documentation changed. Completion review: no retrospective, because the design is the one of this specification and nothing deviated from the plan.
- 2026-12-29 12:32 UTC - Claude Code (Claude Opus 5.6) - The first task review (`agent-replies/task-reviewer-t6-r1.json`) failed the work with two major findings: a table written in a database option that is not a secret, and `http_api` written as a string or as an array, still showed the secret. Both are fixed as T7, with AC9, M5 and M6. Three new cases, two of `http_api` and one of `driver`, failed before the fix. The two cases of `core` use an error built by hand, because loading checks the mandatory options of `core` first and does not report these errors. Breaking each new clause on purpose failed the tests: the array index not followed (2), the table above not a secret (5), what is below a non-secret database option shown (1). The package has 216 tests, all passing. The suggestion about a DSN in the wrong option and the note about key names are recorded as accepted limitations; the misleading text for an unknown variant is changed.
- 2026-12-29 12:32 UTC - Claude Code (Claude Opus 5.6) - PR #3395 was merged on 2026-12-29 at 12:09 UTC, so `develop` requires `"0.10"`. Rebased on it; this issue lifts the pin, and `Cargo.lock` starts from the one of that PR. All manual scenarios were run again on the rebased binary. For PR #3393: an error about `core.database.tls`, or about an option below it, hides the value until `secret_options.rs` names them.
- 2026-12-29 12:38 UTC - Claude Code (Claude Opus 5.6) - The second task review (`agent-replies/task-reviewer-t6-r2.json`) passed, with AC1 to AC9 verified. Its two small findings are done: a comment on the empty path in `secret_options.rs`, and the retrospective, because T7 changed the design. This replaces the 12:15 entry that said none was needed.
- 2026-12-29 12:44 UTC - Claude Code (Claude Opus 5.6) - The pre-push checks passed. Opened the implementation PR #3425. The spec-only PR was #3400.
- 2026-12-30 12:30 UTC - Claude Code (Claude Opus 5.6) - The branch conflicted with `develop` in `Cargo.lock`, so it was rebased; the lock file starts from the one of `develop`, with `cargo update -p figment`. Two merged pull requests also needed a change that is not a text conflict. PR #3393 added `core.database.tls`: a mistyped mode was reported as a hidden secret, so T8 names its options (three new cases failed before the fix; a fourth, a table written in the mode, stays hidden and fails when the rule shows what is below a named option). PR #3396 added a test that expects the upper-case key `HTTP_TRACKERS` in an error about a table; `figment` 0.11 writes the key as `http_trackers` and names the environment source on its own line, so the test now checks both. The new scenario is M7. T8 has not had an independent task review.
- 2026-12-30 16:19 UTC - Claude Code (Claude Opus 5.6) - The maintainer merged PR #3425 into `develop` on 2026-12-30 at 16:19 UTC, and GitHub closed the issue. Its reviews had no findings, so it has no review audit record. Archived the specification to `docs/issues/closed/`.

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria
unticked.

- [x] AC1: `packages/configuration/Cargo.toml` requires `figment` `"0.11"`, and the workspace builds and passes its tests with `figment` 0.11.
- [x] AC2: For each secret option (`core.database.password`, each entry of `http_api.access_tokens`, and `core.database` written as a string), an invalid value from the TOML source and from an environment override is absent from the `Display` and the `Debug` of the error, and the error names the option. Text that `figment` prints about a provider (its name, profile, code location and `emitted` flag) is not the configured value; the tests use values that this text cannot contain, except the boolean case described in the note for T1.
- [x] AC3: On a secret path, every `Kind` that can carry a value is redacted: `InvalidType`, `InvalidValue`, `Unsupported`, `UnsupportedKey`, `UnknownVariant`, `ISizeOutOfRange`, `USizeOutOfRange`, `Message` as decided, and a kind the code does not name. A test covers each.
- [x] AC4: `core.database` written as an array does not show its elements in the error.
- [x] AC5: An error for an option that is not a secret still shows its value, and the fixed messages about the database table (for example the missing `password` field) are still shown.
- [x] AC6: A TOML syntax error on the line of a secret keeps its location and drops the source line, with the `toml_edit` message format.
- [x] AC7: An error with several chained errors keeps all of them, each redacted, in the original order.
- [x] AC8: Tests pin the loading behavior named in T5.
- [x] AC9: A table that contains a secret option (`core`, `core.database`, `http_api`) written as a string or as an array, and a table written in a database option that is not a secret, do not show the value in the error.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `cargo test -p torrust-tracker-configuration` (stable Rust toolchain)
- `cargo check --workspace --all-targets` (stable Rust toolchain)
- `cargo machete`
- `./contrib/dev-tools/git/hooks/pre-commit.sh`
- Pre-push checks before the implementation PR

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

Each scenario starts the tracker binary with a complete configuration in
`TORRUST_TRACKER_CONFIG_TOML` and a test value in place of the secret, and reads stderr and the log.

| ID  | Scenario                                         | Human-oriented command/steps                                                                      | Expected Result                                                              | Status | Evidence                                     |
| --- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Numeric database password in TOML                | `cargo run` with `password = 987654321` in `[core.database]`                                      | Start fails; the error names `core.database.password`; `987654321` is absent | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Numeric access token from an environment override | `cargo run` with `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN=424242`          | Start fails; the error names the option and the source; `424242` is absent   | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | `core.database` as an array (before and after)   | `cargo run` with `database = ["mysql://db_user:TestPasswordInTheDsn01@127.0.0.1:3306/torrust"]`   | Before the fix the string is shown; after it, it is absent                   | DONE   | `manual-verification-evidence.md` section V3 |
| M4  | Valid configuration with one override            | `TORRUST_TRACKER_CONFIG_OVERRIDE_HEALTH_CHECK_API__BIND_ADDRESS=127.0.0.1:1399 cargo run` with the default development configuration, then `curl -i http://127.0.0.1:1399/health_check` | The tracker starts; the health check API answers `200` on port 1399, the overridden address | DONE   | `manual-verification-evidence.md` section V4 |
| M5  | `http_api` written as a token | `cargo run` with `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API=TestTokenAsTheWholeTable01` | Start fails; the error names `http_api`; the string is absent | DONE   | `manual-verification-evidence.md` section V5 |
| M6  | A table in `core.database.driver` | `cargo run` with `driver = { mysql = "TestPasswordInTheDriver01" }` | Start fails; the error names the path; the string is absent | DONE   | `manual-verification-evidence.md` section V6 |
| M7  | A wrong value in `core.database.tls` | `cargo run` with `mode = "verify-full"`, and with `mode = { required = "TestPasswordInTheTlsMode01" }` | Start fails; the first error shows `verify-full` and the valid modes; the string of the second is absent | DONE   | `manual-verification-evidence.md` section V7 |

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                                                                                                                                                           |
| ----- | ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AC1   | DONE                   | `Cargo.toml`, `Cargo.lock`; `cargo check --workspace --all-targets` and the package tests (stable Rust toolchain)                                                                                                                  |
| AC2   | DONE                   | `secret_options.rs`: the two tables of cases, TOML and override, and the boolean test; M1, M2                                                                                                                                      |
| AC3   | DONE                   | `it_should_not_print_the_value_that_a_kind_holds_when_the_option_is_a_secret`, 8 kinds on 2 options. A kind that `figment` does not have yet cannot be built; the out-of-range and message cases go through the same catch-all arm |
| AC4   | DONE                   | The array cases of both tables; M3                                                                                                                                                                                                 |
| AC5   | DONE                   | `it_should_still_print_the_value_of_a_database_option_that_is_not_a_secret`, `it_should_keep_the_messages_that_this_package_writes_about_the_database_table`                                                                       |
| AC6   | DONE                   | `it_should_keep_the_location_and_drop_the_source_line_of_a_toml_syntax_error`                                                                                                                                                      |
| AC7   | DONE                   | `it_should_redact_each_chained_error_and_keep_all_of_them_in_order`                                                                                                                                                                |
| AC8   | DONE                   | The `reading_values` tests in `v3_0_0/mod.rs`; for a missing mandatory option, `it_should_require_each_mandatory_option_when_loading_an_explicit_file` in `lib.rs`, which existed                                                  |
| AC9   | DONE                   | The cases of `http_api`, `core` and `driver` in the tests of `secret_options.rs`; M5, M6                                                                                                                                           |

## Risks and Trade-offs

- **A redaction that is too wide hides useful errors.** Treating everything below `core.database`
  that the schema does not name as secret can hide a harmless value. Mitigation: AC5, and the
  schema's own fields (`driver`, `host`, `port`, `user`, `database`, `path`, `tls` and the two
  options of `tls`) keep their errors.
- **The error text changes for users.** Scripts or documentation that match the old
  `for key "default.core..."` text stop matching. Mitigation: T6 updates the documentation; the PR
  description says so.
- **Environment values are parsed differently.** Whitespace around a value is now always removed,
  which also applies to a password given in an override. Mitigation: T5 pins the behavior and the
  PR description names it; a value that needs surrounding whitespace can be quoted.
- **`toml_edit` accepts TOML 1.1.** A file that was rejected before can now load. No mitigation is
  planned: it is the upstream format.
- **Assumption:** `figment` 0.11.0 supports the workspace MSRV (it declares no `rust-version`; the
  prototype builds on stable). The `msrv` CI job confirms it.

## Implementation Completion Review

- Retrospective: [implementation-retrospective.md](implementation-retrospective.md).

## References

- Related issues: #2999, EPIC #2993
- Related PRs: #3395 (the `"0.10"` pin), #3393 (adds `core.database.tls`)
- `figment` 0.11.0 changelog: <https://github.com/SergioBenitez/Figment/blob/master/CHANGELOG.md>
