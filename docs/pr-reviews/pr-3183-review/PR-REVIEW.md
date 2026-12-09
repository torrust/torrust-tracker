---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3183 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3183.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

One row for each independent concern, from the inline comments of CodeRabbit reviews 6266429300 (round 1, F1 to F5 and F8) 6266795162 (round 2, F6 and F7) 6267147380 (round 4, F9) and 6267461596 (round 5, F10).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3183-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3183-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3183-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3183-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3183-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3183-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3183-f7 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3183-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3183-f9 | coderabbitai[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3183-f10 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The F3 mutation check cannot run before T4

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343462
- Concern: T2 records the red run before T4 adds the `peers6` decoding, so the red-proof step "remove the `peers6` decoding" has nothing to remove at T2; the new Q1 constructors cannot compile against the old API either.
- Solution: The red proof is now in two parts. Before the fix (T2): only the one test the old API can express (IPv4 and IPv6 entries through the existing `DeserializedCompactParsed::from`, both peers expected). After the fix (T6): two mutate-then-restore runs (remove the `peers6` decoding; remove the remainder check). T2, T4, T6, the commit points, AC4, step 4 of the Bug-Fix Process and the evidence file say the same.
- Current-tree verification: Read the Regression Test Strategy, the Implementation Plan rows T2, T4 and T6, AC4 and Bug-Fix Process step 4 in `docs/issues/drafts/compact-peer-decoding/ISSUE.md` on the current tree: the pre-fix run names only the `From` test and the mutations are in T6.
- Resolution reference: docs(issues): split the red proof of the compact peer decoding spec into pre-fix and mutation runs
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861547718

### F2 - T3 still allowed a fallible `new_from_bytes`

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343475
- Concern: T3 permitted making `new_from_bytes` fallible, but Q1 and AC1 require removing it.
- Solution: T3 now says the two fixed-size-array constructors are added and `new_from_bytes` is removed (Q1).
- Current-tree verification: `grep -n "made fallible" docs/issues/drafts/compact-peer-decoding/ISSUE.md` prints nothing on the current tree; row T3 names `from_ipv4_bytes`, `from_ipv6_bytes` and the removal.
- Resolution reference: docs(issues): make task T3 of the compact peer decoding spec remove new_from_bytes
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861548127

### F3 - The server test command named a package that does not exist

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343492
- Concern: The verification plan ran `cargo test -p torrust-axum-http-server`; the package is `torrust-tracker-axum-http-server`.
- Solution: The command now uses `torrust-tracker-axum-http-server`.
- Current-tree verification: `grep -n "^name" packages/axum-http-server/Cargo.toml` prints `name = "torrust-tracker-axum-http-server"`; the Automatic Checks list on the current tree uses that name.
- Resolution reference: docs(issues): name the axum-http-server package correctly in the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861548581

### F4 - M2 expected one input to return the IPv6 peer and report the partial entry

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343528
- Concern: The V1 input has 3 stray bytes in `peers`, which Q4 rejects, so one input cannot both return the IPv6 peer and report the partial entry.
- Solution: M2 now runs the adapted test with two inputs: valid IPv4 and IPv6 entries (both peers returned), and the V1 input (the typed error that names `peers`, its length and the entry size).
- Current-tree verification: Read row M2 of the Manual Verification Scenarios on the current tree: it lists the two inputs and one expected result for each.
- Resolution reference: docs(issues): split the M2 recheck of the compact peer decoding spec into two inputs
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861549017

### F5 - The M3 command did not select the console package

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343551
- Concern: `cargo run --bin tracker_client` at the repository root does not find the binary, because `console/tracker-client` is not a default member.
- Solution: The M3 command now passes `-p torrust-tracker-client`.
- Current-tree verification: Ran `cargo run -q --bin tracker_client -- --help` at the repository root: it failed with "no bin target named tracker_client in default-run packages". Ran `cargo run -q -p torrust-tracker-client --bin tracker_client -- http announce --help`: it printed the usage, including the `--compact` option with possible values 0 and 1. Row M3 on the current tree has the `-p` form.
- Resolution reference: docs(issues): select the console package in the M3 command of the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861549478

### F6 - Removing `new_from_bytes` in T3 left its caller unresolved until T4

- PR number: 3183
- Source review ID: 6266795162
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861652980
- Concern: `deserialization.rs` calls `CompactPeer::new_from_bytes`; removing the constructor in T3 leaves that call unresolved until T4, so the T3 commit cannot compile.
- Solution: T3 now also moves the one caller in `deserialization.rs` to `from_ipv4_bytes`, so the workspace compiles at the T3 commit; the T3 commit point names the caller.
- Current-tree verification: `grep -rn "new_from_bytes" --include=*.rs packages console src` finds the definition in `encoding.rs` and one call, at `packages/http-protocol/src/v1/responses/announce/deserialization.rs:84`. Row T3 and its commit point on the current tree name that caller.
- Resolution reference: docs(issues): move the new_from_bytes caller in task T3 of the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861750960

### F7 - M3 could pass with an empty `peers` list

- PR number: 3183
- Source review ID: 6266795162
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861652991
- Concern: If both announces use the CLI default port 17548, the tracker excludes the requester address and M3 can return an empty `peers` list without checking any decoded address.
- Solution: M3 now announces the first peer with `--port 8081`, makes the compact announce with the default port, requires the first peer (an address ending in `:8081`) in `peers`, and says an empty list is a failed scenario.
- Current-tree verification: Read `with_default_values` in `packages/http-protocol/src/v1/requests/announce.rs`: the default port is 17548. Read `get_peers_peers_excluding` in `packages/swarm-coordination-registry/src/swarm/registry.rs`: it excludes by the peer address. Row M3 on the current tree has the two ports and the required address.
- Resolution reference: docs(issues): require a distinct peer in the M3 scenario of the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861751446

### F8 - The M3 command refuses to run in a terminal

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343551
- Concern: The same comment as F5 has a second assertion: when stdout is a terminal, `tracker_client` refuses to run, so the M3 command as written produces no JSON; stdout must be redirected to a file. CodeRabbit repeated it in its follow-up comment 4861675465 (review 6266822191) after the F5 reply.
- Solution: Both M3 commands now redirect stdout to a file under `.tmp/`, the row says why, and it asks for the JSON results to be copied into the evidence file.
- Current-tree verification: Read `console/tracker-client/src/console/clients/unified/app.rs`: `run` checks `output::stdout_is_terminal()` and refuses to run. Row M3 on the current tree redirects stdout in both commands.
- Resolution reference: docs(issues): redirect stdout in the M3 commands of the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861917494

### F9 - M3 redirects into a folder it does not create

- PR number: 3183
- Source review ID: 6266429300
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4861343551
- Concern: Raised in CodeRabbit's reply 4861935821 (review 6267147380) in this thread: `.tmp/` is not tracked and M3 does not create it; if the folder is absent, the shell redirection fails before `cargo run` starts.
- Solution: M3 now starts with `mkdir -p .tmp` and says the folder is git-ignored and may not exist.
- Current-tree verification: `git ls-files -- .tmp` prints nothing, so the folder is not tracked. Row M3 on the current tree has `mkdir -p .tmp` before the two commands.
- Resolution reference: docs(issues): create the output folder in the M3 scenario of the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4862022261

### F10 - The spec did not say how the T2 red test is handled before T4

- PR number: 3183
- Source review ID: 6267461596
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4862187044
- Concern: T2 committed a test that expects the IPv6 peer, T3 does not decode `peers6`, so the test still fails at the T3 commit; the spec did not state the test state of each commit.
- Solution: The failing test is no longer committed in T2: T2 commits only the red evidence (the test code and its failing output in V2), and the test enters the tree in T4, where it passes. The Commit Points table states the test state of T2, T3 and T4, and a sentence under it says that no commit contains a failing or ignored test.
- Current-tree verification: Read rows T2 and T4 of the Implementation Plan, rows T2 to T4 of the Commit Points table, the sentence under that table and the first bullet of the red proof in the Regression Test Strategy on the current tree: they agree.
- Resolution reference: docs(issues): state the test state of each commit point in the compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3183#discussion_r4862271644

## Processing Log

- 2026-12-09 18:16 UTC - Started audit, before the first reply. Round 1: CodeRabbit review 6266429300 with five inline findings (F1 to F5), all verified against the current tree and fixed in five commits.
- 2026-12-09 18:16 UTC - Review 6247663409 by `claude[bot]` only says that automated review is disabled for fork pull requests; it is not from a listed reviewer account and carries no finding. CodeRabbit comment 7528176313 is a rate-limit notice and carries no finding.
- 2026-12-09 18:26 UTC - Round 1: the five fix commits and the audit were pushed, F1 to F5 were replied to (reply URLs recorded), the validation script reported 5 rows and 0 failures, and the five threads were resolved; a GraphQL refresh shows 5 threads, all resolved.
- 2026-12-09 18:38 UTC - Round 2: CodeRabbit review 6266795162 with two inline findings (F6 and F7), both verified against the current tree and fixed in two commits.
- 2026-12-09 18:42 UTC - Round 2: the two fix commits and the audit were pushed, F6 and F7 were replied to (reply URLs recorded), the validation script reported 7 rows and 0 failures, and the two threads were resolved; a GraphQL refresh shows 7 threads, all resolved.
- 2026-12-09 18:49 UTC - Round 3, correction: the F5 comment (4861343551) had a second assertion, that the M3 command needs stdout redirected, which round 1 missed because only the start of the comment body was read. CodeRabbit repeated it in comment 4861675465 at 18:36 UTC, and the poller was restarted with a later `--since`, so that comment was not seen until a manual listing of all reviews. It is recorded as F8 and fixed in one commit. The thread had been resolved in round 1 before this assertion was addressed.
- 2026-12-09 18:53 UTC - Round 3: the F8 fix commit and the audit were pushed and F8 was replied to (reply URL recorded). Its thread is the F5 thread, which a GraphQL refresh shows resolved; all 7 threads are resolved. All seven CodeRabbit comment bodies were read in full for other missed assertions: none found.
- 2026-12-09 18:57 UTC - Round 4: CodeRabbit comment 4861935821 (review 6267147380), a reply in the F5 thread, confirms F5 and F8 and adds one finding (F9), verified and fixed in one commit. GitHub shows the thread resolved; the comment carries no severity, so it is inferred.
- 2026-12-09 19:01 UTC - Round 4: the F9 fix commit and the audit were pushed and F9 was replied to (reply URL recorded); a GraphQL refresh shows 7 threads, all resolved.
- 2026-12-09 19:04 UTC - Correction: the validation script failed on F9 after the previous entry was pushed ("reply r4862022261 is on thread 4861343551, not 4861935821"), because the F9 row named the reply comment as its source. Its Source URL and Source review ID now name the first comment of the thread and its review; the Concern names the reply that raised it. The script then reported 9 rows and 0 failures.
- 2026-12-09 19:17 UTC - Round 5: CodeRabbit review 6267461596 with one inline finding (F10), verified and fixed in one commit. The comment body was read in full: one assertion.
- 2026-12-09 19:21 UTC - Round 5: the F10 fix commit and the audit were pushed, F10 was replied to (reply URL recorded), the validation script reported 10 rows and 0 failures, and the thread was resolved; a GraphQL refresh shows 8 threads, all resolved. This is the fifth round of fixes; a further round waits for the maintainer.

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
