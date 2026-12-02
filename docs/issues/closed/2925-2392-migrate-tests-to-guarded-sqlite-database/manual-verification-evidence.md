---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2925-2392-migrate-tests-to-guarded-sqlite-database/ISSUE.md
last-updated-utc: "2026-12-02 08:10"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is evidence from commands
actually performed; nothing here is invented.

## Preserving Verification Artifacts

The runs wrote only files under a fresh temporary directory. The counts and the failing-test
classification are embedded below; the random file names are not recorded (they are random).

## Environment and Prerequisites

- Date and time (UTC): 2026-11-26; V1 08:05:50 to 08:07:08, V1c finished 08:07:20 (the time of its
  output file), V1b rerun 16:01:51 to 16:03:05. The first V1b run (finished 08:05:15 by the
  modification time of its log) is replaced by the rerun; its times were not stamped.
- Artifact under test: `torrust/develop` at `f5329f758`, no code change for V1 and V1c; V1b
  changed one line of `ephemeral()` in the working tree and restored it
- Operating system / environment: Linux 7.0.0-44-generic; `cargo +stable` 1.100.0
- Prerequisites and setup performed: a fresh directory from `mktemp -d`, exported as `TMPDIR`
  inside the script that ran the command

## Verification Processes

### V1 - Reproduce (before)

- Goal: count what the full suite leaves in a fresh `TMPDIR`.
- Initial state: empty directory.
- Status: `DONE`

#### Steps Performed

One script ran the steps in order: `export TMPDIR=$(mktemp -d)` (08:05:50 UTC), then
`cargo +stable test --tests --benches --examples --workspace --all-targets --all-features --no-fail-fast`
(exit 0, finished 08:07:08), then `ls "$TMPDIR" | grep -c '^data_.*\.db$'` and `ls "$TMPDIR" | wc -l`.

#### Observed Result

```text
data_db=249 total=249
```

#### Conclusion

The suite leaves 249 `data_<16 characters>.db` files and nothing else (no guard directory, no
TOML or TLS file: #2907 and #2924 already removed those). #2907 counted 301 before those fixes;
the `ephemeral*()` configurations account for these 249.

### V1b - Classification experiment (no database in `ephemeral()`)

- Goal: find the tests that fail when `ephemeral()` sets no database, and count what the suite
  leaves then.
- Status: `DONE`

#### Steps Performed

The first V1b run set `TMPDIR` inline for `cargo` only and then looked for the directory by name
afterwards, so its count of 0 did not provably describe the run's directory (review thread on
this file, CodeRabbit and da2ce7). It was replaced by this rerun, one script run in order:

1. `git apply` of the one-line patch that sets `config.core.database = None;` in `ephemeral()`
   (the patch is the T4 change and is not kept).
2. `export TMPDIR=$(mktemp -d)` (16:01:51 UTC, directory `/tmp/tmp.NdIoYb6g2u`).
3. `cargo +stable test --tests --benches --examples --workspace --all-targets --all-features --no-fail-fast`
   (exit 101 because tests fail, finished 16:03:05).
4. `ls -A "$TMPDIR" | wc -l` and `ls "$TMPDIR" | grep -c '^data_.*\.db$'` in the same shell.
5. `git checkout packages/test-helpers/src/configuration.rs`, then
   `git diff --quiet HEAD -- packages/test-helpers/src/configuration.rs` exited 0 (16:03:05).

#### Observed Result

```text
entries=0 data_db=0
```

77 tests failed (`grep -cE "^test .* FAILED$"` on the log), in 7 test binaries and the
`http_tracker_core_benchmark` bench (8 `error: test failed` lines). `tracker-core` does not fail:
it already uses its own guard-owned wrappers.

#### Conclusion

The failing tests, with the class each one belongs to, are listed in the appendix (taken from the
first run; the failing test names of the rerun, sorted from `grep -E "^test .* FAILED$"` on both
logs, are identical (`diff` exit 0), 77 each, in 8 failing binaries). 48 need persistence, 29
only run a helper that unwraps the database configuration. The reasons seen in the panic
messages: `database configuration is required to initialize persistence` (`initialize_database`,
30), tests of the REST API, the HTTP tracker and the `app` module that expect persistence to be
composed (the rest), and `HttpTrackerCoreContainer::initialize` falling back to the default
SQLite path (2, "unable to open database file"). With no database in `ephemeral()` the suite
leaves no entry in the temporary directory.

### V1c - Per-test attribution of the `http-core` leaks (#2924 recheck)

- Goal: attribute the 6 `data_*.db` files the `http-core` binaries leave (#2924 recheck).
- Status: `DONE`

#### Steps Performed

Run at about 08:07 UTC (output file time 08:07:20); start and end were not stamped. Each test of the `http-core` lib binary was run alone (`<binary> --exact <test>`) with its own
`mktemp -d` `TMPDIR`, counting `data_*.db`; the bench binary was run once the same way.

#### Observed Result

```text
1 container::tests::the_container_initialized_from_the_core_configuration::it_should_compose_the_tracker_core_over_the_configured_database_with_the_given_core_configuration
1 container::tests::the_container_initialized_from_the_core_configuration::it_should_publish_the_events_of_its_instance_with_the_public_url_to_its_own_event_bus
bench http_tracker_core_benchmark: 4 files
```

#### Conclusion

6 = 2 (the two container tests) + 4 (the benchmark, `benches/helpers/util.rs`). No other
`http-core` test leaves a file.

## T2: udp-server

Artifact under test: the head of the `udp-server` branch, whose newest commit is
`docs(pr-reviews): [#2925] add the audit record of the PR 3082 review round` on top of
`test(udp-server): [#2925] keep the database guard in the fixture, after both service bundles`
and `test(udp-server): [#2925] initialize test persistence only when the configuration sets a database`,
on `torrust/develop` at the merge of PR 3067. Rerun on 2026-11-27 (UTC) with `cargo +stable`
1.100.0, after review of PR 3082 found that the first record, made before the guard moved into the
fixture, described an earlier tree. Its counts were the same. One script ran the steps in order:

1. `git apply` of the T4 one-line patch (`ephemeral()` sets no database), then
   `export TMPDIR=$(mktemp -d)` and
   `cargo +stable test -p torrust-tracker-udp-server --all-targets --all-features --no-fail-fast`
   (11:12:35 to 11:12:43, exit 0): 230 lib tests and 17 integration tests pass, and
   `ls -A "$TMPDIR" | wc -l` printed 0. Before the change the package had 25 failing tests under
   that patch (V1b appendix).
2. `git checkout packages/test-helpers/src/configuration.rs`, then
   `git diff --quiet HEAD -- packages/test-helpers` exited 0 (11:12:43).
3. Without the patch (the current default), a second `mktemp -d` `TMPDIR` (created inside the first
   one, which was empty) and the same command (11:12:43 to 11:12:50, exit 0): the same 230 and 17
   tests pass, and `data_*.db` count 67, total entries 67. The package still leaks until T4
   changes the default; the migration makes it independent of the default.
4. The one test that needs persistence,
   `handlers::scrape::tests::scrape_request::it_should_return_the_persisted_downloads_of_torrents_absent_from_memory_in_request_order`,
   passes alone (`cargo +stable test -p torrust-tracker-udp-server --lib <name>`, 1 passed). It
   calls the fixture constructor `Tracker::public_with_persistent_completed_statistics`, which
   takes its configuration from `ephemeral_with_sqlite_database()`.

Per-package count recorded for the table of T3: `udp-server` leaves 67 files before T4 and 0
after.

## T3: http-core

Artifact under test: the head of the `http-core` branch, `test(http-core): [#2925] initialize the
benchmark database only when the configuration sets one and give the container tests a guard` (the
second commit of the branch is the documentation of this section), on `torrust/develop` at the
merge of PR 3082, with `cargo +stable` 1.100.0, 2026-11-30 (UTC). One script ran the steps in order:

1. The T4 one-line change (`ephemeral()` sets no database) was applied with a script, then
   `export TMPDIR=$(mktemp -d)` and
   `cargo +stable test -p torrust-tracker-http-core --all-targets --all-features --no-fail-fast`
   (16:05:22 to 16:05:23, exit 0): 195 lib tests pass and the `http_tracker_core_benchmark` bench
   runs; `ls -A "$TMPDIR" | wc -l` printed 0. Before the change two lib tests and the bench failed
   under that change (V1b appendix).
2. `git checkout packages/test-helpers/src/configuration.rs`, then
   `git diff --quiet HEAD -- packages/test-helpers` exited 0 (16:05:23).
3. Without the change (the current default), a second `mktemp -d` `TMPDIR` (created inside the first,
   which was empty) and the same command (16:05:23 to 16:05:24, exit 0): the same 195 tests pass and
   the `data_*.db` count is 4, total entries 4. The 2 files of the container tests are gone (V1c:
   6 files before, 2 container tests plus 4 bench). The remaining 4 come from the benchmark, which
   builds its configuration with `ephemeral_public()` and so opens the database that configuration
   still sets; T4 removes them.

Per-package count for the table of T3: `http-core` leaves 6 files before this change, 4 after it
and 0 after T4.

## T3: axum-http-server

Artifact under test: the head of the `axum-http-server` branch, `test(axum-http-server): [#2925]
initialize the handler test database only when the configuration sets one and give the persistent
tests a guard` (the second commit of the branch is the documentation of this section), on
`torrust/develop` at the merge of PR 3088, with `cargo +stable` 1.100.0, 2026-11-30 (UTC). Two
scripts ran the steps in order; every `TMPDIR` was fresh (`mktemp -d`) and exported.

Before the change (the parent commit, `packages/axum-http-server` checked out from it):

1. The T4 one-line change (`ephemeral()` sets no database) applied with a script, then
   `cargo +stable test -p torrust-tracker-axum-http-server --all-targets --all-features --no-fail-fast`
   (19:26:41 to 19:26:51, exit 101): 5 lib tests and 9 integration tests fail, the ones of the V1b
   appendix; `ls -A "$TMPDIR" | wc -l` printed 0.
2. The change restored with `git checkout packages/test-helpers/src/configuration.rs`, then the same
   command with the current default (19:26:51 to 19:27:02, exit 0): 53, 77 and 1 tests pass and the
   `data_*.db` count is 94 (total entries 94).

After the change (the head of the branch):

1. The T4 change applied again, then the same command (19:25:57 to 19:26:20, exit 0): 53 lib, 77
   integration and 1 more test pass; the `TMPDIR` has 0 entries.
2. `git checkout packages/test-helpers/src/configuration.rs`, then
   `git diff --quiet HEAD -- packages/test-helpers` exited 0 (19:26:20). The same command with the
   current default (19:26:20 to 19:26:31, exit 0): the same tests pass, the `data_*.db` count is 84
   and the total is 84, so no guard directory is left. The 9 integration tests no longer leave a
   file; the remaining files include the 5 lib tests of `v1::handlers::announce` (they only run the
   helper, which opens the database that `ephemeral_private()`, `ephemeral_listed()` and the others
   still set until T4). The drop is 10, not 9: the cause of the one extra is not established; the
   count is the number of files in the directory after one run, and the runs were not repeated.

Per-package count for the table of T3: `axum-http-server` leaves 94 files before this change, 84
after it and 0 after T4.

## T3: axum-rest-api-server

Artifact under test: the head of the `axum-rest-api-server` branch, `test(axum-rest-api-server):
[#2925] give the tests that need persistence a guard-owned database` (the second commit of the
branch is the documentation of this section), on `torrust/develop` at the merge of PR 3100, with
`cargo +stable` 1.100.0, 2026-12-01 (UTC). One script ran the steps in order; every `TMPDIR` was
fresh (`mktemp -d`) and exported. The command was
`cargo +stable test -p torrust-tracker-axum-rest-api-server --all-targets --all-features --no-fail-fast`.

Before the change (the parent commit, `packages/axum-rest-api-server` checked out from it):

1. The T4 one-line change (`ephemeral()` sets no database) applied with a script, then the command
   (10:40:49 to 10:41:15, exit 101): 35 tests fail, 2 in the lib and 33 in the integration binary
   (V1b counted 31 integration tests; its test files changed since); `ls -A "$TMPDIR" | wc -l`
   printed 0.
2. The change restored with `git checkout packages/test-helpers/src/configuration.rs`, then the same
   command with the current default (10:41:15 to 10:41:26, exit 0): all tests pass and the
   `data_*.db` count is 67 (total entries 67).

After the change (the head of the branch):

1. `git diff --quiet HEAD -- packages` exited 0 (10:41:26, the package restored). The T4 change
   applied again, then the command (10:41:26 to 10:41:38, exit 0): 179 lib tests, 2, 63 and 1 more
   pass; the `TMPDIR` has 0 entries.
2. `git checkout packages/test-helpers/src/configuration.rs`, then
   `git diff --quiet HEAD -- packages` exited 0 (10:41:38). The same command with the current
   default (10:41:38 to 10:41:49, exit 0): the same tests pass, the `data_*.db` count is 30 and
   the total is 30, so no guard directory is left. The 30 files come from the tests that build their
   configuration with `ephemeral_public()` or `ephemeral()` and never needed persistence; T4 removes
   them.

Per-package count for the table of T3: `axum-rest-api-server` leaves 67 files before this change,
30 after it and 0 after T4. The change converts 37 configuration sites of the integration binary
(23 in `auth_key`, 13 in `whitelist`, 1 in `stats`), which accounts for the drop of 37 files. The 2
lib route tests that need persistence also take a guard, but they leave no file in either state,
because `test_support::api_container` already moves the database into its own temporary directory.

## T3: torrust-tracker (root, `src/app.rs`)

Artifact under test: the head of the `tracker-app-guarded-sqlite-database` branch, `test(torrust-tracker): [#2925] give the
app tests that need persistence a guard-owned database` (the second commit of the branch is the
documentation of this section), on `torrust/develop` at the merge of PR 3108, with `cargo +stable`
1.100.0, 2026-12-01 (UTC). One script ran the steps in order; every `TMPDIR` was fresh (`mktemp -d`)
and exported. The command was
`cargo +stable test -p torrust-tracker --all-targets --all-features --no-fail-fast`.

Before the change (the parent commit, `src` checked out from it):

1. The T4 one-line change (`ephemeral()` sets no database) applied with a script, then the command
   (16:34:29 to 16:35:14, exit 101): 3 lib tests fail, the 3 `app::tests` of the V1b appendix;
   `ls -A "$TMPDIR" | wc -l` printed 0.
2. The change restored with `git checkout packages/test-helpers/src/configuration.rs`, then the same
   command with the current default (16:35:14 to 16:35:41, exit 0): all tests pass and the
   `data_*.db` count is 13 (total entries 13).

After the change (the head of the branch):

1. `git diff --quiet HEAD -- packages src` exited 0 (16:35:41). The T4 change applied again, then the
   command (16:35:41 to 16:36:09, exit 0): all tests pass (217 in the lib) and the `TMPDIR` has 0
   entries.
2. `git checkout packages/test-helpers/src/configuration.rs`, then
   `git diff --quiet HEAD -- packages src` exited 0 (16:36:09). The same command with the current
   default (16:36:09 to 16:36:35, exit 0): the same tests pass, the `data_*.db` count is 10 and the
   total is 10, so no guard directory is left. The 10 files come from tests that never needed
   persistence and build their configuration with `ephemeral*()`; T4 removes them.

Per-package count for the table of T3: `torrust-tracker` leaves 13 files before this change, 10
after it and 0 after T4. The 3 files that disappear are the 3 converted tests.

## T4 and V2: default to no database, full suite on a fresh `TMPDIR`

Artifact under test: the head of the `2925-ephemeral-defaults-to-no-database` branch, `test(axum-rest-api-server):
[#2925] give the maximum key expiry tests a guard-owned database` (the later commit of the branch is the
documentation of this section), on `torrust/develop` at the merge of PR 3113, with `cargo +stable` 1.100.0,
2026-12-01 (UTC). The command is that of V1, with an exported fresh `TMPDIR`:
`cargo +stable test --tests --benches --examples --workspace --all-targets --all-features --no-fail-fast`.

1. First run at the commit `test(test-helpers): [#2925] default the ephemeral configurations to no database and
   rename ephemeral_with_no_services` (17:56:06 to 17:57:29, exit 101): `ls -A "$TMPDIR" | wc -l` printed 0, and
   6 tests failed, all in `axum-rest-api-server` (`should_fail_adding_a_random_auth_key_that_would_expire_after_the_maximum_key_expiry`,
   `should_fail_uploading_an_auth_key_that_would_expire_after_the_maximum_key_expiry` and the deprecated endpoint's
   `should_fail_generating_an_auth_key_that_would_expire_after_the_maximum_key_expiry`, 2 cases each). They arrived from
   another pull request (#3104, the tests of issue #3055) that reached `develop` before #3108 merged but after the #3108 branch was measured, start a private tracker and read the
   stored keys, and so need persistence; the helper change exposed them.
2. The 3 tests take their configuration from `ephemeral_with_sqlite_database()` (the commit named in the artifact above).
3. Second run, same command, fresh `TMPDIR` (17:58:41 to 17:59:59, exit 0): 110 test result lines, 0 failed, 0 failed
   tests; `ls -A "$TMPDIR" | wc -l` printed 0, so no `data_*.db` file and no guard directory (V2).

V1 left 249 files. The files left per package after each package pull request, from the sections above (each
measured at the `develop` commit of its own branch, so they do not add up to V1): `udp-server` 0 after #3082 (67
before), `http-core` 4 after #3088 (6 before), `axum-http-server` 84 after #3100 (94 before), `axum-rest-api-server`
30 after #3108 (67 before) and `torrust-tracker` 10 after #3113 (13 before). Only this change, which sets no
database in `ephemeral()`, takes every package to 0; the full run above is the proof.

## V2 recheck on `develop` after the merge of PR 3117

Artifact under test: `torrust/develop` at the merge of PR 3117 (`Merge torrust/torrust-tracker#3117`, `bb2967ae0`),
with `cargo +stable` 1.100.0, 2026-12-02 (UTC). Same command as V1, with an exported fresh `TMPDIR`:
`cargo +stable test --tests --benches --examples --workspace --all-targets --all-features --no-fail-fast`.

1. The run (08:04:47 to 08:06:30, exit 0): 110 test result lines, 0 failed result lines, 0 failed tests;
   `ls -A "$TMPDIR" | wc -l` printed 0 and the count of `data_*.db` files was 0. No database file and no guard
   directory remain, so AC1 and AC5 hold on `develop`.
2. `linter all` on the same tree (08:06 to 08:07): exit 0.

## Failures and Follow-up

No process failed. V1b was rerun once (see its steps) because the first run's directory was not
provably the one counted. The V1c run has no start and end stamps; its result is a per-test count
that the output file records.

## Appendix: tests that fail without a database (V1b)

### torrust-tracker (--lib), 3 tests

| Test | Class |
| --- | --- |
| `app::tests::it_should_stop_every_started_component_cooperatively_and_each_producer_before_its_listeners_when_the_manager_is_cancelled` | needs persistence |
| `app::tests::it_should_subscribe_every_started_swarm_listener_before_its_task_runs_or_any_producer_starts` | needs persistence |
| `app::tests::it_should_retain_the_loader_error_when_initial_peer_key_loading_fails` | needs persistence |

### torrust-tracker-axum-http-server (--lib), 5 tests

| Test | Class |
| --- | --- |
| `v1::handlers::announce::tests::with_tracker_on_reverse_proxy::it_should_fail_when_the_right_most_x_forwarded_for_header_ip_is_not_available` | helper only |
| `v1::handlers::announce::tests::with_tracker_in_private_mode::it_should_fail_when_the_authentication_key_is_missing` | helper only |
| `v1::handlers::announce::tests::with_tracker_not_on_reverse_proxy::it_should_fail_when_the_client_ip_from_the_connection_info_is_not_available` | helper only |
| `v1::handlers::announce::tests::with_tracker_in_listed_mode::it_should_fail_when_the_announced_torrent_is_not_whitelisted` | helper only |
| `v1::handlers::announce::tests::with_tracker_in_private_mode::it_should_fail_when_the_authentication_key_is_invalid` | helper only |

### torrust-tracker-axum-http-server (tests/integration.rs), 9 tests

| Test | Class |
| --- | --- |
| `server::v1::contract::configured_as_private_and_whitelisted::receiving_an_scrape_request::it_should_return_listed_torrent_stats_to_an_authenticated_peer` | needs persistence |
| `server::v1::contract::configured_as_private::receiving_an_scrape_request::should_return_the_real_file_stats_when_the_client_is_authenticated` | needs persistence |
| `server::v1::contract::configured_as_whitelisted::and_receiving_an_announce_request::should_allow_announcing_a_whitelisted_torrent` | needs persistence |
| `server::v1::contract::configured_as_private_and_whitelisted::receiving_an_scrape_request::it_should_hide_listed_torrent_stats_from_an_unauthenticated_peer` | needs persistence |
| `server::v1::contract::configured_as_private::and_receiving_an_announce_request::should_respond_to_authenticated_peers` | needs persistence |
| `server::v1::contract::configured_as_private_and_whitelisted::and_receiving_an_announce_request::it_should_return_a_whitelist_error_for_an_authenticated_peer_announcing_an_unlisted_torrent` | needs persistence |
| `server::v1::contract::configured_as_private_and_whitelisted::and_receiving_an_announce_request::it_should_respond_to_an_authenticated_peer_announcing_a_listed_torrent` | needs persistence |
| `server::v1::contract::configured_as_whitelisted::receiving_an_scrape_request::should_return_the_file_stats_when_the_requested_file_is_whitelisted` | needs persistence |
| `server::v1::contract::configured_as_private_and_whitelisted::receiving_an_scrape_request::it_should_hide_unlisted_torrent_stats_from_an_authenticated_peer` | needs persistence |

### torrust-tracker-axum-rest-api-server (--lib), 2 tests

| Test | Class |
| --- | --- |
| `v1::routes::tests::it_should_serve_the_whitelist_routes_when_the_tracker_is_listed_and_has_persistence` | needs persistence |
| `v1::routes::tests::it_should_serve_the_auth_key_routes_when_the_tracker_is_private_and_has_persistence` | needs persistence |

### torrust-tracker-axum-rest-api-server (tests/integration.rs), 31 tests

| Test | Class |
| --- | --- |
| `server::v1::contract::context::auth_key::should_allow_deleting_an_auth_key` | needs persistence |
| `server::v1::contract::context::auth_key::should_not_allow_reloading_keys_for_unauthenticated_users` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_deleting_an_auth_key_when_the_key_id_is_invalid` | needs persistence |
| `server::v1::contract::context::auth_key::should_allow_generating_a_new_random_auth_key` | needs persistence |
| `server::v1::contract::context::auth_key::should_reject_auth_key_requests_when_private_mode_is_disabled_without_database_access` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_generating_a_new_auth_key_when_the_provided_key_is_invalid` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_when_the_auth_key_cannot_be_deleted` | needs persistence |
| `server::v1::contract::context::auth_key::deprecated_generate_key_endpoint::should_fail_when_the_auth_key_cannot_be_generated` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_without_a_source_path_when_the_same_auth_key_is_uploaded_twice` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_adding_a_key_that_already_exists_without_echoing_it` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_when_keys_cannot_be_reloaded` | needs persistence |
| `server::v1::contract::context::auth_key::should_not_allow_deleting_an_auth_key_for_unauthenticated_users` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_when_the_auth_key_cannot_be_generated` | needs persistence |
| `server::v1::contract::context::stats::should_expose_an_enabled_zero_value_persisted_metric` | needs persistence |
| `server::v1::contract::context::auth_key::should_fail_without_a_source_path_when_the_auth_key_to_delete_does_not_exist` | needs persistence |
| `server::v1::contract::context::auth_key::should_allow_reloading_keys` | needs persistence |
| `server::v1::contract::context::auth_key::should_allow_uploading_a_preexisting_auth_key` | needs persistence |
| `server::v1::contract::context::auth_key::deprecated_generate_key_endpoint::should_fail_generating_a_new_auth_key_when_the_key_duration_is_invalid` | needs persistence |
| `server::v1::contract::context::auth_key::deprecated_generate_key_endpoint::should_allow_generating_a_new_auth_key` | needs persistence |
| `server::v1::contract::context::whitelist::should_allow_reload_the_whitelist_from_the_database` | needs persistence |
| `server::v1::contract::context::whitelist::should_allow_removing_a_torrent_from_the_whitelist` | needs persistence |
| `server::v1::contract::context::whitelist::should_allow_whitelisting_a_torrent` | needs persistence |
| `server::v1::contract::context::whitelist::should_allow_whitelisting_a_torrent_that_has_been_already_whitelisted` | needs persistence |
| `server::v1::contract::context::whitelist::should_fail_removing_a_torrent_from_the_whitelist_when_the_provided_infohash_is_invalid` | needs persistence |
| `server::v1::contract::context::whitelist::should_fail_when_the_torrent_cannot_be_removed_from_the_whitelist` | needs persistence |
| `server::v1::contract::context::whitelist::should_fail_when_the_torrent_cannot_be_whitelisted` | needs persistence |
| `server::v1::contract::context::whitelist::should_fail_when_the_whitelist_cannot_be_reloaded_from_the_database` | needs persistence |
| `server::v1::contract::context::whitelist::should_fail_whitelisting_a_torrent_when_the_provided_infohash_is_invalid` | needs persistence |
| `server::v1::contract::context::whitelist::should_not_allow_removing_a_torrent_from_the_whitelist_for_unauthenticated_users` | needs persistence |
| `server::v1::contract::context::whitelist::should_not_fail_trying_to_remove_a_non_whitelisted_torrent_from_the_whitelist` | needs persistence |
| `server::v1::contract::context::whitelist::should_reject_whitelist_requests_when_listed_mode_is_disabled_without_database_access` | needs persistence |

### torrust-tracker-http-core (--lib), 2 tests

| Test | Class |
| --- | --- |
| `container::tests::the_container_initialized_from_the_core_configuration::it_should_publish_the_events_of_its_instance_with_the_public_url_to_its_own_event_bus` | needs persistence |
| `container::tests::the_container_initialized_from_the_core_configuration::it_should_compose_the_tracker_core_over_the_configured_database_with_the_given_core_configuration` | needs persistence |

### torrust-tracker-udp-server (--lib), 25 tests

| Test | Class |
| --- | --- |
| `handlers::announce::tests::announce_request::using_ipv4::it_should_reject_an_announce_with_a_negative_number_of_bytes_left` | helper only |
| `handlers::announce::tests::announce_request::it_should_encode_only_peer_addresses_matching_the_request_family` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::an_announced_peer_should_be_added_to_the_tracker` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::from_a_loopback_ip::each_listener_should_use_its_own_configured_external_ip` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::should_send_the_udp4_announce_event` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::the_announced_peer_should_not_be_included_in_the_response` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::the_tracker_should_always_use_the_remote_client_ip_but_not_the_port_in_the_udp_request_header_instead_of_the_peer_address_in_the_announce_request` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::it_should_preserve_an_announce_service_failure_for_packet_error_routing` | helper only |
| `handlers::announce::tests::announce_request::using_ipv6::an_announced_peer_should_be_added_to_the_tracker` | helper only |
| `handlers::announce::tests::announce_request::using_ipv4::when_the_announce_request_comes_from_a_client_using_ipv4_the_response_should_not_include_peers_using_ipv6` | helper only |
| `handlers::announce::tests::announce_request::using_ipv6::the_announced_peer_should_not_be_included_in_the_response` | helper only |
| `handlers::announce::tests::announce_request::using_ipv6::should_send_the_udp6_announce_event` | helper only |
| `handlers::announce::tests::announce_request::using_ipv6::the_tracker_should_always_use_the_remote_client_ip_but_not_the_port_in_the_udp_request_header_instead_of_the_peer_address_in_the_announce_request` | helper only |
| `handlers::announce::tests::announce_request::using_ipv6::when_the_announce_request_comes_from_a_client_using_ipv6_the_response_should_not_include_peers_using_ipv4` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_preserve_a_scrape_service_failure_for_packet_error_routing` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_preserve_the_order_of_eight_requested_info_hashes` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_publish_an_accepted_scrape_event_for_an_ipv4_client` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_publish_a_cookie_error_and_answer_when_cookie_validation_is_disabled` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_publish_an_accepted_scrape_event_for_an_ipv6_client` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_return_an_entry_for_each_duplicate_requested_info_hash` | helper only |
| `handlers::scrape::tests::scrape_request::it_should_return_the_persisted_downloads_of_torrents_absent_from_memory_in_request_order` | needs persistence |
| `handlers::scrape::tests::scrape_request::it_should_return_zeroed_statistics_when_the_tracker_does_not_have_the_requested_torrent` | helper only |
| `handlers::scrape::tests::scrape_request::with_a_public_tracker::it_should_return_statistics_when_the_public_tracker_has_the_requested_torrent` | helper only |
| `handlers::scrape::tests::scrape_request::with_a_whitelisted_tracker::it_should_return_statistics_when_the_listed_tracker_has_a_whitelisted_torrent` | helper only |
| `handlers::scrape::tests::scrape_request::with_a_whitelisted_tracker::it_should_return_zeroed_statistics_when_the_listed_tracker_has_not_whitelisted_the_torrent` | helper only |
