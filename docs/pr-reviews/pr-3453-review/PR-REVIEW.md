---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3453 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3453.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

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
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3453-f1 | coderabbitai[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3453-f2 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3453-f3 | coderabbitai[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3453-f4 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3453-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3453-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3453-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3453-f8 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3453-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3453-f10 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3453-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3453-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3453-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3453-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3453-f15 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3453-f16 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3453-f17 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The related artifacts name a file that the issue deletes

- PR number: 3453
- Source review ID: 6564296745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101322253
- Concern: task T3 deletes `packages/configuration/src/v3_0_0/udp_tracker_server.rs`, but the frontmatter of the spec lists it under `semantic-links.related-artifacts`, so the staged frontmatter check would fail on the next commit of the spec after the deletion.
- Solution: valid. The entry is removed now, so no later commit of the spec depends on the file; `udp_tracker.rs`, where the option moves, stays in the list. The reviewer also asked to add the removal to the T3 row: that is not needed, because nothing is left to remove at T3.
- Current-tree verification: in lines 1 to 30 of `docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md`, `grep -c "udp_tracker_server.rs$"` prints `0`.
- Resolution reference: docs(issues): [#3450] drop the file that the issue deletes from the related artifacts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101401504

### F2 - Task T8 leaves the control row of the EPIC with the removed setting

- PR number: 3453
- Source review ID: 6564296745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101322265
- Concern: T8 updates only the A10 sub-issue row of EPIC #2411, but the `Configuration` cell of its control row "UDP connection-ID validation" names `udp_tracker_server.connection_id_validation`, which points to a removed section after the move.
- Solution: valid. The "In Scope" list, task T8 and AC9 now also cover that control row.
- Current-tree verification: `grep -c "UDP connection-ID validation" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `4`: the scope item, T8, AC9 and the progress-log entry of the round. `grep -c "udp_tracker_server.connection_id_validation" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1`, the cell that T8 updates.
- Resolution reference: docs(issues): [#3450] update the control row of EPIC 2411 in the EPIC task
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101401804

### F3 - The two-listener test checks the error counter but not the missing reply

- PR number: 3453
- Source review ID: 6564296745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6564296745
- Concern: the test plan said that, if `strict` means "no reply", the test waits for the error counter of the `strict` listener. The counter shows that an error was recorded, not that no reply was sent, so a regression that restores the reply could pass.
- Solution: valid. The test plan now says that the test first waits for the error counter and then asserts that the socket receives no datagram within a bounded interval. The finding is in the review body and has no thread, so the reply is a comment on the pull request.
- Current-tree verification: `grep -c "datagram within a bounded interval" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`; in `packages/udp-server/src/handlers/error.rs`, `handle_error` calls `trigger_udp_error_event` before it returns the `ErrorResponse`.
- Resolution reference: docs(issues): [#3450] assert that the strict listener sends no reply in the two-listener test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8230117108

### F4 - A `disabled` listener affects the swarm that `strict` listeners serve

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813952
- Concern: the spec said that nothing the option controls is shared between listeners. Without the check a listener takes the source address of the datagram as the peer address, and all listeners use one tracker core, so a sender with a forged address can put a third party into the swarm that the `strict` UDP listeners and the HTTP listeners serve. The risk named only the replies, and the field documentation, which allows `disabled` only where all listeners are isolated, cannot move unchanged.
- Solution: valid. The background says "no service that it controls is shared" and has a new part "What a `disabled` listener still shares", which names the swarm effect and states the field documentation after the move. The rule for the ADR has an item "The effect on shared data", and the risk names the swarm.
- Current-tree verification: in `packages/udp-core/src/services/announce.rs`, `handle_announce` calls `authenticate` only `if validate_cookie` and builds the peer from `client_socket_addr.ip()`; `src/container.rs` builds one `TrackerCoreContainer`. `grep -c "What a .disabled. listener still shares" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `5`.
- Resolution reference: docs(issues): [#3450] name the swarm that a disabled listener still shares
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108051938

### F5 - The verdict for the drain budgets disagrees with an accepted ADR

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813958
- Concern: the verdict table said that `http_drain_in_secs` and `udp_request_drain_in_secs` could be per instance. ADR `20261027145429` rejects per-service drain budgets, the spec did not name that ADR, and `http_drain_in_secs` is one value for three services.
- Solution: valid. The row has the verdict `Global` and follows that ADR; the new ADR names it and does not change its decision; the ADR is a related ADR, a related artifact and a reference; the out-of-scope item no longer speaks of moving the budgets. The progress log marks the changed verdict as the author's proposal, not yet confirmed by the maintainer.
- Current-tree verification: `grep -c "Per-service budgets" docs/adrs/20261027145429_place_process_wide_settings_in_the_application_configuration_section.md` prints `1`; `grep -c "Could be per instance" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `0`; `grep -c 20261027145429 docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `7`.
- Resolution reference: docs(issues): [#3450] follow the ADR that rejects per-service drain budgets
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108052140

### F6 - The scope names a benchmark that needs no change and misses an example that does

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813964
- Concern: the benchmark of `packages/udp-server` builds no `UdpTrackerServer`. The example `udp_only_public_tracker.rs` builds a `UdpTracker` with every field, so the new field breaks its build, and neither the scope item nor T4 covered it. The production-style example has the same literal and passes a fixed `Strict`.
- Solution: valid. The scope and T4 name both examples, the `UdpTracker` literals and the fixed `Strict`, and say that the benchmark needs no change. The scope also names the other readers of the struct, which read only the keys that #3295 removes.
- Current-tree verification: `grep -c UdpTrackerServer packages/udp-server/benches/udp_tracker_server_benchmark.rs` prints `0`; `grep -n "UdpTracker {" packages/udp-server/examples/*.rs` finds one literal in each of the two examples, and neither has `..UdpTracker::default()`.
- Resolution reference: docs(issues): [#3450] name the examples that the new field breaks and drop the benchmark
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108052392

### F7 - The architecture document has a placement rule that the new ADR changes

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813969
- Concern: no file in `docs/architecture/` says that the option is global, so T7 would find nothing to change there. `tracker-instance-architecture.md` has a "Configuration Placement Rule" that is narrower than the new rule, and ADR `20261027145429` links to it, so the repository would have two rules.
- Solution: valid. A new part, "The placement rule that already exists", names the section and says how the ADR relates the two rules; T2, T7 and AC1 name the section, and T7 rewrites it. The relation is the author's proposal; the progress log says that the maintainer has not confirmed it.
- Current-tree verification: `grep -rc connection_id_validation docs/architecture` prints `0` for every file; `grep -c "Configuration Placement Rule" docs/architecture/tracker-instance-architecture.md` prints `1`; `grep -c "Configuration Placement Rule" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `6`.
- Resolution reference: docs(issues): [#3450] relate the new rule to the configuration placement rule of the architecture document
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108052598

### F8 - The commit of T3 and T4 leaves every default file rejected

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813979
- Concern: all seven default files have an active `[udp_tracker_server]` section, which the schema rejects after T3. Tests in `src/bootstrap/config.rs` load these files, so they would fail in the commit of T3 and T4 and pass only after T6. The pre-commit script does not run them.
- Solution: valid. T3, T4 and T6 are one commit, in the strategy, the T6 row and the commit points, after `cargo test --workspace`.
- Current-tree verification: `grep -c "^\[udp_tracker_server\]" share/default/config/*.toml` prints `1` for each of the seven files; `grep -c "T3, T4, T6" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#3450] put the default files into the commit of the schema change
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108052795

### F9 - Three default files have no active `[[udp_trackers]]` table

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813983
- Concern: in three container default files the `[[udp_trackers]]` table is commented out, while the key is active today in `[udp_tracker_server]`. Read literally, AC6, the scope item and T6 asked to switch on a UDP listener there, and an active key below the commented table would be rejected.
- Solution: valid. The scope item, T6 and AC6 say that these three files get the key as a commented line inside the commented table and that the other four get it in each active table.
- Current-tree verification: `grep -c "^#\[\[udp_trackers\]\]" share/default/config/tracker.container.{sqlite3,mysql,postgresql}.toml` prints `1` for each; `grep -c "commented line" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `3`.
- Resolution reference: docs(issues): [#3450] say where the key goes in the default files without an active UDP table
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108053017

### F10 - AC8 cannot pass while the `udp-core` copy of the enum stays untouched

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813992
- Concern: the documentation of the `udp-core` copy of the enum links the configuration enum by a path that T3 deletes, while the spec kept the copy out of scope, so AC8 could not pass and the link would break. Finding 09 of the open issue #3286 also cites the deleted file.
- Solution: valid. The documentation link is in scope and in T3, and the out-of-scope item excepts it. Finding 09 is in scope and in T7. The automatic checks have the `cargo doc` command of the `testing` workflow; the first commit named two packages, and the progress-log commit of the round corrected it.
- Current-tree verification: `grep -c "v3_0_0::udp_tracker_server::ConnectionIdValidationPolicy" packages/udp-core/src/lib.rs` prints `1`; `grep -c "udp_tracker_server.rs:25-39" docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md` prints `1`; `grep -c "cargo doc --no-deps --lib --workspace --all-features" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#3450] put the udp-core documentation link and finding 09 of 3286 in scope
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108053272

### F11 - The operator guide does not say today that a `disabled` listener must be isolated

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5107813997
- Concern: the risk said that the start-up warning and the operator guide keep saying that such a listener must be isolated. Section 5 of the operator guide does not say it, and the plan named the guide only for its link.
- Solution: valid. The scope and T7 add the isolation sentence to section 5 of the guide, and the risk says what is true today.
- Current-tree verification: `sed -n 151,156p docs/security/operator-guide.md` has no word `isolated`; `grep -c "keep saying" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `0`; `grep -c "isolation sentence" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `4`.
- Resolution reference: docs(issues): [#3450] add the isolation sentence of the operator guide to T7
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108053481

### F12 - The "Negative" consequence of the shared-services ADR repeats the replaced rule

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6572511147
- Concern: the first "Negative" bullet of the shared-services ADR says that per-listener policies that interact with shared services must be global. It is outside the part that D6 names as replaced.
- Solution: valid. D6, T2 and AC2 name both replaced parts.
- Current-tree verification: `sed -n 137,138p docs/adrs/20260727180000_shared_services_across_tracker_instances.md` is that bullet; `grep -c "first .Negative. consequence" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`.
- Resolution reference: docs(issues): [#3450] name the Negative consequence of the shared-services ADR as a replaced part
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8250714076

### F13 - `docs/logging.md` needs no change

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6572511147
- Concern: `docs/logging.md` names the option, not the section or its file, so nothing there changes, but the scope listed it.
- Solution: valid. The scope and T7 no longer list it, and the scope says why.
- Current-tree verification: `grep -cw udp_tracker_server docs/logging.md` prints `0`; `grep -c "docs/logging.md" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`: the scope item that excludes it and the progress-log entry.
- Resolution reference: docs(issues): [#3450] drop docs/logging.md from the documentation to update
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8250714076

### F14 - A risk is titled "breaking change" and says it is not one

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6572511147
- Concern: the bold title of a risk said "A second breaking change", and the next lines said that it is an addition, not a break.
- Solution: valid. The title is "The section may come back (D2)".
- Current-tree verification: `grep -c "second breaking change" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `0`.
- Resolution reference: docs(issues): [#3450] stop calling the return of the section a breaking change
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8250714076

### F15 - The references say that no related pull request exists

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6572511147
- Concern: the references said "Related PRs: none yet", while the progress log names PR #3453.
- Solution: valid. The references name PR #3453.
- Current-tree verification: `grep -c "Related PRs: #3453" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#3450] name PR 3453 in the references
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8250714076

### F16 - The reason of the `[core]` verdict does not cover every key

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6572511147
- Concern: one swarm, one whitelist and one set of keys do not explain why `database`, `tracker_usage_statistics` and `inactive_peer_cleanup_interval` are global.
- Solution: valid. The reason is that every key configures the tracker core, which is built once for the process.
- Current-tree verification: `grep -c "which is built once for the process" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#3450] give a reason that covers every key of the core section
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8250714076

### F17 - An environment override can still replace the whole list

- PR number: 3453
- Source review ID: 6572511147
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6572511147
- Concern: D4 and AC7 said that the environment override is lost. An override may still replace the whole list of listeners; the reviewer had not verified a list with tables.
- Solution: valid. D4, the rule for the ADR, AC7 and the risk say that only the override of the option alone is lost, and the configuration tests get a test for the override of the whole list.
- Current-tree verification: a temporary test in `packages/configuration/src/v3_0_0/mod.rs`, not committed, loaded `TORRUST_TRACKER_CONFIG_OVERRIDE_UDP_TRACKERS` with an inline list of one table over a file with two listeners; `cargo test -p torrust-tracker-configuration` for that test reported `1 passed`. `grep -c "TORRUST_TRACKER_CONFIG_OVERRIDE_UDP_TRACKERS" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`.
- Resolution reference: docs(issues): [#3450] say that an environment override can still replace the whole list
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8250714076

## Processing Log

- 2026-12-30 18:10 UTC - Started audit. Review 6564296745 by `coderabbitai[bot]` holds two inline findings, F1 and F2, and one in its body, F3. The summary comment 8229835722 of `greptile-apps[bot]` says that it found no actionable issue, and the CodeRabbit comment 8229792956 is a summary with no request, so neither has a row. Review 6564258577 by `claude[bot]` was not processed; the maintainer was told of it. The three fixes were pushed, F1 and F2 were answered on their threads and F3 in a comment on the pull request, before this entry was written. The thread of F1 was already resolved when it was read after the reply; the thread of F2 was resolved by the author. A refresh of the threads shows none unresolved.
- 2026-12-31 09:57 UTC - Review 6572511147 by `da2ce7` (approval with findings, at the head of round 1, the commit "docs(pr-reviews): [#3450] record the review findings F1 to F3 of PR 3453") holds eight inline findings, F4 to F11, and six in its body, F12 to F17: four nits and two suggestions. All were valid against the current tree. The fifteen commits of the round (one for each finding, and one for the progress log of the specification) were pushed in one push; then F4 to F11 were answered on their threads and F12 to F17 in the comment 8250714076 on the pull request, and the eight threads were resolved by the author, all before this entry was written. A refresh of the threads shows none unresolved. The push made two `ACK` comments on that head stale, of `da2ce7` and of `josecelano`; the report of this round to the maintainer says so. Correction of the entry of 2026-12-30 18:10 UTC: it says that the author resolved the thread of F2; GitHub shows `coderabbitai[bot]` as `resolvedBy` for the threads of F1 and F2.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.
