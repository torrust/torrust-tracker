# PR #3223 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3223>.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: for finding F20 only (review 6303976802, submitted before the merge and not processed when it merged), the disposition `NO_ACTION` (audit-only recording) was approved by the maintainer in the session chat on 2026-12-11, the time not recorded, in answer to the proposal to record the Nit after the merge: "Do it after the merge". Recorded here on 2026-12-14 10:27 UTC, before any push or reply of the close-up branch, as `process-pr-review` step 2 asks since version 1.12.

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Round 1 is review 6299486034 by `coderabbitai[bot]` (F1, F2, two inline threads; its review body holds no other actionable assertion). Round 2 is review 6300210257 by `da2ce7`, an approving review with seven inline findings (F3 to F9); its body repeats them and adds none. Round 3 is review 6300959668 by `da2ce7`, an approving review with two inline nits (F10, F11); its body repeats them and adds none. Round 4 is review 6301219447 by `coderabbitai[bot]` with three inline findings (F12 to F14); its body repeats them and adds none. Round 5 is review 6301506622 by `coderabbitai[bot]` with one inline finding (F15). Round 6 is the reviews 6302288226 and 6302956243 by `da2ce7`, with four findings (F16 to F19) after the five-round limit; the maintainer chose to go on. Review 6303976802 by `da2ce7` approved head `ffb9b117a` before the merge and holds one finding (F20), recorded here after the merge by the close-up pull request.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3223-f1 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3223-f2 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3223-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3223-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3223-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3223-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3223-f7 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3223-f8 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3223-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3223-f10 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3223-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3223-f12 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3223-f13 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3223-f14 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3223-f15 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3223-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3223-f17 | da2ce7 | Minor (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F18 | review-finding:pr-3223-f18 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3223-f19 | da2ce7 | Nit | documentation | ORIGINAL | NO_ACTION | RESOLVED |
| F20 | review-finding:pr-3223-f20 | da2ce7 | Nit | maintainability | ORIGINAL | NO_ACTION | NON_RESOLVABLE |

## Finding Details

### F1 - Quote the URLs in the recorded curl commands

- PR number: 3223
- Source review ID: 6299486034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888365182
- Concern: the `curl` command lines in `evidence/recheck-http.txt` and `evidence/recheck-aria2-stopped.txt` are printed without quotes, so pasted into a shell the first unquoted `&` ends the command and the request loses `numwant=0` and `event=stopped`.
- Solution: valid. The recheck script passed each URL to `curl` as one quoted argument, so the recorded outputs are right, but the captured command text was printed without the quotes and could not be copied. Quoted all ten `curl` command lines of the two files (eight in `recheck-http.txt`, two in `recheck-aria2-stopped.txt`) and said so in `manual-verification-evidence.md`; the outputs are unchanged. The earlier V1 file `reproduction-http.txt` already had quoted URLs.
- Current-tree verification: `grep -c "^\$ curl -s http" docs/issues/open/3173-num-want-parity/evidence/*.txt` prints 0 for every file, and `grep -c "^\$ curl -s '"` prints 8 for `recheck-http.txt` and 2 for `recheck-aria2-stopped.txt`.
- Resolution reference: docs(issues): quote the curl URLs in the num_want recheck evidence (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888462374

### F2 - Keep M3 open until a real client uses UDP

- PR number: 3223
- Source review ID: 6299486034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888365202
- Concern: manual scenario M3 specifies a real client announcing and stopping over UDP, but the record marks it `DONE` on the strength of aria2 over HTTP and `tracker_client` over UDP, neither of which is that scenario.
- Solution: valid. aria2 1.37 has no UDP tracker support (its log says "udp is not supported yet") and no other UDP-capable client is installed here. Marked M3 `BLOCKED` in the verification plan, put task T6 back to `IN_PROGRESS`, reworded the V3 outcome to "Verified over HTTP, not verified with a real client over UDP", and logged it in the spec's progress log. The UDP run is left to a machine with Transmission or qBittorrent; the maintainer decides whether it is a merge condition.
- Current-tree verification: `grep -n "^| M3" docs/issues/open/3173-num-want-parity/ISSUE.md` shows `BLOCKED`; the `T6` row shows `IN_PROGRESS`; `manual-verification-evidence.md` section V3 states the UDP half is not verified.
- Resolution reference: docs(issues): keep manual scenario M3 open until a real UDP client runs it (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888462747

### F3 - The recorded red output was not produced by the committed tests

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932366
- Concern: the header of `evidence/red-tests-before-the-fix.txt` names a commit `test(udp-core): ...` that does not exist, the line numbers (`announce.rs:658`, 704, 724) are those of a draft the completion review says was rewritten, and the `udp-server` section is a paraphrase, not output.
- Solution: valid, and a statement in my own record that went further than what ran. Restored the four source files of the tree to the commit `test(announce): add red tests for the num_want and numwant parity (#3173)` (`git checkout <commit> -- <files>`), reran the three red commands, and replaced the file with the captured output, filtered only to the lines that start with the word `test` or hold a panic, an assertion, an expected/got line or the result line, with the header stating the code state by commit subject and the filter. The new capture reports `announce.rs:664`, `712` and `732`, the lines the reviewer cites, and real udp-server and parity output. The files were restored afterwards (`git status` clean).
- Current-tree verification: `sed -n 1,5p` of the file shows the new header; `grep -n "announce.rs:664\|announce.rs:712\|announce.rs:732" docs/issues/open/3173-num-want-parity/evidence/red-tests-before-the-fix.txt` finds the three lines; `grep -c "test(udp-core)"` prints 0.
- Resolution reference: docs(issues): rerun the red tests at the committed state and record the real output (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889109799

### F4 - The conversion's unit table has no red run

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932381
- Concern: the `udp-core` unit table of `peer_builder::peers_wanted` arrived with the fix, so the red record covers only the service, contract and parity tests; `fix-bug` asks for a red run of every maintained regression test, by mutating the code and restoring it.
- Solution: valid. Put the old mapping (a value `<= 0` means as many as possible) back inside `peers_wanted`, ran `cargo test -p torrust-tracker-udp-core peer_builder::tests`, and restored the file. The run is red for exactly the cases the reviewer predicted: `case_2_zero_peers` and the three refusal cases (`-2`, `-100`, `i32::MIN`) fail; `-1` and the positive cases stay green. Recorded in `evidence/mutation-run-peers-wanted.txt`.
- Current-tree verification: `grep -c "\.\.\. FAILED" docs/issues/open/3173-num-want-parity/evidence/mutation-run-peers-wanted.txt` prints 4 (the `test result: FAILED` line is not counted); the record was recaptured with the full filter in round 3 (F10); `git diff torrust/develop -- packages/udp-core/src/peer_builder.rs` shows the committed `peers_wanted` body, not the mutation.
- Resolution reference: docs(issues): record the mutate-then-restore run of the conversion unit table (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889110217

### F5 - The description closes the issue while M3 is blocked and T6 is open

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932394
- Concern: the PR description said `Closes #3173` and presented V3 over HTTP plus the tests as the whole check, while the spec keeps M3 `BLOCKED` and T6 `IN_PROGRESS` and calls manual verification mandatory.
- Solution: valid. The M3 run needs a real UDP-capable client, which I cannot run here and which I will not install from the internet without permission. Changed the description to `Related to #3173`, added a paragraph that says M3 is blocked and that the close-up pull request closes the issue once M3 has run or the maintainer accepts the gap in writing, and made the validation paragraph say that the UDP `stopped` case rests on `tracker_client` and the tests. Recorded the choice in the spec's progress log as the author's conservative default, pending the maintainer. The description is not a repository file, so the in-tree record is the spec commit below.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3223 --jq .body` starts with `Related to #3173` and holds no closing keyword for another issue; `grep -n "does not close the issue" docs/issues/open/3173-num-want-parity/ISSUE.md` finds the progress-log entry.
- Resolution reference: docs(issues): record that PR 3223 does not close the issue while M3 is blocked (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889110645

### F6 - The numwant row says a value above the tracker limit is never refused, but a value above u32::MAX is

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932405
- Concern: `numwant` is parsed as a `u32`, so `4294967296` is refused (the pull request's own tests assert it), while the crate docs list only negative and non-integer values as refused.
- Solution: valid. The row now says a value above the tracker limit is capped, never refused, as long as it fits an unsigned 32-bit integer, and that a negative, non-integer or non-numeric value, or one above `4294967295`, is refused. Swept the other statements of the same kind: the spec's task text and AC4, and a comment in `tests/num_want_parity.rs`, now say "up to what the wire type holds" (commit `docs(issues): limit the never-refused claim for a large num_want to what the wire type can carry (#3173)`), and the PR description says it too.
- Current-tree verification: `sed -n 55p packages/axum-http-server/src/lib.rs` shows the new row; `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p torrust-tracker-axum-http-server` exits 0; `git grep -n "never refused"` shows each remaining use qualified or about UDP.
- Resolution reference: docs(axum-http-server): say that a numwant above u32::MAX is refused (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889111080

### F7 - The new root test binary does not follow the execution model the guide describes

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932413
- Concern: `tests/AGENTS.md` says each top-level binary has one `#[tokio::test]` runner that starts the tracker, and names the `src/bin` tools as the only exception, but `num_want_parity.rs` has three tests and starts no application.
- Solution: valid. Added an exception paragraph beside the `src/bin` one: the parity test composes the `udp-core` and `http-core` services on one `tracker-core` container, drives each through its public `handle_announce`, holds several tests, needs no port or workspace, and a test of that kind belongs here only when the contract is the comparison of two protocols.
- Current-tree verification: `sed -n 52,58p tests/AGENTS.md` shows the paragraph; `linter markdown` passes in the pre-commit gate of the commit.
- Resolution reference: docs(tests): document the cross-protocol parity test as an exception to the runner model (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889111591

### F8 - The test name promises the tracker limit, but no case reaches it

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932420
- Concern: the udp-core test `..._capped_by_the_swarm_and_the_tracker_limit` runs against a swarm of two peers and a limit of 74, so every case is capped by the swarm; `i32::MAX` returns 2 because of the swarm.
- Solution: valid. Renamed the test to `it_should_return_the_number_of_peers_the_client_wants_capped_by_the_swarm`, and updated the doc comment in `http-core` that cites it and the spec's references. The cap by the tracker limit stays covered where the swarm is larger than the limit: the parity test (80 other peers, limit 74) and the `tracker-core` `limit` tests. The AC4 evidence row now cites the parity test and says the udp-core test caps by the swarm only. The old name stays in `red-tests-before-the-fix.txt`, which records the committed state.
- Current-tree verification: `git grep -n "capped_by_the_swarm_and_the_tracker_limit" -- packages tests docs/issues/open/3173-num-want-parity/ISSUE.md` finds nothing; `cargo test -p torrust-tracker-udp-core` and `-p torrust-tracker-http-core` pass.
- Resolution reference: test(udp-core): name the num_want cap test for what it checks, the swarm (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889112054

### F9 - The comment says the refusal comes before anything else, but the cookie check and from_request run first

- PR number: 3223
- Source review ID: 6300210257
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4888932434
- Concern: the comment in `AnnounceService::handle_announce` claims the `num_want` refusal happens before anything else is looked at, but the connection cookie and `peer_builder::from_request` run first.
- Solution: valid. The comment now says the refusal comes before the whitelist check, which is the property the code and the whitelist-order test hold, and names what runs earlier. Swept for the phrase: no other record uses it.
- Current-tree verification: `sed -n 110,113p packages/udp-core/src/services/announce.rs` shows the new wording; `git grep -n "before anything"` finds nothing.
- Resolution reference: docs(udp-core): say the num_want refusal comes before the whitelist check, not before everything (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889112482

### F10 - The mutation record does not stand alone as evidence

- PR number: 3223
- Source review ID: 6300959668
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889487655
- Concern: `evidence/mutation-run-peers-wanted.txt` says its lines are kept as in the red record, but it drops about half the test lines and the assertion messages; it does not name the commit it ran at; the spec does not link it; and the audit's `grep -c FAILED` count for it is off by one because the result line also matches.
- Solution: valid, and a claim in my own record that went further than what ran (F3 was the same kind). Re-ran the mutation (the old mapping inside `peers_wanted`, the file restored afterwards, `git status` clean) with the same filter as the red record, so every `test` line and the left/right assertion lines are kept; the header now names the commit the tree was at by subject, states the filter and the counts (25 tests, 21 passed, 4 failed), and says how to count the failures. Linked the file from the spec's record of the test plan and corrected the count in the F4 entry of this audit.
- Current-tree verification: `grep -c "^test " docs/issues/open/3173-num-want-parity/evidence/mutation-run-peers-wanted.txt` prints 26 (25 tests and the result line) and `grep -c "\.\.\. FAILED"` prints 4; `grep -n "mutation-run-peers-wanted" docs/issues/open/3173-num-want-parity/ISSUE.md` finds the link; `git diff packages/udp-core/src/peer_builder.rs` is empty.
- Resolution reference: docs(issues): recapture the mutation run with the full filter, name its code state and link it from the spec (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889562367

### F11 - The max_peers_per_announce doc lacks the u32 bound

- PR number: 3223
- Source review ID: 6300959668
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889487678
- Concern: the `AnnouncePolicy::max_peers_per_announce` doc says a larger request is "capped, never refused" without the bound the `numwant` row and the spec now state: an HTTP `numwant` above `4294967295` is refused by the parser.
- Solution: valid, and a missed site of the F6 sweep. The doc now says capped, never refused, as long as the wire type can carry it (a UDP `i32`, an HTTP `u32`). Swept the remaining "never refused" sites: `peer_builder.rs` and `udp-server/src/lib.rs` speak of UDP only, where every positive `i32` fits; the `PeersWanted` doc in `tracker-core` is about the domain type, which never sees a wire value.
- Current-tree verification: `sed -n 52,60p packages/primitives/src/announce.rs` shows the new wording; `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p torrust-tracker-primitives` exits 0; `git grep -n "never refused" -- packages tests` lists the sites above.
- Resolution reference: docs(primitives): say the max_peers_per_announce cap never refuses what the wire type can carry (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889562954

### F12 - The red record's left assertion line ends mid-number

- PR number: 3223
- Source review ID: 6301219447
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889690909
- Concern: line 36 of `evidence/red-tests-before-the-fix.txt` ends mid-number at 400 bytes, so the capture was not filtered only by lines, as the header and the F3 entry of this audit say.
- Solution: valid, and the same kind of mistake as F3 and F10: my capture command cut every line at 400 bytes and the header said no line was changed. Recaptured the three red runs without the cut, from the same committed red state (the four source files restored and then put back, `git status` clean), and made the header say that every kept line is whole. The F3 entry's description of the filter is now true.
- Current-tree verification: `awk 'length($0)>=399' docs/issues/open/3173-num-want-parity/evidence/red-tests-before-the-fix.txt` reports line 36 with 506 characters ending in `event: Started }]`; the mutation record has no line cut at 300 (its two longer lines are headers).
- Resolution reference: docs(issues): recapture the red runs with no line shortened (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889802280

### F13 - Document how a repeated numwant param is handled

- PR number: 3223
- Source review ID: 6301219447
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889690925
- Concern: a query such as `numwant=1&numwant=abc` is accepted because `Query::get_param` returns the first value only, while the crate docs imply that every non-numeric value is refused.
- Solution: valid. Checked `Query::get_param` and `extract_numwant`: only the first value is read and validated, for every announce parameter read with `get_param`, not only `numwant` (a scrape reads its repeated `info_hash` with `get_param_vec`, see F15); this is existing behaviour that the pull request neither introduces nor changes. The `numwant` row of the crate docs now says that. Added three `http-protocol` tests that pin it (`numwant=1&numwant=abc` gives `Some(1)`, `numwant=0&numwant=-1` gives `Some(0)`, `numwant=abc&numwant=1` is refused), so the sentence cannot drift. Whether repeated parameters should be refused is a separate policy question under the inbound tolerance ADR; it is not decided or changed here.
- Current-tree verification: `cargo test -p torrust-tracker-http-protocol numwant` passes with the three new tests; `sed -n 55p packages/axum-http-server/src/lib.rs` ends with the repeated-parameter sentence; `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p torrust-tracker-axum-http-server` exits 0.
- Resolution reference: docs(axum-http-server): say that a repeated numwant param uses its first value (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889802759

### F14 - Describe the UDP input of the parity test accurately

- PR number: 3223
- Source review ID: 6301219447
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889690939
- Concern: `tests/AGENTS.md` says the parity test drives each service from the wire text, but the UDP path builds an `AnnounceRequest` from an `i32` in `tests/num_want_parity.rs` and does not parse bytes.
- Solution: valid. `tests/AGENTS.md` now says where each path starts: HTTP at the `numwant` query text through the public `http-protocol` types, UDP at an `AnnounceRequest` built from an `i32`, with the BEP 15 byte parsing of every `i32` pinned in `packages/udp-protocol`. Swept the same phrase in the spec (the test-observation paragraph and AC6) and in the two cross-reference comments of `udp-core` and `http-core`, which now say "the wire value of each"; the doc of `tests/num_want_parity.rs` itself was already accurate.
- Current-tree verification: `git grep -n "wire text" -- tests docs/issues/open/3173-num-want-parity packages` lists only the HTTP-specific uses (`tests/num_want_parity.rs` doc of the HTTP verdict); `sed -n 52,60p tests/AGENTS.md` shows the new wording.
- Resolution reference: docs(tests): say where each protocol path of the parity test starts (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889803201

### F15 - Limit the repeated-parameter claim to announces

- PR number: 3223
- Source review ID: 6301506622
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889911719
- Concern: the F13 entry of this audit says only the first value of a repeated parameter is read "for every parameter", but a scrape request reads and validates up to 100 repeated `info_hash` parameters.
- Solution: valid, an over-general statement in my own record (the same kind as F3, F10 and F12). `packages/http-protocol/src/v1/requests/scrape.rs` reads `info_hash` with `get_param_vec`, while every announce parameter is read with `get_param`. Limited the F13 entry to the announce parameters, and made the comment of the new `http-protocol` test say the same and name the scrape exception. The `numwant` row of the crate docs was already limited to `numwant`. The reply I posted on the F13 thread said "every parameter"; the reply on this thread corrects it.
- Current-tree verification: `grep -n "get_param_vec" packages/http-protocol/src/v1/requests/*.rs` finds only the scrape use; `git grep -n "every param"` finds nothing in the crates or the spec; `cargo test -p torrust-tracker-http-protocol numwant` passes.
- Resolution reference: docs(http-protocol): limit the repeated-param comment to the announce params (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4889995155

### F16 - The numwant row says later values are ignored whatever they hold

- PR number: 3223
- Source review ID: 6302288226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4890540905
- Concern: the `numwant` row of the crate docs says later values of a repeated parameter are ignored whatever they hold, but `Query::from_str` refuses a malformed later pair before the value is read.
- Solution: valid. `Query::from_str` splits each pair on `=` and refuses one that does not give exactly two parts, so `numwant=1&numwant=a=b` and a later bare `numwant` are refused. Reworded the row (later values are not read as numbers, but the query must be well formed) and added a test with both cases that fails if the parser stops refusing them.
- Current-tree verification: `sed -n 170,175p packages/http-protocol/src/v1/query.rs` shows the two-part check; `cargo test -p torrust-tracker-http-protocol numwant` passes (17 tests, the two new cases among them).
- Resolution reference: fix(http-protocol): document and pin that a repeated numwant query must stay well formed (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4891393388

### F17 - The description lost text and contradicts itself

- PR number: 3223
- Source review ID: 6302956243
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#pullrequestreview-6302956243
- Concern: the pull request description lost text where two paragraphs were joined (`closed/`.xes the `num_want`), and its last paragraph said a later pull request closes the issue while its first line closes it on merge.
- Solution: valid, my own defect: I computed the paragraph offsets before replacing `Related to` with `Closes`, so the cut was four characters off. Rewrote the description with the paragraphs separate and the last paragraph saying that this pull request closes the issue and a close-up pull request only moves the spec. The fix is outside the repository tree, so the resolution reference is the PR conversation comment that states it.
- Current-tree verification: the description read back through the API starts with `Closes #3173`, has no `xes the`, and the paragraph on the close-up pull request no longer says it closes the issue.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3223#issuecomment-7628989834
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#issuecomment-7628989834

### F18 - The V3 conclusion claims more than the real-socket tests hold

- PR number: 3223
- Source review ID: 6302956243
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4891091298
- Concern: the V3 conclusion says every boundary of the `i32` is tested at the unit, service, real-socket and parity level, but the real-socket tests send only 0, -1, -2 and `i32::MIN`.
- Solution: valid, an over-general statement in my own record (the same kind as F3, F10, F12 and F15). Named the values per level: the unit, service and parity tables cover `i32::MIN`, -2, -1, 0 and `i32::MAX`; the real-socket tests send 0, -1, -2 and `i32::MIN`, not `i32::MAX`. I did not add a socket test for `i32::MAX`: the byte parsing of every `i32` is pinned in `udp-protocol`, and the conversion is covered by the tables.
- Current-tree verification: `grep -n "every boundary" -r docs/issues/open/3173-num-want-parity` finds nothing; `packages/udp-server/tests/server/contract.rs` sends 0, -1, -2 and `i32::MIN`.
- Resolution reference: fix(http-protocol): document and pin that a repeated numwant query must stay well formed (#3173)
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4891393819

### F19 - The decision record names a private session as its source

- PR number: 3223
- Source review ID: 6302956243
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4891091313
- Concern: the spec's progress log says the M3 decision was given in chat in the implementation session, which no later reader can open; the maintainer's ACK on this head does not state it.
- Solution: correct as a description, and no change of mine can supply a forge source: the decision was given in the session chat and nothing the maintainer wrote on the forge states it. I will not cite a comment that does not exist. The entry already says plainly that the source is the chat; the maintainer can confirm the decision in a comment on this pull request or on the issue, and a later commit would then cite its URL. Left the entry as written.
- Current-tree verification: `sed -n 421p docs/issues/open/3173-num-want-parity/ISSUE.md` shows the entry and its stated source; no maintainer comment on the pull request or the issue states the decision.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4891394181
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#discussion_r4891394181

### F20 - One commit carries two independent fixes under a fix subject

- PR number: 3223
- Source review ID: 6303976802
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3223#pullrequestreview-6303976802
- Concern: the commit `fix(http-protocol): document and pin that a repeated numwant query must stay well formed (#3173)` carries two independent changes, the `numwant` row with its test and the V3 conclusion wording, under a `fix(http-protocol)` subject although no product bug is fixed and the evidence edit is not named; `commit-changes` asks for one logical change per commit, typed for what it is.
- Solution: valid, and no change to the branch: the finding says the history stays as it is and the point is for later commits, and the repository's rule is to keep intermediate commits and never rewrite history. The follow-up for later commits is recorded in the implementation retrospective (`docs/issues/closed/3173-num-want-parity/implementation-retrospective.md`, Improvements for Future Work, item 5). The review was submitted before the merge and not processed when it merged; the maintainer approved recording it after the merge (see Ownership).
- Current-tree verification: `git show --stat` of the commit lists `packages/axum-http-server/src/lib.rs`, `packages/http-protocol/src/v1/requests/announce.rs` and the evidence file, which confirms the mix; the retrospective names the improvement.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3223#issuecomment-7695643493
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3223#issuecomment-7695643493

## Processing Log

- 2026-12-11 13:30 UTC - Review 6299486034 arrived (CodeRabbit, two inline threads); started this audit.
- 2026-12-11 13:36 UTC - F1 and F2 checked against the current tree, fixed in two commits, validated by the pre-commit gate.
- 2026-12-11 13:37 UTC - The two fix commits were pushed in one push (the audit commit followed, after a markdown lint fix of this file).
- 2026-12-11 13:39 UTC - Replied on both threads (13:39:31 and 13:39:33 UTC), resolved both, and ran `validate-audit-record.py`: `failures: 0`. A fresh GraphQL fetch shows both threads resolved and none unresolved.
- 2026-12-11 14:18 UTC - Review 6300210257 arrived (da2ce7, approving, seven inline findings F3 to F9).
- 2026-12-11 14:29 UTC - F3 to F9 checked against the current tree; each fixed in its own commit; the description of the pull request edited for F5. Audit rows added before the push; replies follow the push.
- 2026-12-11 14:32 UTC - The round-2 commits were pushed in one push; replied on the seven threads (14:32:57 to 14:33:10 UTC), resolved all seven, ran `validate-audit-record.py` (`failures: 0`, 9 rows). A fresh GraphQL fetch shows every thread resolved and none unresolved. The head moved, so the maintainer's earlier `ACK` no longer names the head and needs renewing.
- 2026-12-11 15:01 UTC - Review 6300959668 arrived (da2ce7, approving, two nits F10 and F11).
- 2026-12-11 15:04 UTC - F10 and F11 checked against the current tree and fixed in two commits; audit rows added before the push; replies follow the push.
- 2026-12-11 15:08 UTC - The round-3 commits were pushed in one push; replied on both threads, resolved both, ran `validate-audit-record.py` (`failures: 0`, 11 rows). A fresh GraphQL fetch shows every thread resolved. The head moved again, so any earlier `ACK` no longer names it.
- 2026-12-11 15:17 UTC - Review 6301219447 arrived (CodeRabbit, three inline findings F12 to F14).
- 2026-12-11 15:22 UTC - F12 to F14 checked against the current tree and fixed in four commits; audit rows added before the push; replies follow the push.
- 2026-12-11 15:25 UTC - The round-4 commits were pushed in one push (head moved to the audit commit); replied on the three threads (15:25:36 to 15:25:41 UTC). A GraphQL fetch before resolving showed the three threads already resolved by the reviewer (`viewerCanResolve` false), so no resolve call was made. `validate-audit-record.py` ran after this entry was written.
- 2026-12-11 15:33 UTC - Review 6301506622 arrived (CodeRabbit, one inline finding F15).
- 2026-12-11 15:36 UTC - F15 checked against the current tree and fixed in one commit; the F13 entry corrected; audit row added before the push.
- 2026-12-11 15:40 UTC - The round-5 commits were pushed in one push; replied on the thread (15:39:54 UTC) and resolved it; `validate-audit-record.py` reports `failures: 0` (15 rows). A fresh GraphQL fetch shows every thread resolved.
- 2026-12-11 17:06 UTC - Review 6302956243 arrived (da2ce7; the inline comments of review 6302288226 had no reply).
- 2026-12-11 17:25 UTC - Round 6 started at the maintainer's word after the five-round stop: F16 to F19 checked against the current tree; F16, F18 fixed in one commit, F17 (description) repaired, F19 declined with a reason; audit rows added before the push.
- 2026-12-11 17:31 UTC - The round-6 commits were pushed in one push; replied on the three threads and with one PR comment (the description fix); the threads are resolved after `validate-audit-record.py` reported `failures: 0`.
- 2026-12-11 18:13 UTC - Review 6303976802 arrived (da2ce7, APPROVED on head `ffb9b117a`, one Nit, F20), before the merge; not processed when the pull request merged on 2026-12-11 at 21:12 UTC.
- 2026-12-14 10:27 UTC - Close-up after the merge: F20 recorded as `NO_ACTION` after read-only triage, under the maintainer's approval recorded in Ownership; the reply on the merged pull request and its URL follow.
- 2026-12-14 10:33 UTC - Replied on the merged pull request 3223 with the `NO_ACTION` disposition (review 6303976802 has no thread, so F20 stays `NON_RESOLVABLE`); `validate-audit-record.py` reports `failures: 0`.

Append entries only. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
