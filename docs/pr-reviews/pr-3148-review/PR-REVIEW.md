# PR #3148 Review Audit

<!-- cspell:ignore reapprove -->

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3148.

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

Reviews processed: coderabbitai[bot] 6156559784 (round 1; F1 to F7, inline), its follow-up replies in reviews 6156908420 (F8) and 6157028000 (F9), and da2ce7 6166430950 (F10 to F20 inline, F21 from the review body). Round 3: the coderabbitai[bot] follow-up in review 6175113377 (F22) and da2ce7 6175487352 (F23 to F25 inline, F26 from the review body). Round 4: the coderabbitai[bot] follow-up in review 6175667619 (F27) and the Nit in the body of the approving da2ce7 review 6176042281 (F28). The coderabbitai[bot] summary comment 7354592005 and the da2ce7 ACK comment 7388317346 ask for nothing and have no row. Round 5: coderabbitai[bot] review 6176223111 (F29 to F32, inline). Its follow-up replies: r4789807301 (review 6176373713, F33) and r4789804924 (review 6176370651, F34); r4789743117 (review 6176292219, thread of F7) and r4789796696 (review 6176359748, thread of F30) confirm the fixes and only ask for the audit validator to have run, which needs no change, so they have no row and are answered on their threads. The coderabbitai[bot] replies 4789924755, 4789929367 and 4789934808 (19:04 UTC) asked for what the round 5 completion commit already held and have no row. Round 6: coderabbitai[bot] review 6176644463 (F35, F36) and the approving da2ce7 review 6177221222 (F37 inline); the four findings in that review's body each name the comment that carries them (F35, F34, F36, F37), so they have no rows of their own. The ACK comments 7390190330 (da2ce7) and 7409450995 (josecelano) ask for nothing and have no row. Round 7: coderabbitai[bot] review 6195729353 (F38, inline); its body only lists that comment. The follow-up replies of coderabbitai[bot] in reviews 6156874765 (r4774333400, thread of F6) and 6156895275 (r4774350974, thread of F4) only confirm the fixes and ask for nothing, so they have no row. The `claude[bot]` review 6156271226 only says that automated review is disabled for fork pull requests and has no row. The rest of the da2ce7 review body is a summary and checks with no further request.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3148-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3148-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3148-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3148-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3148-f5 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3148-f6 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3148-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3148-f8 | coderabbitai[bot] | Minor (inferred) | correctness | RE_RAISE_OF:F2 | FIXED | RESOLVED |
| F9 | review-finding:pr-3148-f9 | coderabbitai[bot] | Minor (inferred) | documentation | RE_RAISE_OF:F7 | FIXED | RESOLVED |
| F10 | review-finding:pr-3148-f10 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3148-f11 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3148-f12 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3148-f13 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3148-f14 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3148-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3148-f16 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3148-f17 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3148-f18 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3148-f19 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3148-f20 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3148-f21 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F22 | review-finding:pr-3148-f22 | coderabbitai[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3148-f23 | da2ce7 | Minor | testing | RE_RAISE_OF:F22 | FIXED | RESOLVED |
| F24 | review-finding:pr-3148-f24 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3148-f25 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3148-f26 | da2ce7 | Minor (inferred) | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F27 | review-finding:pr-3148-f27 | coderabbitai[bot] | Minor (inferred) | testing | RE_RAISE_OF:F22 | FIXED | RESOLVED |
| F28 | review-finding:pr-3148-f28 | da2ce7 | Nit | testing | RE_RAISE_OF:F27 | FIXED | NON_RESOLVABLE |
| F29 | review-finding:pr-3148-f29 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3148-f30 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3148-f31 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3148-f32 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3148-f33 | coderabbitai[bot] | Minor (inferred) | correctness | RE_RAISE_OF:F29 | FIXED | RESOLVED |
| F34 | review-finding:pr-3148-f34 | coderabbitai[bot] | Minor (inferred) | documentation | RE_RAISE_OF:F32 | NO_ACTION | SUPERSEDED |
| F35 | review-finding:pr-3148-f35 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F36 | review-finding:pr-3148-f36 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | SUPERSEDED |
| F37 | review-finding:pr-3148-f37 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F38 | review-finding:pr-3148-f38 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Keep the protocol in the comparison query

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059320
- Concern: The comparison query summed UDP and HTTP per field and reason, so it could not show a protocol difference.
- Solution: The query groups by `server_binding_protocol, field, reason`.
- Current-tree verification: Read the Counter section of the spec: the query groups by `server_binding_protocol, field, reason`.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774120447

### F2 - Reconcile the peer ID payload with AC2

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059331
- Concern: The event payload carried a raw `PeerId`, which AC2 forbids.
- Solution: Event and ownership says the producer derives the bounded client family before emitting, so the payload has no raw `PeerId`. Option 2 still named `peer_id`; that rest is F8.
- Current-tree verification: Read Event and ownership and AC2 of the spec.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774121099

### F3 - Define the fields required by the parity tests

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059339
- Concern: T7 and AC6 asked for a test per field in scope while question 7 left the scope open.
- Solution: A Parity-test fields section fixes the list to the ADR inventory; AC6 and question 7 refer to it.
- Current-tree verification: Read Parity-test fields, AC6 and Open Question 7 of the spec.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774121636

### F4 - Define how to assess benchmark regression

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059354
- Concern: AC8 did not say how repeated measurements decide a regression.
- Solution: Round 1 added a procedure (same machine, profile, configuration and load; repeated runs; medians). F18 later replaced it with the project's pass rule and instruments.
- Current-tree verification: Read AC8 of the spec at this head: it gives the instruments, the runs, the one-sided pass rules and `performance-evidence.md`.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774122159

### F5 - Require the test-development review for each test task

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059362
- Concern: T2 to T5 and T7 add tests without the `write-unit-test` loop and its prose-first Arrange-Act-Assert review.
- Solution: A Test-development loop section requires both for each test-producing task, and each task row refers to it.
- Current-tree verification: Read the Test-development loop section and the rows T2 to T5 and T7.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774123147

### F6 - Check the counter delta in the manual scenarios

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059372
- Concern: An existing counter sample could satisfy M1 and M2 without the new rejection incrementing it.
- Solution: M1 and M2 read the sample before and after and require an increase of exactly one.
- Current-tree verification: Read M1 and M2 of the spec.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774123943

### F7 - Add reproducible manual verification steps

- PR number: 3148
- Source review ID: 6156559784
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774059382
- Concern: M1 to M3 did not say how to start the tracker, build the requests or read the endpoints.
- Solution: Round 1 added the start command, curl commands and expected results. The script build and run commands were still missing; that rest is F9.
- Current-tree verification: Read the Manual Verification Scenarios of the spec.
- Resolution reference: docs(issues): address review round 1 of the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774124557

### F8 - Option 2 still puts the peer id in the event

- PR number: 3148
- Source review ID: 6156908420
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6156908420
- Concern: A follow-up reply (inline comment r4774362336, https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774362336; it belongs to review 6156908420 and replies in the thread of F2, root r4774059331): Option 2 still names `peer_id` in the event payload, against AC2. Review 6166430950 confirms it.
- Solution: Option 2's event is `InboundValueRejected { field, reason, request_kind, client_family }`, and the option says the producer derives the family before emitting, as in Event and ownership.
- Current-tree verification: `grep -n 'peer_id }' ISSUE.md` finds nothing; read Option 2.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788787831

### F9 - Manual steps still lack the script commands and full requests

- PR number: 3148
- Source review ID: 6157028000
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6157028000
- Concern: A follow-up reply (inline comment r4774465848, https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4774465848; it belongs to review 6157028000 and replies in the thread of F7, root r4774059382): M1 and M3 name the script without build or run commands, M3 uses `...` in the series count, and M2 gives `GET /api/v1/stats` without a full request. Review 6166430950 confirms it.
- Solution: Steps 1 to 3 before M1 build the tracker and the script, start the tracker and check the API; M1 and M3 give the `cargo run --manifest-path` commands; every read is a full `curl` request to `/api/v1/metrics` with the bearer header.
- Current-tree verification: Read the Manual Verification Scenarios: no `...` and no `/api/v1/stats` request remain in M1 to M3.
- Resolution reference: docs(issues): align the rejection counter spec's verification plan with the project rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788788362

### F10 - A related artifact names a path that develop has moved

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128152
- Concern: `related-artifacts` names `docs/issues/open/2842-inbound-tolerance-adr/ISSUE.md`, which `develop` moved to `closed/`.
- Solution: The entry is removed instead of renamed: at this head the spec is in `open/` and on `develop` in `closed/`, so either path fails the frontmatter check on one side, and the pre-commit gate validates the staged file at this head. The spec cites #2842 by number, and the ADR it produced stays in `related-artifacts`.
- Current-tree verification: `git cat-file -e torrust/develop:docs/issues/closed/2842-inbound-tolerance-adr/ISSUE.md` succeeds and the `open/` path fails; `frontmatter-validator` on the spec with the `closed/` path reported `missing-artifact`, and without the entry reports nothing.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788788943

### F11 - The list of rejection-related metrics is incomplete

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128165
- Concern: "The only" rejection-related metrics omitted `udp_tracker_server_requests_discarded_total` and `udp_tracker_server_responses_sent_total` with `result="error"`.
- Solution: The verification row lists both and says none of the metrics names a field.
- Current-tree verification: `packages/udp-server/src/statistics/mod.rs` defines `UDP_TRACKER_SERVER_REQUESTS_DISCARDED_TOTAL`; `response_sent.rs` sets `result` to `error` for error responses.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788789435

### F12 - The protocol label values are udp, http or https

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128174
- Concern: The spec gave `server_binding_protocol` the values `udp` and `tcp`.
- Solution: The label table gives `udp`, `http`, `https`, from `service_binding.protocol()`.
- Current-tree verification: The tests in `packages/http-core/src/event.rs` assert `http` and `https`, those in `packages/udp-core/src/event.rs` assert `udp`; `grep -n tcp` on the spec finds nothing.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788789869

### F13 - The log fallback belongs to the ADR's tolerance rule

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128183
- Concern: The rate-limited log and "emitted as an objective event" are in the second sentence of Agreement 5 (tolerance counters), not the first (rejections); Agreement 3 also accepts the client's source as evidence.
- Solution: The Agreement 5 summary separates the two sentences and says why the spec still uses an event; Option 3 says it needs an ADR amendment; the Agreement 3 summary lists issue report, packet capture and client source.
- Current-tree verification: Read Agreements 3 and 5 of `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md` and the Background and Option 3 of the spec.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788790275

### F14 - The candidate package for the shared function is not in this repository

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128191
- Concern: T3 named `torrust-peer-id`, a crates.io dependency with no source in this workspace.
- Solution: T3 names `torrust-tracker-primitives` (`packages/primitives`), which depends on `torrust-peer-id` and which the producer packages already depend on, so no external release is needed.
- Current-tree verification: `Cargo.lock` has `torrust-peer-id` 0.1.0 from the registry; the `Cargo.toml` of `udp-core`, `udp-server`, `http-core` and `axum-http-server` depend on `torrust-tracker-primitives`, and `packages/primitives/Cargo.toml` depends on `torrust-peer-id`.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788790729

### F15 - The template's checkpoint for reviewer reply files is missing

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128200
- Concern: The Workflow Checkpoints lack the template line about independent reviewer replies in `agent-replies/`.
- Solution: The line is added after "Reviewer validated acceptance criteria", as in the template.
- Current-tree verification: Compared the checkpoints with `docs/templates/ISSUE.md`.
- Resolution reference: docs(issues): align the rejection counter spec's verification plan with the project rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788791307

### F16 - The answered review threads have no audit record

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128206
- Concern: No `docs/pr-reviews/pr-3148-review/PR-REVIEW.md` existed although seven threads were answered; replies cited commit ids; comments 4774362336 and 4774465848 were unanswered.
- Solution: This record covers round 1 (F1 to F7), the follow-ups (F8, F9) and this round, logs the late start, and cites commit subjects, never ids. F8 and F9 are answered on their threads.
- Current-tree verification: This file exists; every `Resolution reference` is a commit subject or a URL.
- Resolution reference: docs(pr-reviews): add the review audit record of PR 3148
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788791855

### F17 - The counter belongs in /api/v1/metrics, not /api/v1/stats

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128215
- Concern: AC5, the metrics background and M2 pointed at the fixed `/api/v1/stats` endpoint.
- Solution: AC5, T6, Scope item 5, the background and the Risks name `GET /api/v1/metrics` in `format=json` and `format=prometheus` and cite the stats and metrics endpoints ADR; `/api/v1/stats` is unchanged; M1 to M3 read `/api/v1/metrics` with the bearer header.
- Current-tree verification: `packages/axum-rest-api-server/src/v1/context/stats/routes.rs` routes `{prefix}/metrics`; `handlers.rs` takes `format` as `json` or `prometheus`; `middlewares/auth.rs` accepts a bearer header or a `token` parameter; the development configuration has `admin = "MyAccessToken"` on port 1212.
- Resolution reference: docs(issues): correct the ADR readings and the code facts in the rejection counter spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788792322

### F18 - Use the project's benchmark pass rule and instruments that run the new code

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128220
- Concern: AC8 left the threshold to the review of the numbers and named benchmarks that do not run the rejection path.
- Solution: AC8, T8 and the Automatic Checks use a rejection-path Criterion microbenchmark and the end-to-end UDP load test, one-sided pass rules, and `performance-evidence.md`; the tolerance for the added work is agreed in T1 before the after measurement (new Open Question 8).
- Current-tree verification: Read "Recording Before-and-After Evidence" in `docs/benchmarking.md` and the Workflow of `.claude/skills/run-benchmarks/SKILL.md`; the spec no longer says the maintainer sets the threshold when reviewing numbers.
- Resolution reference: docs(issues): align the rejection counter spec's verification plan with the project rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788792796

### F19 - M3 does not count series and its sender covers only UDP

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128230
- Concern: `grep -c` also counted `# HELP` and `# TYPE` lines; the script had no HTTP sender; the spec did not say why the script is not a maintained test.
- Solution: M3 counts sample lines with `grep -c '^[a-z_]*inbound_value_rejections_total{'`; the script's `flood` subcommand sends the HTTP half as plain HTTP/1.1 requests; the script section gives its path, form, rationale (AC3 and AC7 are the maintained tests) and owner; the build and run commands are in F9's fix.
- Current-tree verification: Read M3 and the Disposable verification script section of the spec.
- Resolution reference: docs(issues): align the rejection counter spec's verification plan with the project rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788793304

### F20 - AC6 and the Risks mitigation ask the parity test for different fields

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4782128240
- Concern: AC6 used the Parity-test fields list; the Risks mitigation used the closed `field` enum.
- Solution: The Risks mitigation now states AC6's rule only, and says the enum's extra values get a parity case only when the ADR inventory adds them.
- Current-tree verification: Read AC6 and the Parity tests risk of the spec.
- Resolution reference: docs(issues): align the rejection counter spec's verification plan with the project rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788793772

### F21 - The PR description lacks files touched and validation performed

- PR number: 3148
- Source review ID: 6166430950
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6166430950
- Concern: The PR description lacks the files-touched and validation-performed parts that `open-pull-request` lists.
- Solution: The PR description now has both sections; it keeps `Related to #2842` and the attribution line.
- Current-tree verification: `gh-bot pr view 3148 --json body` shows both sections.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3148#issuecomment-7386752636
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#issuecomment-7386752636

### F22 - A second random flood can add series in M3

- PR number: 3148
- Source review ID: 6175113377
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6175113377
- Concern: A follow-up reply (inline comment r4788805206, https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4788805206; it belongs to review 6175113377 and replies in the thread of F7, root r4774059382): a second random flood can reach label combinations the first did not, so "unchanged" can fail with correct code; compare with the bound or create every combination first.
- Solution: M3 floods cycle through one fixed list of malformed cases, each request with a new peer id of one prefix that the T3 mapping collapses to `other`, so the second flood reaches the same combinations and must leave the count unchanged; M3 also checks that every label value is from the closed sets and that the count stays within the product of the closed sets. AC7 has a bound test with random values and a deterministic repeat test.
- Current-tree verification: Read M3, the script section and AC7 of the spec.
- Resolution reference: docs(issues): make the rejection counter spec's flood check deterministic and classify negative HTTP byte counts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789217268

### F23 - The second flood can add series even when every label is closed

- PR number: 3148
- Source review ID: 6175487352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789096011
- Concern: Same as F22, adding that a random 20-byte peer id sometimes maps to a known client; assert the bound only, or make both floods deterministic.
- Solution: The deterministic option, with the bound kept; see F22.
- Current-tree verification: Same as F22.
- Resolution reference: docs(issues): make the rejection counter spec's flood check deterministic and classify negative HTTP byte counts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789218119

### F24 - HTTP cannot report reason negative without a T2 change

- PR number: 3148
- Source review ID: 6175487352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789096022
- Concern: HTTP refuses every bad byte count through `u64::from_str` with one `InvalidParam`, so M2's `reason="negative"` needs a parser change the spec did not ask for.
- Solution: T2 now says HTTP classifies a value that parses as a negative integer as `reason=negative`, as UDP does, and other unparsable values with another reason of the closed set; M2 keeps `reason="negative"`, consistent with T2; AC6 is unchanged.
- Current-tree verification: `extract_number_of_bytes_from_param` in `packages/http-protocol/src/v1/requests/announce.rs` maps any `u64::from_str` error to `ParseAnnounceQueryError::InvalidParam`; `packages/udp-core/src/services/announce.rs` documents and tests the refusal of a negative `left`.
- Resolution reference: docs(issues): make the rejection counter spec's flood check deterministic and classify negative HTTP byte counts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789218846

### F25 - Pass the hyphen-led peer id with an equals sign

- PR number: 3148
- Source review ID: 6175487352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789096038
- Concern: `--peer-id -qB0000-000000000001` is read as a flag cluster by a clap-style parser.
- Solution: M1 uses `--peer-id=-qB0000-000000000001`; no other script command passes a peer id.
- Current-tree verification: `grep -n 'peer-id '` on the spec finds nothing.
- Resolution reference: docs(issues): make the rejection counter spec's flood check deterministic and classify negative HTTP byte counts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789219791

### F26 - The audit has no row or reply for comment 4788805206

- PR number: 3148
- Source review ID: 6175487352
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6175487352
- Concern: Reply 4788805206, posted before the previous audit commit, asks for a change but had no row and no thread reply.
- Solution: F22 records it, and its thread gets a reply in this round.
- Current-tree verification: This record has the F22 row.
- Resolution reference: docs(pr-reviews): record review round 3 of PR 3148
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#issuecomment-7387652692

### F27 - T8 still says random input adds no new series

- PR number: 3148
- Source review ID: 6175667619
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6175667619
- Concern: A follow-up reply (inline comment r4789240056, https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789240056; it belongs to review 6175667619 and replies in the thread of F7, root r4774059382): M3 and AC7 now separate the bound for random input from the deterministic repeat, but T8 still says random peer ids and values add no new series.
- Solution: T8 now names the two cardinality tests of AC7: random input keeps every label value in the closed sets and the series count within the product of the closed label sets, and only a repeat of the same fixed cases with new peer ids of one `other` prefix must add no new series. The script rationale was swept and says the same.
- Current-tree verification: `grep -n 'no new series'` on the spec finds only T8's repeat clause; read T8, AC7 and the script section.
- Resolution reference: docs(issues): align T8 of the rejection counter spec with the two cardinality tests of AC7
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789633438

### F28 - Align T8 with AC7

- PR number: 3148
- Source review ID: 6176042281
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6176042281
- Concern: The Nit in the body of the approving review: T8 (line 303) still says a test with random peer ids and values adds no new series, while AC7 asserts only the bound for random input; comment 4789240056 makes the same point and had no row or answer.
- Solution: Same change as F27; F27 records comment 4789240056 and its thread has a reply.
- Current-tree verification: Same as F27.
- Resolution reference: docs(issues): align T8 of the rejection counter spec with the two cardinality tests of AC7
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#issuecomment-7388519523

### F29 - Clarify the connection-context exception

- PR number: 3148
- Source review ID: 6176223111
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789685894
- Concern: The event carries the connection context, but Event and ownership allowed only bounded enums in the payload; binding IP and port are not enums.
- Solution: Event and ownership now splits the event into the layer's existing `ConnectionContext`, unchanged as every other event of the layer carries it, and the bounded rejection fields (`field`, `reason`, `request_kind`, `client_family`), and applies the bounded-enum rule to the rejection fields. It names the labels the listener derives from the context and keeps the client IP out of the labels. AC2 says the same.
- Current-tree verification: `ConnectionContext` in `packages/udp-core/src/event.rs` holds `configuration_instance_id`, `client_socket_addr`, `server_service_binding` and `public_url`; the one in `packages/http-core/src/event.rs` holds the instance id, client and server contexts and `public_url`; its label set has the binding protocol, IP, port, address type and family, the client address family and type, and `public_url`.
- Resolution reference: docs(issues): define the rejection event's context fields and the benchmark tolerance rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789778281

### F30 - Apply the agreed tolerance to the rejection benchmark

- PR number: 3148
- Source review ID: 6176223111
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789685907
- Concern: With an approved tolerance, an after median that rises by less than the tolerance still failed the strict median rule.
- Solution: AC8 keeps the strict rules for the load test and every success-path measurement; for the rejection-path microbenchmark the tolerance `t`, agreed in T1 before the after measurement and recorded in the spec and `performance-evidence.md`, replaces the strict median rule: pass when each after median is at most the highest baseline median times `1 + t`. Open Question 8 says the same.
- Current-tree verification: Read AC8 and Open Question 8 of the spec.
- Resolution reference: docs(issues): define the rejection event's context fields and the benchmark tolerance rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789778883

### F31 - F28 said its thread had a reply before the reply existed

- PR number: 3148
- Source review ID: 6176223111
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789685914
- Concern: At the round 4 rows commit, F28's Solution said the F27 thread had a reply while F27's Reply URL was still pending.
- Solution: The reply was posted and `docs(pr-reviews): record the replies of PR 3148 review round 4` filled in F27's Reply URL, so the sentence is true at this head; CodeRabbit resolved the thread itself. Sweep: F16's Solution in the first audit commit had the same pattern ("F8 and F9 are answered on their threads" before those replies); it became true when they were posted. New rows of this round say "Pending reply" until the reply exists.
- Current-tree verification: Read F27 and F28: F27 has reply r4789633438.
- Resolution reference: docs(pr-reviews): record the replies of PR 3148 review round 4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789779474

### F32 - Use a durable reference for the approved head

- PR number: 3148
- Source review ID: 6176223111
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789685924
- Concern: The round 4 log entry names the approved head by its branch commit id, which a rebase would make stale.
- Solution: The Processing Log is append-only, so the round 4 entry is not rewritten; an appended correction identifies the approval by review 6176042281 and the approved commit's subject. Sweep: no other branch commit id is in this record. Already posted replies that cite a branch commit id, which cannot change: the seven round 1 replies (r4774120447, r4774121099, r4774121636, r4774122159, r4774123147, r4774123943, r4774124557) and the F28 conversation response 7388519523.
- Current-tree verification: `grep -nE '[0-9a-f]{7,40}'` on this record finds the id only in the round 4 entry, which the correction entry addresses.
- Resolution reference: docs(pr-reviews): record review round 5 of PR 3148
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789780127

### F33 - The HTTP connection context holds a resolved, possibly proxied client address

- PR number: 3148
- Source review ID: 6176373713
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6176373713
- Concern: A follow-up reply (inline comment r4789807301, https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789807301; it belongs to review 6176373713 and replies in the thread of F29, root r4789685894): in reverse-proxy mode the HTTP `ConnectionContext` holds an IP from `X-Forwarded-For`, not the socket, and its port is optional.
- Solution: Event and ownership now names the resolved client address: the socket address over UDP; over HTTP the address `resolve_remote_client_addr` returns, from `X-Forwarded-For` in reverse-proxy mode, otherwise the connection IP, with an optional port. The client IP stays out of the labels.
- Current-tree verification: `resolve_remote_client_addr` in `packages/http-protocol/src/v1/services/peer_ip_resolver.rs` picks `ResolvedIp::FromXForwardedFor` when reverse-proxy mode is enabled and takes the port from the connection info; `client_port()` in `packages/http-core/src/event.rs` returns `Option<u16>`.
- Resolution reference: docs(issues): name the resolved client address in the rejection event's connection context
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789912143

### F34 - The append-only log still holds a branch commit id

- PR number: 3148
- Source review ID: 6176370651
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#pullrequestreview-6176370651
- Concern: A follow-up reply (inline comment r4789804924, https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789804924; it belongs to review 6176370651 and replies in the thread of F32, root r4789685924): the correction is durable, but the round 4 entry still cites a branch commit id; the append-only rule and the no-branch-id rule conflict, and the maintainer should decide.
- Solution: Not changed, by maintainer decision. The round 4 entry keeps the commit id and the appended correction names the approval durably. On 2026-12-04 the maintainer (josecelano) decided, in the coordinating session that started this agent, to keep the correction and not rewrite the append-only entry: old artifacts may not follow the latest rules, which is fine as an explicit, recorded exception and decision. It is an exception, not a rule violation to fix. No durable GitHub comment holds the decision; this record and the thread reply are its only written trace. The first reply on the thread (https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4789913269) left the decision to the maintainer.
- Current-tree verification: `grep -n 'commit' contrib/dev-tools/git/hooks/pre-push.sh` shows no commit-id step; the round 4 entry still has the id and the correction entry follows it.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805052183
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805052183

### F35 - HTTP rejections before address resolution have no connection context

- PR number: 3148
- Source review ID: 6176644463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4790016964
- Concern: An HTTP parse rejection happens before `resolve_remote_client_addr` runs, and resolution fails in reverse-proxy mode without a valid `X-Forwarded-For`; the spec gave no context for either case, so AC2 and AC3 could not both hold.
- Solution: Event and ownership and T5 now state that these rejections get their context from the connection socket address (`ResolvedIp::FromSocketAddr`), the only address that exists then, as the recommended source; in reverse-proxy mode that is the proxy's address. New Open Question 9 asks the maintainer to confirm the source.
- Current-tree verification: `packages/axum-http-server/src/v1/handlers/announce.rs` takes `ExtractRequest` before `ExtractClientIpSources`; `resolve_remote_client_addr` is called in `packages/http-core/src/services/announce.rs` and `scrape.rs`; `ResolvedIp` has `FromXForwardedFor` and `FromSocketAddr`.
- Resolution reference: docs(issues): state the context of unresolved HTTP rejections and one connection-label rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805052637

### F36 - The F32 row said RESOLVED while its thread was open for F34

- PR number: 3148
- Source review ID: 6176644463
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4790016976
- Concern: The F32 row recorded `RESOLVED` while the shared thread had been reopened for F34.
- Solution: No row change: the maintainer decided F34 and the shared thread is resolved again in this round, so the F32 row's `RESOLVED` is true.
- Current-tree verification: GraphQL shows the thread of r4789685924 resolved after this round's resolution.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805053226
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805053226

### F37 - Counter and Event and ownership disagree on the binding labels

- PR number: 3148
- Source review ID: 6177221222
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4790471935
- Concern: Counter kept the binding IP, port and `public_url` labels only if the contract keeps them uniform, while Event and ownership mapped binding IP and port always.
- Solution: Both now state one rule: `server_binding_protocol` always; the other connection-context labels (binding IP, port, binding address type and family, client address family and type, `public_url`) only if the contract keeps them uniform. Counter says T6 and the AC7 bound count the label set this rule gives.
- Current-tree verification: Read Counter and Event and ownership of the spec.
- Resolution reference: docs(issues): state the context of unresolved HTTP rejections and one connection-label rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805053711

### F38 - The load review can be approved for a label contract that changes later

- PR number: 3148
- Source review ID: 6195729353
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805096743
- Concern: T0 could finish before T1 settles the event contract and before T2 and T3 define the closed sets, so T2 onward could proceed with an approved review for a different series bound.
- Solution: The gate section, the T0 row and AC9 now say that T0 reviews the final label contract (the labels kept and the closed value set of each, as T1 settles them), and that a later change to a label or a closed value set needs an updated review and a new approval before work continues.
- Current-tree verification: Read the Priority and Monitoring-Load Gate section, the T0 row and AC9 of the spec.
- Resolution reference: docs(issues): add the exposure open question and reapprove T0 on label changes
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3148#discussion_r4805194514

## Processing Log

- 2026-12-03 17:29 UTC - Started audit late. Round 1 (coderabbitai[bot] review 6156559784, F1 to F7) was fixed in the commit `docs(issues): address review round 1 of the rejection counter spec` (committed 2026-12-02 18:33 UTC), and the seven replies were posted from 2026-12-02 18:36:51 UTC (first reply r4774120447) without this record, against the rule that the record exists before the first reply; the replies cited the commit id instead of its subject. All seven threads were resolved then. The CodeRabbit follow-ups 4774362336 (F8, 18:55 UTC) and 4774465848 (F9, 19:03 UTC) asked for more and stayed unanswered. The da2ce7 review 6166430950 (2026-12-03 08:51:46 UTC) was missed for about nine hours because the owning session stopped its poller after the hand-over; it was picked up only when the maintainer pointed at it.
- 2026-12-03 17:29 UTC - Round 2: committed `docs(issues): correct the ADR readings and the code facts in the rejection counter spec` and `docs(issues): align the rejection counter spec's verification plan with the project rules` for F8 to F15 and F17 to F20; `linter markdown` and `linter cspell` passed before each commit and the pre-commit gate passed on each. This record goes in its own commit for F16; no reply posted yet in this round.
- 2026-12-03 17:36 UTC - Pushed the two spec commits and `docs(pr-reviews): add the review audit record of PR 3148` (`git ls-remote` showed the new head). Then posted the 13 thread replies (2026-12-03 17:34:35 to 17:35:05 UTC: F8 and F9 on the threads of F2 and F7, F10 to F20 on their own threads), updated the PR description through the REST API (`gh-bot pr edit` failed on a GraphQL scope error) and posted the F21 response (17:35:24 UTC). `validate-audit-record.py --pr-number 3148` exited 0 (21 rows, 0 failures) with the reply URLs filled in; then resolved the 11 da2ce7 threads. A GraphQL refresh shows 18 threads, 0 unresolved. This entry is committed for a second push of the round, needed for the reply URLs.
- 2026-12-03 18:02 UTC - Round 3: da2ce7 review 6175487352 (2026-12-03 17:59:21 UTC) has F23 to F25 inline and F26 in its body. F26 is right: the coderabbitai[bot] reply r4788805206 (17:35:58 UTC, F22) arrived after the round 2 replies and before the round 2 audit commit, and round 2 did not list the comments again for new follow-ups before that commit, so it was missed; it has a row now. Committed `docs(issues): make the rejection counter spec's flood check deterministic and classify negative HTTP byte counts` for F22 to F25; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. This record goes in its own commit; no reply posted yet in this round.
- 2026-12-03 18:08 UTC - Round 3: the first push of the two round 3 commits failed in the pre-push hook on one test (`it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails`, `AddrInUse`); the retry passed and `git ls-remote` showed the new head. Then posted the four thread replies (18:07:32 to 18:07:41 UTC: F22 on the thread of F7, which was already resolved, and F23 to F25 on their own threads) and the F26 response (18:07:43 UTC). No new comment or review had arrived since review 6175487352. `validate-audit-record.py --pr-number 3148` exited 0 (26 rows, 0 failures) with the reply URLs filled in; then resolved the three da2ce7 threads. A GraphQL refresh shows 21 threads, 0 unresolved. This entry is committed for a second push of the round, needed for the reply URLs.
- 2026-12-03 18:37 UTC - Round 4: da2ce7 approved at 9bfd8384c (review 6176042281, 18:33:10 UTC) with one Nit (F28) and posted an ACK comment for that head (7388317346). Listed all reviews, review comments and issue comments again: the coderabbitai[bot] reply r4789240056 (review 6175667619, 18:08:58 UTC, F27) was the only other item without an answer; it came after the round 3 check for new comments and was missed. Committed `docs(issues): align T8 of the rejection counter spec with the two cardinality tests of AC7`; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. These commits make the ACK on 9bfd8384c stale. This record goes in its own commit; no reply posted yet in this round.
- 2026-12-03 18:42 UTC - Round 4: the first push failed in the pre-push hook on the same `AddrInUse` test as in round 3; the retry passed and `git ls-remote` showed the new head. Then posted the F27 reply on the thread of F7 (18:41:04 UTC; the thread was already resolved) and the F28 response (18:41:06 UTC). No new comment or review had arrived since review 6176042281. `validate-audit-record.py --pr-number 3148` exited 0 (28 rows, 0 failures) with the reply URLs filled in. No thread needed resolving: a GraphQL refresh shows 21 threads, 0 unresolved. This entry is committed for a second push of the round, needed for the reply URLs.
- 2026-12-03 18:48 UTC - Correction to the 18:37 UTC entry (F32): the commit id after "approved at" and "that head" in the ACK clause mean the head that review 6176042281 approved, the commit `docs(pr-reviews): record the replies and resolutions of PR 3148 review round 3`. The entry is not rewritten, because this log is append-only.
- 2026-12-03 18:48 UTC - Round 5: coderabbitai[bot] review 6176223111 (18:45:28 UTC, on the round 4 rows commit) has four inline findings, F29 to F32; the round 4 GraphQL refresh ran before it arrived. Listed all reviews, review comments and issue comments again at 18:46 UTC: nothing else after 18:33:20 UTC besides this review and my own replies. Committed `docs(issues): define the rejection event's context fields and the benchmark tolerance rule` for F29 and F30; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. F31 was fixed by the round 4 completion commit and CodeRabbit resolved its thread. This record goes in its own commit; no reply posted yet in this round.
- 2026-12-03 18:53 UTC - Round 5: pushed the round 5 commits (`git ls-remote` showed the new head), then posted the four thread replies (18:52:55 to 18:53:02 UTC). `validate-audit-record.py --pr-number 3148` exited 0 (32 rows, 0 failures) with the reply URLs filled in; then resolved the threads of F29, F30 and F32 (F31's was already resolved by coderabbitai[bot]). This entry is committed for a second push of the round, needed for the reply URLs; the GraphQL refresh and the comment re-list run after that push.
- 2026-12-03 18:59 UTC - Round 5, continued: the re-list after the round 5 completion push (18:57 UTC) found four coderabbitai[bot] replies posted between 18:50:05 and 18:54:57 UTC, during this round. Committed `docs(issues): name the resolved client address in the rejection event's connection context` for F33; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. F34 waits for a maintainer decision. This record goes in its own commit; no reply posted yet for these four.
- 2026-12-03 19:03 UTC - Round 5, continued: pushed the F33 and F34 commits (`git ls-remote` showed the new head), then posted four replies (19:02:58 to 19:03:06 UTC): r4789912143 (F33, thread of F29), r4789913269 (F34, thread of F32), and r4789911597 and r4789912702 answering the validator requests on the threads of F7 and F30. Reopened the thread of F32 for F34, which waits for the maintainer. `validate-audit-record.py --pr-number 3148` exited 0 with the reply URLs filled in. This entry is committed for a second push, needed for the reply URLs.
- 2026-12-04 19:14 UTC - Round 6: maintainer decision on F34, given by josecelano on 2026-12-04 in the coordinating session that started this agent and relayed to it (no durable GitHub comment URL exists for it): keep the appended correction and do not rewrite the append-only round 4 entry; old artifacts may not follow the latest rules, which is fine as an explicit, recorded exception and decision. F34 becomes NO_ACTION. Listed all reviews, review comments and issue comments again at 19:11 UTC: coderabbitai[bot] review 6176644463 (19:11:39 UTC on 2026-12-03; F35, F36), da2ce7 review 6177221222 (APPROVED, 19:45:28 UTC; F37 inline), the da2ce7 ACK comment 7390190330 and the josecelano ACK comment 7409450995 (2026-12-04 10:58:42 UTC); nothing else. Committed `docs(issues): state the context of unresolved HTTP rejections and one connection-label rule` for F35 and F37; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. These commits make both ACKs stale. This record goes in its own commit; no reply posted yet in this round.
- 2026-12-04 19:27 UTC - Round 6, continued: the first push attempt of this round stopped with `wrong_identity` (the bot SSH key was not available) and nothing was pushed or replied to. The maintainer then said, in the coordinating session on 2026-12-04 (relayed to this agent; no durable GitHub comment), to push the round 6 commits, accepting that this makes both ACKs stale, and gave guidance that is not a review finding: the spec is not a priority now and needs a cardinality and monitoring-load review before implementation. Committed `docs(issues): lower the rejection counter spec to p3 and gate it on a monitoring-load review`; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. No reply posted yet in this round.
- 2026-12-04 19:43 UTC - Round 6, continued: the maintainer confirmed the bot SSH key was loaded; the push of the four round 6 commits passed the pre-push hook and `git ls-remote` showed the new head. Then posted the four replies (2026-12-04 19:42:33 to 19:42:40 UTC): F34 and F36 with the `Superseded by` text, F35 and F37 with the fix. coderabbitai[bot] had already resolved the threads of F35 and F36; I resolved the threads of F32/F34 and F37. `validate-audit-record.py --pr-number 3148` ran with the reply URLs filled in. This entry is committed for a second push of the round, needed for the reply URLs.
- 2026-12-04 19:50 UTC - Round 7: after the second push of round 6, listed all reviews, review comments and issue comments again at 19:46 UTC: coderabbitai[bot] review 6195729353 (19:46:24 UTC; F38 inline, comment 4805096743); nothing else new. Its finding is valid against the current tree and needs a spec change before the reply, so this round needs its own push.
- 2026-12-04 19:50 UTC - Maintainer guidance, not a review finding (no row): josecelano raised on 2026-12-04, in the coordinating session that started this agent (relayed to it; no durable GitHub comment URL), that these metrics may serve tracker developers more than operators and that he is considering an internal endpoint and/or a feature toggle; no decision was taken. Added it to the spec as Open Question 10 (audience and exposure) with qualifiers in AC5, T6, Counter and the manual scenarios, and the T0 review compares the exposure options. Committed `docs(issues): add the exposure open question and reapprove T0 on label changes` for this and F38; `linter markdown` and `linter cspell` passed before it and the pre-commit gate passed on it. The commit subject uses "reapprove", so this record carries a file-local `cspell:ignore` directive, as earlier audits do. This record goes in its own commit; no reply posted yet in this round.
- 2026-12-04 19:55 UTC - Round 7, continued: the push of the two round 7 commits passed the pre-push hook and `git ls-remote` showed the new head. Posted the F38 reply (2026-12-04 19:54:32 UTC); coderabbitai[bot] had already resolved its thread. `validate-audit-record.py --pr-number 3148` ran with the reply URL filled in. This entry is committed for a second push of the round, needed for the reply URL.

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
