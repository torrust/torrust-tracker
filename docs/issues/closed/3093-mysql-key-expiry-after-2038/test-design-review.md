---
doc-type: test-design-review
issue-spec: docs/issues/closed/3093-mysql-key-expiry-after-2038/ISSUE.md
last-updated-utc: "2026-12-01 18:56"
---

# Test design review: MySQL key expiry after 2038

Prose-first Arrange-Act-Assert comparison of each regression test of the spec, written before maintainer review and
commit, as the `write-unit-test` skill asks. The defect is a property of a real MySQL column, so the test that sees it
fails only against a MySQL server and runs in the Docker-based driver test; the spec's Regression Test Strategy says
why. The shared scenario also runs in the default `cargo test`, on SQLite, where it passes before and after the fix.

## Shared scenario (`packages/tracker-core/src/databases/driver/mod.rs`)

- Test: `it_should_save_and_load_an_authentication_key_that_expires_after_2038`, run by
  `handling_authentication_keys::run` for each driver.
- Arrange: a permanent key whose `valid_until` is set to each of two values: 2147483648 s (the first second after the
  signed 32-bit range) and 4294967296 s (the first after the unsigned 32-bit range). Both literals stay in the test.
- Act: `add_key_to_keys`, then `get_key_from_keys`.
- Assert: the insert succeeds, and the loaded `valid_until` equals the stored value. The failure messages name the
  value, so a failing run reads "a key expiring at 2147483648 s should be stored: ... code 22003" without opening the
  test.
- Review: the expected value is the same literal as the stored one, not derived from production code. The loop covers
  two values of one behavior (the range of the column), so it is one test and not two. `run` groups the key scenarios
  because the Clippy cognitive-complexity limit of `run_tests` was reached.

## MySQL upgrade path (`packages/tracker-core/src/databases/driver/mysql/mod.rs`)

- Test: the legacy-upgrade part of `run_mysql_driver_tests`, with two named helpers:
  `insert_keys_before_the_upgrade` and `assert_keys_survived_the_upgrade`.
- Arrange: the pre-v4 schema, built by the existing `create_legacy_pre_v4_schema` helper, holding a permanent key
  (`NULL`) and a key at 2147483647 s, the largest value the old column holds. The two key texts and that value are
  named constants (`LARGEST_EXPIRY_OF_THE_LEGACY_COLUMN`) next to the helpers.
- Act: `create_database_tables()`, which fakes the legacy migrations and runs the later ones, the new migration
  included.
- Assert: `torrents.completed`, `torrent_aggregate_metrics.value` and `keys.valid_until` are `bigint` (the first two
  are the checks of the download-counter migration, kept), `keys.valid_until` is nullable, both keys are loaded unchanged, and a key that expires at
  4294967296 s is stored.
- Review: the helpers each carry one named action at one abstraction level; the Act stays in the test. The legacy
  `CREATE TABLE` helper is untouched on purpose: it must keep describing the schema the migration upgrades.

## Proof that the tests guard the bug

Both were seen to fail before the migration existed, for the reason of the bug: the shared scenario at the insert
with code `22003`, and the upgrade test at the column type (`int`, expected `bigint`). See V3 of
[`manual-verification-evidence.md`](manual-verification-evidence.md). The same commit that adds the migration turns
both green. A mutation of the fix would be the same as removing the migration, which is the red run.
