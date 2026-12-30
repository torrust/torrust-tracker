---
doc-type: issue-lessons
issue: 3192
package: torrust-tracker-http-protocol
---

# HTTP-Protocol Testing Lessons

Candidate lessons collected while working on Issue #3192. Promoting any of them into `docs/testing/`, the skills or
a production change is a separate decision after this issue, per the
[subissue guidelines](../1347-overhaul-packages-testing/subissue-spec-guidelines.md). The
[findings register](ISSUE.md#findings-register) holds each finding's text and owner; this file records the lesson and
the issue or draft that owns the work.

## Follow-Up Candidates

| Source | Candidate | Owner and state (2026-12-22) |
| --- | --- | --- |
| Finding F1 | Refuse a malformed percent escape in `info_hash` and `peer_id` instead of reading it as other bytes. | Issue #3198, fixed by PR #3235. |
| Findings F2 and F3 | Decode compact peers without panicking on a short slice or losing the IPv6 peers. | Issue #3207, fixed by PR #3238. |
| Finding F4 | Accept `event=` as no event. | Issue #3187, fixed by PR #3233. |
| Finding F5 | Refuse an announce that repeats a scalar parameter. | Issue #3234, fixed by PR #3259. The other leniencies of F5 are decided as accepted and tested in S1. |
| Finding F7, [query parser record](test-refactor-plans/v1-query.md) | Skip empty query segments instead of refusing the request with an empty echo. | Draft spec `docs/issues/drafts/http-query-empty-segments/ISSUE.md` (PR #3288, merged, option B decided); no issue exists yet. |
| Finding F8, [scrape builder record](test-refactor-plans/v1-requests-scrape-builder.md) | Make `QueryBuilder::default()` hold no info-hash, so that `add_info_hash` sends only what the caller added, and correct the `axum-http-server` contract test that sends one twice. | No issue exists yet (2026-12-25). |
| [Scrape builder record](test-refactor-plans/v1-requests-scrape-builder.md) | Remove `QueryParams::set_one_info_hash_param`, which has no caller, and let the two `TryFrom` conversions of `scrape_builder::Query` share one loop. | Same issue as F8; none exists yet (2026-12-25). |
| [Query parser record](test-refactor-plans/v1-query.md) | Reword the `add-rust-dependency` skill step that runs `cargo update -p <crate>` for a crate that is already in the lockfile. | No owner yet. `cargo update -p quickcheck` downgraded `rand` from 0.10.5 to 0.8.8 for two unrelated crates; a plain build added only the two new entries. |

## Testing Lessons

- **Measure what a property's generator reaches.** The first never-panics generator almost never sent untrusted text
  to the parsers of the announce params, because one malformed segment refuses the whole query. Panics planted in
  each parser, with the property run 20 times against each, showed the gap; the property passing did not.
- **Assert the error, not only that there is one.** Mutants that named the wrong param or the wrong length survived
  the old `is_err()` tests.
- **Pin only the text that the code under test owns.** A conversion that adds a prefix is tested with the prefix and
  the inner error's own text, so a change of the inner message does not break it.
