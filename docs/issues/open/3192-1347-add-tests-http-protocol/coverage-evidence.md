---
doc-type: coverage-evidence
issue: 3192
package: torrust-tracker-http-protocol
measured-commit: 939c3dd7944b9242a39092cf6c86b4f5031b183d
measured-utc: 2026-12-03
---

# Coverage Evidence - `torrust-tracker-http-protocol`

Baseline for the sub-issue spec of the `http-protocol` package tests (EPIC #1347). Measured at
`torrust/develop` commit `939c3dd79` (full SHA `939c3dd7944b9242a39092cf6c86b4f5031b183d`,
`Merge torrust/torrust-tracker#3159: chore(issues): archive the spec of issue 3145 to docs/issues/closed`),
with `cargo-llvm-cov 0.9.1` and stable Rust 1.100.0 (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), from a
clean workspace (`cargo llvm-cov clean --workspace` before each run). Every figure is filtered to
`packages/http-protocol/src/` (23 `.rs` files, 15 with executable lines). The totals include the
helper functions of the in-file `#[cfg(test)]` modules, so they are not production-only coverage.
The package has no `tests/` directory, no benches and no examples; its 14 doctests (12 plain and 2 `compile_fail`) are not counted
by `cargo llvm-cov` (they need nightly `--doctests`) and are not a coverage source here.

```console
cargo llvm-cov clean --workspace
cargo llvm-cov -p torrust-tracker-http-protocol --all-features --lib --json --output-path .tmp/http-protocol-coverage/unit.json
cargo llvm-cov clean --workspace
cargo llvm-cov -p torrust-tracker-http-protocol --all-features --json --output-path .tmp/http-protocol-coverage/aggregate.json
```

Each table total is the sum of the per-file summaries whose path contains `packages/http-protocol/src/`
(the in-file `#[cfg(test)]` helpers are inside those files, so they are counted). The same filter over
`aggregate.json` gives the aggregate row; it prints `{"files":15,"lines":"1221/1500","regions":"1342/1647","functions":"178/228"}`
for both reports at the measured commit:

```console
jq -c '[.data[0].files[] | select(.filename | contains("packages/http-protocol/src/")) | .summary]
  | {files: length,
     lines: "\(map(.lines.covered) | add)/\(map(.lines.count) | add)",
     regions: "\(map(.regions.covered) | add)/\(map(.regions.count) | add)",
     functions: "\(map(.functions.covered) | add)/\(map(.functions.count) | add)"}' \
  .tmp/http-protocol-coverage/unit.json
```

| Scope | Tests | Lines | Regions | Functions |
| --- | ---: | ---: | ---: | ---: |
| Unit-only (`--all-features --lib`) | 97 unit | 1,221 / 1,500 (81.40%) | 1,342 / 1,647 (81.48%) | 178 / 228 (78.07%) |
| Aggregate (`--all-features`, all targets) | 97 unit (no other target exists) | 1,221 / 1,500 (81.40%) | 1,342 / 1,647 (81.48%) | 178 / 228 (78.07%) |

The two rows are equal because the package has no integration target. The consumers of the package
(`http-core`, `axum-http-server`, `tracker-client`) exercise it too, but a package-scoped run does
not attribute their tests to it, and the EPIC policy does not accept indirect coverage as evidence
of unit protection. No consumer-attributed measurement is recorded.

**Difference from the EPIC figure.** The EPIC "Remaining Package Needs" row says 79.0% (1,068 / 1,352),
measured on 2026-11-09 with `cargo-llvm-cov 0.6.16` and Rust 1.99.1. This measurement is 81.40%
(1,221 / 1,500). The denominators differ because `develop` changed under the package since then
(for example #3089 and the error-message work added code and tests) and because `cargo-llvm-cov 0.9.1` on
Rust 1.100.0 counts lines differently (see the tracker-core evidence of #2902). Compare figures only
within this document.

## Slice Measurements

### S1 (announce parsing: `announce.rs` parse side, `query.rs`, `percent_encoding.rs`), 2026-12-15

Measured on branch `3192-1347-add-tests-http-protocol-announce-parsing` at the commit with subject
`test(http-protocol): [#3192] expect only the prefix of a malformed query failure reason` (review round 2 of
PR #3300, 2026-12-22), rebased on `torrust/develop` the same day, with `cargo-llvm-cov 0.9.1` and stable Rust 1.100.1, the same commands and
filter as the baseline (`cargo llvm-cov clean --workspace` before each run):

| Scope | Tests | Lines | Regions | Functions |
| --- | ---: | ---: | ---: | ---: |
| Unit-only (`--all-features --lib`) = aggregate | 224 unit | 1,755 / 1,987 (88.32%) | 2,024 / 2,272 (89.08%) | 265 / 309 (85.76%) |

Change from the baseline: lines +6.92 pp, regions +7.60 pp, functions +7.69 pp (the unit-only and aggregate
reports are equal, as at the baseline). The unit tests rose from 97 to 224; part of that came from other
merged work (for example the scrape tests of #3230, #3235 and #3259), not from this slice. The
totals include the lines of the in-file test code, so adding tests adds covered lines to both numerator and
denominator. The files of the slice:

| Source file | Lines | Regions | Functions |
| --- | ---: | ---: | ---: |
| `v1/requests/announce.rs` | 575 / 636 (90.4%) | 646 / 731 (88.4%) | 84 / 96 (87.5%) |
| `v1/query.rs` | 253 / 256 (98.8%) | 322 / 326 (98.8%) | 52 / 53 (98.1%) |
| `percent_encoding.rs` | 106 / 106 (100.0%) | 139 / 139 (100.0%) | 18 / 18 (100.0%) |

`announce.rs` still holds the client side (`AnnounceBuilder`, `Display`), which slice S2 covers. The three
uncovered lines of `query.rs` are the `shrink` of the never-panics property's generator, which `quickcheck`
calls only after a failure. Unit-only coverage was already 100% for `query.rs` and `percent_encoding.rs` at the
baseline; their work was breadth and test design, recorded with mutation evidence in their decision records.

### S2 (the scrape parser and the request builders: `scrape.rs`, `scrape_builder.rs`, `announce.rs` client side), 2026-12-25

Measured on branch `3192-1347-add-tests-http-protocol-scrape-and-builders` at the commit with subject
`test(http-protocol): [#3192] cover the announce a client sends and the echo limit of its errors`, with
`cargo-llvm-cov 0.9.1` and stable Rust 1.100.1, the same commands and filter as the baseline:

| Scope | Tests | Lines | Regions | Functions |
| --- | ---: | ---: | ---: | ---: |
| Unit-only (`--all-features --lib`) = aggregate | 248 unit | 2,000 / 2,126 (94.07%) | 2,280 / 2,410 (94.61%) | 302 / 324 (93.21%) |

Change from S1: lines +5.75 pp, regions +5.52 pp, functions +7.45 pp. Change from the baseline: lines +12.67 pp,
regions +13.12 pp, functions +15.14 pp. All 24 new unit tests come from this slice. The files of the slice:

| Source file | Lines | Regions | Functions |
| --- | ---: | ---: | ---: |
| `v1/requests/announce.rs` | 712 / 714 (99.7%) | 786 / 796 (98.7%) | 103 / 103 (100.0%) |
| `v1/requests/scrape.rs` | 186 / 186 (100.0%) | 205 / 205 (100.0%) | 30 / 30 (100.0%) |
| `v1/requests/scrape_builder.rs` | 109 / 112 (97.3%) | 129 / 133 (97.0%) | 23 / 24 (95.8%) |

The two uncovered lines of `announce.rs` are the unreachable `panic!` arms of two test helpers. The three of
`scrape_builder.rs` are `QueryParams::set_one_info_hash_param`, which has no caller and is recorded in
[lessons.md](lessons.md) with finding F8.

## Per-file inventory (unit-only = aggregate)

Order is by risk rank (see the spec), not alphabetical. Rank 1 is parsing of untrusted client input.

| Rank | Source file | Lines | Regions | Functions | Existing tests |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | `v1/requests/announce.rs` | 459 / 533 (86.1%) | 506 / 592 (85.5%) | 61 / 75 (81.3%) | 29 |
| 1 | `v1/query.rs` | 155 / 155 (100.0%) | 194 / 196 (99.0%) | 30 / 30 (100.0%) | 16 |
| 1 | `percent_encoding.rs` | 49 / 49 (100.0%) | 71 / 71 (100.0%) | 8 / 8 (100.0%) | 5 |
| 1 | `v1/requests/scrape.rs` | 98 / 103 (95.1%) | 115 / 118 (97.5%) | 18 / 19 (94.7%) | 10 |
| 2 | `v1/requests/scrape_builder.rs` | 24 / 69 (34.8%) | 26 / 70 (37.1%) | 7 / 17 (41.2%) | 0 |
| 3 | `v1/responses/announce/encoding.rs` | 132 / 161 (82.0%) | 155 / 201 (77.1%) | 15 / 17 (88.2%) | 2 |
| 3 | `v1/responses/announce/deserialization.rs` | 0 / 19 (0.0%) | 0 / 17 (0.0%) | 0 / 4 (0.0%) | 0 |
| 3 | `v1/responses/announce/data.rs` | 7 / 13 (53.8%) | 4 / 7 (57.1%) | 1 / 2 (50.0%) | 0 |
| 3 | `v1/responses/scrape/encoding.rs` | 67 / 67 (100.0%) | 60 / 60 (100.0%) | 6 / 6 (100.0%) | 3 |
| 3 | `v1/responses/scrape/deserialization.rs` | 0 / 81 (0.0%) | 0 / 84 (0.0%) | 0 / 13 (0.0%) | 0 |
| 3 | `v1/responses/scrape/data.rs` | 6 / 6 (100.0%) | 7 / 7 (100.0%) | 2 / 2 (100.0%) | 0 |
| 3 | `v1/responses/error.rs` | 67 / 72 (93.1%) | 66 / 69 (95.7%) | 12 / 13 (92.3%) | 6 |
| 4 | `v1/services/peer_ip_resolver.rs` | 118 / 133 (88.7%) | 90 / 107 (84.1%) | 12 / 16 (75.0%) | 6 |
| 5 | `v1/echo.rs` | 26 / 26 (100.0%) | 38 / 38 (100.0%) | 5 / 5 (100.0%) | 5 |
| 5 | `test_helpers.rs` | 13 / 13 (100.0%) | 10 / 10 (100.0%) | 1 / 1 (100.0%) | test support |
| 5 | `v1/auth.rs`, `lib.rs`, `v1/mod.rs`, `v1/requests/mod.rs`, `v1/responses/mod.rs`, `v1/responses/announce/mod.rs`, `v1/responses/scrape/mod.rs`, `v1/services/mod.rs` | no executable entries | - | - | declarations and one error enum |

Existing test counts are `#[test]` plus `#[rstest]` attributes per file (an `#[rstest]` with several
`#[case]` rows counts once; the 97 unit tests are the passed count of `cargo test -p
torrust-tracker-http-protocol --lib`). The 23 `.rs` files are all listed once: 15 rows with executable
lines and the 8 declaration files of the last row.

## Uncovered groups (unit-only), by behavior

Line numbers drift with every commit, so groups are named by behavior. Classification is the T1
hypothesis; each file's decision record (slice work) confirms or changes it. Words: **unit** = the
module decides it and a unit test can observe it; **collaborator-owned** = the rule lives elsewhere;
**finding** = needs a production decision first; **unselected** = no reason to skip, simply not yet tested.

| File | Uncovered group | Class | Hypothesis |
| --- | --- | --- | --- |
| `requests/announce.rs` | `Event::Empty` parse and `Display`, `Compact::Accepted` parse and `Display` | unit (event: finding F4 decides `event=`) | Test candidate |
| `requests/announce.rs` | `NumberOfBytes::get` (reached only through `Display`/builder) | unit | Test candidate, covered through the round trip |
| `requests/announce.rs` | `From<ParseQueryError>` and `From<ParseAnnounceQueryError>` for the error response (client-visible `failure reason` text) | unit | Test candidate (highest: this is what a malformed client reads) |
| `requests/announce.rs` | `Display for Announce` (client-side query string), `AnnounceBuilder` setters | unit | Test candidate; property: parse(display(x)) == x |
| `requests/scrape.rs` | `From<ParseScrapeQueryError>` for the error response | unit | Test candidate |
| `requests/scrape_builder.rs` | `Query`, `QueryBuilder`, `QueryParams`, both `TryFrom<..> for Query` conversions, `ConversionError` | unit | Test candidate (client-side builder, 0 tests) |
| `responses/announce/encoding.rs` | `CompactPeer::new_from_bytes` and `From<Peer>` (IPv4/IPv6 split), `CompactPeer::new`, IPv6 compact encoding | unit | Test candidate; finding F2 (panic on short slices) |
| `responses/announce/deserialization.rs` | whole file (client-side decoding of announce responses, `DeserializedCompactParsed`) | unit | Test candidate; finding F3 (`peers6` dropped) |
| `responses/announce/data.rs` | `AnnouncePolicy::default` | unit | Test candidate (operator-visible default: 120 / 120) |
| `responses/scrape/deserialization.rs` | whole file (client-side decoding of scrape responses) | unit | Test candidate |
| `responses/error.rs` | `From<auth::Error> for Error` | unit | Test candidate |
| `services/peer_ip_resolver.rs` | `RemoteClientAddr::ip`/`port`, the `ReverseProxyMode` `bool` conversions | unit | Test candidate |
| (test helper) | the `panic!` arm of a test helper in `announce.rs` | none | Test support, no decision |

## Test-Technique Assessment (initial)

The package is pure code (no I/O, no async), so every behavior is unit-testable and there is no integration level.

| Seam | Candidate | Decision at T1 |
| --- | --- | --- |
| `Query::from_str`, `Announce::try_from(Query)`, `Scrape::try_from(Query)` on arbitrary text | Property: never panics, always returns `Ok` or a typed error (the in-tree substitute for a fuzz target) | Select (S1) |
| `Announce` to query string to `Announce` | Round trip over the representable states (not `PeerIp::DnsName` or `Invalid`, which `Display` drops by design) | Select (S2) |
| `percent_encode_byte_array` and `percent_decode_info_hash` / `percent_decode_peer_id` | Round trip for any 20 bytes; decoder never panics on arbitrary text | Select (S1) |
| Announce compact encoding, then `DeserializedCompact` | Round trip of the IPv4 part; length is 6 bytes per IPv4 peer and 18 per IPv6 peer | Select (S3) |
| `echo` | Output length bounded by `MAX_ECHOED_CHARACTERS` plus the marker, no raw control characters | Candidate; already well covered by examples, select only if a mutant survives |
| `PeerIp::from_raw`, `is_dns_name` | Discrete branch policy (five states) | Reject: examples are clearer |
| `Event`, `Compact` parsing | Two to four enumerable cases | Reject: `rstest` cases |
| `cargo-fuzz` (libFuzzer) targets for the three parsers | - | Reject for this issue, see the spec (needs nightly, a separate `fuzz/` crate and a CI decision) |

Property tests use `quickcheck` and `quickcheck_macros`, already dev-dependencies of `udp-protocol`,
`udp-core`, `primitives` and `tracker-core`, added here with the `add-rust-dependency` skill and checked
with `cargo machete --with-metadata`.
