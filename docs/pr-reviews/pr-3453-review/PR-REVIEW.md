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
| F18 | review-finding:pr-3453-f18 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3453-f19 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3453-f20 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3453-f21 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3453-f22 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3453-f23 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3453-f24 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F25 | review-finding:pr-3453-f25 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F26 | review-finding:pr-3453-f26 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F27 | review-finding:pr-3453-f27 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F28 | review-finding:pr-3453-f28 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3453-f29 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3453-f30 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3453-f31 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3453-f32 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3453-f33 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F34 | review-finding:pr-3453-f34 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

A count in a `Current-tree verification` field is the count at the commit that added its row. A later
commit, for example an entry of the progress log that repeats a phrase, can change it.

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
- Current-tree verification: `sed -n 151,156p docs/security/operator-guide.md` has no word `isolated`; `grep -c "keep saying" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `0`; `grep -c "isolation sentence" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` printed `4` when this row was written, and prints `5` since the progress-log entry of round 3 has the phrase.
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

### F18 - The audit record lacks the rows of the latest review round

- PR number: 3453
- Source review ID: 6572830792
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108075783
- Concern: the record listed only the first review round, while the progress log of the specification named review 6572511147 with eight inline findings and six in its body. None had a row or a detail entry.
- Solution: valid when it was posted, at 2026-12-31T09:59:40Z: the head then had the fixes of that review and not yet their audit rows, because the record is committed after the replies and the thread resolutions. The next push added F4 to F17. The thread was resolved by its author before the reply; the reply was posted in round 3, after F22 reported that it was missing.
- Current-tree verification: `grep -c "^| F[0-9]" docs/pr-reviews/pr-3453-review/PR-REVIEW.md` printed `17` at the commit that the resolution reference names: the rows F1 to F17.
- Resolution reference: docs(pr-reviews): [#3450] record the review findings F4 to F17 of PR 3453
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108477929

### F19 - D4 and D6 gained text under a sentence that dates the maintainer's answers

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108378288
- Concern: the sentence above the decision table says that the maintainer gave the answers on 2026-12-30. D6 had gained a second replaced part and D4 a fact about the whole list, both from a review of 2026-12-31, and the progress log marked only two other changes as not confirmed. A reader would take the longer rows for the answers.
- Solution: valid. D4 and D6 have the wording of the answers again. A part "Additions after the answers" below the table has the fact for D4, the consequence for D6 and the two proposals for D5, with their date and source. The description of the pull request lists them as additions from the reviews, not as decisions.
- Current-tree verification: `grep -c "which names its part" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`; `grep -c "^| D4 .*| Lost, and recorded" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`; `grep -c "Additions after the answers" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`, the heading and the progress-log entry.
- Resolution reference: docs(issues): [#3450] keep D4 and D6 as the maintainer answered them and date the additions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108478256

### F20 - Two bullets of the placement rule can give opposite answers

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108378292
- Concern: one bullet made a setting global when it governs authorization, security state or a service built once, and another made it local when it decides how one listener admits its requests. `core.listed`, `core.private` and the invalid-connection-ID limit do both, and nothing said which bullet wins. Reverse-proxy trust is not an exact precedent; `use_ip_from_query_string` is.
- Solution: valid. Rule 2 decides: the settings of a shared service or of shared state are global, and whether one listener uses the service or applies a check to its own requests is a listener setting, with the ban service as the example. The precedent is `use_ip_from_query_string`; the text says why reverse-proxy trust is not the same case, and T7 adds a row for the precedent.
- Current-tree verification: `grep -c spoof packages/configuration/src/v3_0_0/http_tracker.rs` prints `1`, in the documentation of `use_ip_from_query_string`; `grep -c use_ip_from_query_string docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `3`.
- Resolution reference: docs(issues): [#3450] let rule 2 decide between the two bullets of the placement rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108478547

### F21 - The single commit leaves two links to the file that it deletes

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108378299
- Concern: the operator guide links `udp_tracker_server.rs`, and the module documentation of the configuration package links `udp_tracker_server::UdpTrackerServer` and shows the section in its example. The plan repaired both in T7, a later commit, so `linter all` and the documentation build would fail at the commit of T3, T4 and T6.
- Solution: valid. The strategy, T3 and the commit points put both links and the example into that commit, after `cargo test --workspace` and `linter all`. T7 keeps the isolation sentence of the guide.
- Current-tree verification: `grep -c code-udp-server docs/security/operator-guide.md` prints `2`, the use and the definition; `grep -c "udp_tracker_server::UdpTrackerServer" packages/configuration/src/v3_0_0/mod.rs` prints `2`; `grep -c "two links to the deleted file" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`.
- Resolution reference: docs(issues): [#3450] repair the two links to the deleted file in the commit that deletes it
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108478797

### F22 - An inline comment has no row in the record and no reply

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108378304
- Concern: the inline comment 5108075783 of `greptile-apps[bot]` had no row in this record and no reply, and its thread was resolved without one.
- Solution: valid. The comment is F18 of this record, with a row and a detail entry, and it has a reply on its thread.
- Current-tree verification: `grep -c "^| F18 " docs/pr-reviews/pr-3453-review/PR-REVIEW.md` prints `1`; the reply is the `Reply URL` of F18.
- Resolution reference: docs(pr-reviews): [#3450] record the review findings F18 to F27 of PR 3453
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108479081

### F23 - A quotation of rule 1 does not have its words

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573195393
- Concern: a sentence had "the value must apply to all instances" in quotation marks, while rule 1 says "must be the same for all instances".
- Solution: valid. The sentence quotes rule 1 with its own words.
- Current-tree verification: `grep -c "must apply to all instances" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `0`; `grep -c "must be the same for all instances" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`.
- Resolution reference: docs(issues): [#3450] quote rule 1 with its own words
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8251960044

### F24 - Not only the start-up warning asks for isolation

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573195393
- Concern: the scope said that only the start-up warning says that a `disabled` listener must be isolated. The documentation of the enum and the migration guide say it too.
- Solution: valid. The scope and the risk name the three places.
- Current-tree verification: `grep -c "must\*\* isolate" packages/configuration/src/v3_0_0/udp_tracker_server.rs` prints `1`; `grep -c "isolated compatibility listeners" packages/configuration/docs/migrate-v2-to-v3.md` prints `1`; `grep -c "documentation of the enum" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `2`.
- Resolution reference: docs(issues): [#3450] name every place that asks today for an isolated listener
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8251960044

### F25 - The list of other readers of the struct is incomplete

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573195393
- Concern: the list of the readers that use the struct only for the keys of #3295 left out `src/app.rs`, `tests/num_want_parity.rs` and tests in `packages/udp-server/src`.
- Solution: valid. The list names them.
- Current-tree verification: `grep -c udp_tracker_server tests/num_want_parity.rs` prints `1`; `grep -c "tests/num_want_parity.rs" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#3450] complete the list of the other readers of the struct
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8251960044

### F26 - The coupling reports of #1669 are not among the exceptions of AC8

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573195393
- Concern: the dated coupling reports of the open issue #1669 name the struct, and AC8 did not except them.
- Solution: valid. `git grep -l` over `docs/issues/open` also finds the lifecycle-log files of #2387 and the specification of #3295. AC8 excepts the dated records of other open issues that show a past state, and names the three.
- Current-tree verification: `grep -c "coupling reports of #1669" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`.
- Resolution reference: docs(issues): [#3450] add the dated records of other open issues to the exceptions of AC8
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8251960044

### F27 - No criterion covers the effect on shared data, the field documentation or the isolation sentence

- PR number: 3453
- Source review ID: 6573195393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573195393
- Concern: T2 and AC1 did not list item 4 of the rule, the effect on shared data, and no criterion covered the new field documentation or the isolation sentence of the operator guide.
- Solution: valid. T2 and AC1 list the effect on shared data, AC3 covers the field documentation, and the new AC10 covers the isolation sentence.
- Current-tree verification: `grep -c "item 4 of the rule" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`; `grep -c AC10 docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `3`: the criterion, its row in the acceptance verification table and the progress-log entry.
- Resolution reference: docs(issues): [#3450] cover the effect on shared data, the field documentation and the isolation sentence with criteria
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8251960044

### F28 - The audit record lacks the rows of the third review round

- PR number: 3453
- Source review ID: 6573356387
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108511477
- Concern: the progress log of the specification named review 6573195393 with nine findings and an inline comment of review 6572830792, while the record ended at F17.
- Solution: valid when it was posted: the head then had the fixes of round 3 and not yet their audit rows, because the record is committed after the replies and the thread resolutions. The rows F18 to F27 were pushed after it. The thread was resolved by its author before the reply.
- Current-tree verification: `git show --stat` of the commit that the resolution reference names shows only this record as changed, and the record has the rows F18 to F27 since that commit.
- Resolution reference: docs(pr-reviews): [#3450] record the review findings F18 to F27 of PR 3453
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108731918

### F29 - The list of additions leaves out two of them and names one review

- PR number: 3453
- Source review ID: 6573547266
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108673508
- Concern: the part "Additions after the answers" read as the complete list, but two other parts of the text are younger than the answers: the condition for `disabled`, which the field documentation gives today for all listeners and the specification gives for one, and item 4 of the rule. The relation of the two placement rules as it stands comes from a later review than the one the part named.
- Solution: valid. The part names the three reviews and has a point for the condition for `disabled`, marked as a weaker condition that needs the maintainer's confirmation, and a point for the fourth part of the rule. The point for the two proposals says which reviews the relation comes from.
- Current-tree verification: in `docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md`, the part names the reviews 6572511147, 6573195393 and 6573547266 and has five points; the field documentation in `packages/configuration/src/v3_0_0/udp_tracker_server.rs` says "all listeners are isolated".
- Resolution reference: docs(issues): [#3450] complete the list of additions and name the three reviews
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108732107

### F30 - The drain budgets are not a case of rule 1

- PR number: 3453
- Source review ID: 6573547266
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108673518
- Concern: the text called the drain budgets a case of rule 1. They are related, not equal: the start-up check is `max(H, U) + L < P`, so rule 1 as written would put `udp_request_drain_in_secs` on the listener, and the new ADR would give a reason that the older ADRs do not give.
- Solution: valid. The two rows are an exception that the older ADRs decided. The new ADR names both ADRs, gives their reasons and does not change their decision. ADR `20261027145446` is a related ADR and a related artifact.
- Current-tree verification: `grep -c "max(H, U) + L < P" docs/adrs/20261027145446_budget_shutdown_in_two_chained_stages_inside_one_process_deadline.md` prints `1`; the paragraph on `[application.shutdown]` in the specification says "not a case of rule 1".
- Resolution reference: docs(issues): [#3450] call the verdict for the drain budgets an exception of the older ADRs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108732342

### F31 - The tie-break does not put `core.private` where the table has it

- PR number: 3453
- Source review ID: 6573547266
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108673524
- Concern: the tie-break made it a listener setting whether one listener applies a check to its own requests. The HTTP listeners read `core.private` for such a check, so the rule as written did not keep it global, and the ADR would hold a rule that does not produce its own table.
- Solution: valid. Rule 1 decides first: a setting that must have one value for the whole tracker is global, also when a listener applies it, with private and listed mode as the case. Rule 2 then decides only whether a listener uses a shared service, and a third bullet says why `connection_id_validation` needs no single value.
- Current-tree verification: `authenticate` in `packages/http-core/src/services/announce.rs` tests `self.core_config.private`; `should_start_udp_tracker_services` in `src/app.rs` requires `!config.core.private`; `docs/architecture/tracker-instance-architecture.md` has "must have one meaning" in the row for private mode.
- Resolution reference: docs(issues): [#3450] let rule 1 decide first, for private and listed mode
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108732551

### F32 - AC8 cannot pass once the test of AC5 exists

- PR number: 3453
- Source review ID: 6573547266
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108673527
- Concern: the command of AC8 will find the test that AC5 adds, and no exception covered it. It also finds `src/bootstrap/jobs/udp_tracker_server.rs`, a job module of the same name that is neither the section nor the struct; the matches in the specification of #3295 and in the inventory of #2387 name that module, so those files needed no exception.
- Solution: valid. AC8 excepts the test of AC5, says that the job module is something else and that its matches do not count, and no longer excepts those two files.
- Current-tree verification: `git grep -n "udp_tracker_server\b" -- docs/issues/open/3295-2411-remove-udp-ip-ban docs/issues/open/2387-review-tracker-lifecycle-logs/lifecycle-log-inventory.md` finds four lines, all with the path of the job module; `src/bootstrap/jobs/udp_tracker_server.rs` exists.
- Resolution reference: docs(issues): [#3450] except the test of AC5 in AC8 and set the job module apart
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5108732809

### F33 - A count in the row of F11 is no longer the count of the tree

- PR number: 3453
- Source review ID: 6573547266
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573547266
- Concern: the row of F11 says that a search for "isolation sentence" prints `4`. It prints `5` since the progress-log entry of round 3 has the phrase.
- Solution: valid. The row of F11 names both counts. A note above the detail entries says that a count is the count at the commit that added its row, because later entries of the progress log can repeat a phrase.
- Current-tree verification: the note is the first paragraph under "Finding Details" of this record, and the `Current-tree verification` of F11 has `4` and `5`.
- Resolution reference: docs(pr-reviews): [#3450] record the review findings F28 to F34 of PR 3453
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8252776127

### F34 - The description of the pull request says 17 findings

- PR number: 3453
- Source review ID: 6573547266
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6573547266
- Concern: the summary that CodeRabbit writes into the description said that the record documents 17 findings, while it had 27. The merge copies the description into the merge commit.
- Solution: valid. The fix is outside the tree: the description was edited and the summary has no number.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3453 --jq .body | grep -c "17 findings"` printed `0` after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8252776127
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8252776127

## Processing Log

- 2026-12-30 18:10 UTC - Started audit. Review 6564296745 by `coderabbitai[bot]` holds two inline findings, F1 and F2, and one in its body, F3. The summary comment 8229835722 of `greptile-apps[bot]` says that it found no actionable issue, and the CodeRabbit comment 8229792956 is a summary with no request, so neither has a row. Review 6564258577 by `claude[bot]` was not processed; the maintainer was told of it. The three fixes were pushed, F1 and F2 were answered on their threads and F3 in a comment on the pull request, before this entry was written. The thread of F1 was already resolved when it was read after the reply; the thread of F2 was resolved by the author. A refresh of the threads shows none unresolved.
- 2026-12-31 09:57 UTC - Review 6572511147 by `da2ce7` (approval with findings, at the head of round 1, the commit "docs(pr-reviews): [#3450] record the review findings F1 to F3 of PR 3453") holds eight inline findings, F4 to F11, and six in its body, F12 to F17: four nits and two suggestions. All were valid against the current tree. The fifteen commits of the round (one for each finding, and one for the progress log of the specification) were pushed in one push; then F4 to F11 were answered on their threads and F12 to F17 in the comment 8250714076 on the pull request, and the eight threads were resolved by the author, all before this entry was written. A refresh of the threads shows none unresolved. The push made two `ACK` comments on that head stale, of `da2ce7` and of `josecelano`; the report of this round to the maintainer says so. Correction of the entry of 2026-12-30 18:10 UTC: it says that the author resolved the thread of F2; GitHub shows `coderabbitai[bot]` as `resolvedBy` for the threads of F1 and F2.
- 2026-12-31 10:55 UTC - Review 6573195393 by `da2ce7` (a second approval with findings) holds four inline findings, F19 to F22, and five in its body, F23 to F27: four nits and one suggestion. The inline comment 5108075783 of `greptile-apps[bot]` (review 6572830792) is F18; it was posted two minutes after the replies of round 2 and before the commit that added F4 to F17, it was not read in round 2, and its thread was resolved by its author. All ten were valid. The nine commits of the round (one for each of F19 to F21 and F23 to F27, and one for the progress log of the specification) were pushed in one push; then F18 to F22 were answered on their threads and F23 to F27 in the comment 8251960044 on the pull request, and the four threads of `da2ce7` were resolved by the author, all before this entry was written. The thread of F22 was resolved before the push of the commit that adds the row of F18, because this record is committed after the resolutions. A refresh of the threads shows fifteen, none unresolved. The push made the `ACK` comment of `da2ce7` on the head of round 2 stale; the report of this round to the maintainer says so.
- 2026-12-31 11:33 UTC - Review 6573547266 by `da2ce7` (a third approval with findings) holds four inline findings, F29 to F32, and two nits in its body, F33 and F34. The inline comment 5108511477 of `coderabbitai[bot]` (review 6573356387) is F28; it was posted seventeen seconds before the push of the rows that it asks for, and its thread was resolved by its author. All seven were valid. The five commits of the round (one for each of F29 to F32, and one for the progress log of the specification) were pushed in one push; the description of the pull request was edited for F34; then F28 to F32 were answered on their threads and F33 and F34 in the comment 8252776127 on the pull request, and the four threads of `da2ce7` were resolved by the author, all before this entry was written. A refresh of the threads shows twenty, none unresolved. The push made the `ACK` comment of `da2ce7` on the head of round 3 stale; the report of this round to the maintainer says so. This is the fourth round of fixes.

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
