---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3142 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3142.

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

F1 to F9 are the inline findings of review 6166103041 by da2ce7, in source order. F10 is the
review-body Nit of the same review. Not recorded as findings, because they hold no actionable
assertion: review 6156568717 by `claude[bot]` (automated review disabled for forks), the
CodeRabbit comment 7355389659 (review limit reached), and the `ACK` comments 7372308871 (da2ce7)
and 7377908168 (josecelano).

F11 and F12 are the two inline findings of review 6172063583 by `coderabbitai[bot]` (round 2), in
the order of its review body. The review body lists the same two findings and holds no other
actionable assertion, so it gets no row of its own.

F13 is the only content of review 6172294333 by `coderabbitai[bot]` (round 3): a reply inside the
resolved F11 thread. It states that the F11 note is fixed and raises one new claim, so it gets its
own row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3142-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3142-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3142-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3142-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3142-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3142-f6 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3142-f7 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3142-f8 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3142-f9 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3142-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3142-f11 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3142-f12 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3142-f13 | coderabbitai[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - T4's completion check misses the stale `ip` text that exists

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865678
- Concern: A search for `silently` misses the crate docs of `packages/axum-http-server/src/lib.rs` ("is ignored by the tracker") and the `ip` row of `docs/adrs/index.md` ("DNS names are silently ignored"); neither is in scope.
- Solution: The Scope section and T4 name both files, and T4's check searches for `silently` and `ignored`. Both files are added to the related artifacts.
- Current-tree verification: `grep -n "ignored\|silently" packages/axum-http-server/src/lib.rs docs/adrs/index.md` shows lib.rs line 68 and index.md line 32; read the Scope section and the T4 row of the spec.
- Resolution reference: docs(issues): name every stale ip statement and limit AC2 to the current behavior
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786311403

### F2 - AC2 conflicts with keeping the Alternatives unchanged

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865686
- Concern: Row A of the old ADR's Considered Alternatives and its closing paragraph say "silently ignore", and the archived specs of #1985 and #1987 record the old behavior; AC2 as written would forbid them.
- Solution: AC2 covers only statements of the current behavior. The Scope section says row A keeps its text with an amendment marker, the closing paragraph is rewritten in the past tense (keeping its last sentence), and the archived specs stay as history.
- Current-tree verification: Read AC2 and the Scope section of the spec; read row A and the closing paragraph of `docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md`.
- Resolution reference: docs(issues): name every stale ip statement and limit AC2 to the current behavior
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786312087

### F3 - The amendment precedents leave out the recorded argument against editing in place

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865702
- Concern: The ADRs 20261106102632 and 20261124120307 rejected editing in place because an ADR records a decision at a date; the spec cites only in-place precedents.
- Solution: The maintainer already decided to patch the old ADR in place for this issue. The new section "In-place amendment or a new ADR" records the argument against it (both ADRs, and why the cited precedents are weaker), the maintainer's choice and why it fits (the core decision stands, only the failure mode changed, the closing paragraph anticipated it), and the dependency on the separate ADR on patching ADRs (a patch-log entry in the amendment). T2, the risk and open question 2 (answered) follow.
- Current-tree verification: `grep -n "Edit the original ADR in place" docs/adrs/20261106102632_*.md docs/adrs/20261124120307_*.md` finds lines 117 and 111; read the new section and T2 of the spec.
- Resolution reference: docs(issues): record the argument against amending the announce ip ADR in place
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786312657

### F4 - The inbound-tolerance ADR does not say that it keeps the empty `ip=`

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865712
- Concern: AC1 fixes the answer of open question 3 before the maintainer answered; if the empty fallback stays, say whether it needs a register row (rule 4) or why not.
- Solution: The maintainer kept the empty fallback. AC1 now follows the Decision section. The Decision section says no register row is needed, because the #2842 ADR's inventory classifies the `ip` field as "Not a leniency on HTTP today": an empty value carries no address and is handled as the absent optional parameter, not as a malformed value normalized to something else. The inventory row update (scope, T2, AC4) states that reason. Open question 3 is marked answered.
- Current-tree verification: Read line 161 (the `ip` inventory row) and rules 3 and 4 of `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`; read the Decision section, AC1 and AC4 of the spec.
- Resolution reference: docs(issues): record the maintainer's announce ip decision and the resolved client address
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786313191

### F5 - "connection IP" is only part of the result for an absent or empty `ip`

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865720
- Concern: The fallback is the resolved client address: the right-most `X-Forwarded-For` address behind a reverse proxy, and `network.external_ip` for a loopback connection when set.
- Solution: Both table rows say "resolved client address", defined below the table with its three cases (connection IP, right-most `X-Forwarded-For` address with `on_reverse_proxy`, `network.external_ip` for a loopback address), citing `select_peer_ip_with_policy`, `external_ip_for_loopback_connection`, `ClientIpSources` and step 10 of the v2-to-v3 migration guide. AC1 names the three cases.
- Current-tree verification: Read `select_peer_ip_with_policy` and `external_ip_for_loopback_connection` (`packages/http-core/src/services/announce.rs` lines 274 to 302) and `ClientIpSources` in `packages/http-protocol/src/v1/services/peer_ip_resolver.rs`.
- Resolution reference: docs(issues): record the maintainer's announce ip decision and the resolved client address
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786313796

### F6 - The reproduction is not recorded before the review

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865734
- Concern: The `fix-bug` skill asks for a reproduction attempt with a classified outcome, recorded in `manual-verification-evidence.md`, before review.
- Solution: Built the tracker and ran it with two HTTP trackers (default policy and `use_ip_from_query_string = true`); sent announces with an absent, empty, DNS-name, invalid, badly percent-encoded and literal `ip`, in turn, and read the stored peers through the REST API. The new `manual-verification-evidence.md` (V1) holds the configuration, the script and the responses; `ip=localhost` and `ip=example.com` were rejected under both policies. (Corrected by review-finding:pr-3142-f13: `ip=example.com` was sent only to the default policy.) The Bug-Fix Process section states the outcome, Reproduced.
- Current-tree verification: Read `docs/issues/drafts/align-ip-adr-with-rejecting-code/manual-verification-evidence.md` and the Bug-Fix Process section of the spec.
- Resolution reference: docs(issues): record the announce ip reproduction and split M1 by configuration
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786314283

### F7 - `torrust-axum-http-tracker-server` is not a package of this workspace

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865744
- Concern: The package is `torrust-tracker-axum-http-server`.
- Solution: Fixed the name in Automatic Checks.
- Current-tree verification: `grep -m1 '^name' packages/axum-http-server/Cargo.toml` prints `name = "torrust-tracker-axum-http-server"`.
- Resolution reference: docs(issues): fix the package name and branch placeholder of the announce ip spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786314951

### F8 - M1 does not say which configuration it runs

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865757
- Concern: `use_ip_from_query_string` defaults to `false`, so a default run checks only one half of the literal row.
- Solution: M1 is split into M1a (default configuration) and M1b (`use_ip_from_query_string = true`), each with an expected result per value. The reproduction V1 ran both.
- Current-tree verification: Read the Manual Verification Scenarios table of the spec.
- Resolution reference: docs(issues): record the announce ip reproduction and split M1 by configuration
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786315540

### F9 - The branch name follows none of the documented forms

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4781865766
- Concern: `ip-param-adr-spec` has no issue number and no prefix; drafts use a placeholder.
- Solution: The frontmatter `branch` is `{issue-number}-align-ip-adr-with-rejecting-code-spec`. This pull request keeps its branch, as the reviewer allows.
- Current-tree verification: Read the frontmatter of the spec.
- Resolution reference: docs(issues): fix the package name and branch placeholder of the announce ip spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786316024

### F10 - The PR description gives no validation performed

- PR number: 3142
- Source review ID: 6166103041
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6166103041
- Concern: The `open-pull-request` skill asks for the validation performed; the description gives none.
- Solution: The PR description gets a Validation section listing the checks that ran in this round; the closing attribution line is kept. A PR conversation reply states the edit.
- Current-tree verification: After the edit, `gh-bot api repos/torrust/torrust-tracker/pulls/3142 --jq .body` returned the edited description with the Validation section and the attribution line.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7381789350
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7381789350

### F11 - The M1 notes claim V1 ran every announce on both configurations

- PR number: 3142
- Source review ID: 6172063583
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786438237
- Concern: V1 did not send an absent `ip` or `ip=%ZZ` to the tracker with `use_ip_from_query_string = true`, so M1b has no like-for-like V1 result for those two cases; the notes below the Manual Verification Scenarios said V1 ran these steps on both configurations.
- Solution: The notes say which announces V1 sent to each configuration, that the two cases were not reproduced with the override on, and that the final recheck is their first run. The Conclusion of V1 in `manual-verification-evidence.md` gets the same coverage statement. No new run was made.
- Current-tree verification: In `manual-verification-evidence.md`, the V1 script and the Observed Result table send A1 to A7 to port 17070 and only B1 (`ip=`), B2 (`localhost`), B3 (`999.999.999.999`) and B4 (`192.0.2.1`) to port 17071; read the notes below the Manual Verification Scenarios table of the spec.
- Resolution reference: docs(issues): state which announce ip cases the reproduction did not cover
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786544454

### F12 - T3 does not require the progressive test-development loop

- PR number: 3142
- Source review ID: 6172063583
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786438213
- Concern: The `create-issue` skill asks a plan that adds or changes tests to include the progressive test-development loop: the prose-first Arrange-Act-Assert review after each increment and a maintainer review stop before final verification. T3 may add tests and named neither.
- Solution: The T3 row requires the loop and the stop, and says to record that no test is added when both exist. A paragraph after the Commit Points table states the loop: `write-unit-test`, one test at a time, the prose-first Arrange-Act-Assert review with the checks the skill names, the review recorded in the T3 evidence, and the maintainer review stop after the last increment.
- Current-tree verification: Read lines 201 to 215 of `.claude/skills/create-issue/SKILL.md`; read the T3 row and the paragraph after the Commit Points table of the spec.
- Resolution reference: docs(issues): require the test-development loop for the announce ip tests
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786545215

### F13 - The Bug-Fix Process says V1 sent `ip=example.com` under both policies

- PR number: 3142
- Source review ID: 6172294333
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6172294333
- Concern: The finding is the follow-up comment https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786596856 in the F11 thread; GitHub attaches a reply in a thread to the thread's first comment, so the Source URL is the review, which the validator maps. The Bug-Fix Process section says V1 rejected `ip=localhost` and `ip=example.com` under both policies, but the evidence records `ip=example.com` only for the default policy (A4).
- Solution: The Bug-Fix Process section says `ip=localhost` was rejected under both policies (A3, B2) and `ip=example.com` only with the default policy, the one it was sent to (A4). The Coverage paragraph of V1 in `manual-verification-evidence.md` adds `ip=example.com` to the cases sent only to the default tracker. Sweep for the same claim: the F6 Solution of this audit and the F6 reply (https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786314283) say the same of `ip=example.com`; the F6 entry is kept as written and corrected here, and the F6 thread gets a correction reply. No commit body on the branch makes the claim. No new run was made.
- Current-tree verification: In `manual-verification-evidence.md`, the V1 script and the Observed Result table send `ip=example.com` only as A4 to port 17070; port 17071 gets B1 (`ip=`), B2 (`localhost`), B3 (`999.999.999.999`) and B4 (`192.0.2.1`). `grep -rn "example.com" docs/issues/drafts/align-ip-adr-with-rejecting-code docs/pr-reviews/pr-3142-review` lists every remaining mention.
- Resolution reference: docs(issues): say that the announce ip reproduction sent example.com only to the default tracker
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786688643

## Processing Log

- 2026-12-03 14:32 UTC - Started audit for round 1: da2ce7 review 6166103041 (APPROVED) with nine inline findings (F1 to F9) and one review-body Nit (F10). The five spec commits of this round were made before this record; no reply was posted yet.
- 2026-12-03 14:39 UTC - The six commits were pushed by the second `git-bot-push` run, before the description edit (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 1 of PR 3142"); its first run stopped in the pre-push hook at the test `it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails` (`AddrInUse`), which passed when rerun alone. Then the PR description was edited (14:38:03 UTC), the nine threads were replied to (14:38:10 to 14:38:31 UTC), the F10 conversation reply was posted (14:38:37 UTC), and the nine threads were resolved; each mutation returned `isResolved: true`. `validate-audit-record.py` was not run by this agent: it calls plain `gh`, the maintainer's identity.
- 2026-12-03 14:51 UTC - Started round 2: `coderabbitai[bot]` review 6172063583 (COMMENTED, on the head commit "docs(pr-reviews): record the round 1 reply URLs of PR 3142") with two inline Minor findings (F11, F12); both verified against the current tree and fixed in one commit each. No reply was posted yet.
- 2026-12-03 14:55 UTC - The two fix commits and the round 2 audit commit were pushed by one `git-bot-push` run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 2 of PR 3142"). Then the F11 and F12 threads were replied to (14:54:53 and 14:54:55 UTC) and resolved; each mutation returned `isResolved: true`, and a refresh showed 0 unresolved threads. `validate-audit-record.py` was not run by this agent: it calls plain `gh`, the maintainer's identity.
- 2026-12-03 15:00 UTC - Started round 3: `coderabbitai[bot]` review 6172294333 (COMMENTED, on the head commit "docs(pr-reviews): record the round 2 reply URLs of PR 3142"), whose only content is the reply 4786596856 in the resolved F11 thread: one new finding (F13), verified against the current tree and fixed in one commit. The sweep found the same claim in the F6 Solution of this record and in the F6 reply; F13 corrects both. No reply was posted yet.
- 2026-12-03 15:05 UTC - The F13 fix commit and the round 3 audit commit were pushed by one `git-bot-push` run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 3 of PR 3142"). Then the F11 thread got the F13 reply (15:05:06 UTC) and the F6 thread a correction reply (https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786689260, 15:05:08 UTC). Both threads were already resolved and stayed resolved after the replies; a refresh showed 0 unresolved threads. `validate-audit-record.py` was not run by this agent: it calls plain `gh`, the maintainer's identity.
- 2026-12-03 15:10 UTC - Correction: the Source URL of F13 was changed from the follow-up comment (discussion_r4786596856) to its review URL (pullrequestreview-6172294333), because the validator maps a reply to the first comment of its thread; the comment URL stays in the Concern. `validate-audit-record.py` then exited 0 with 13 rows and 0 failures, run as the bot by the PR-owning session.
- 2026-12-03 16:49 UTC - Correction (review-finding:pr-3142-f18): the entries of 14:39, 14:51, 14:55, 15:00 and 15:05 UTC were edited in place, only to replace the abbreviated PR-branch commit id of each head they name with that commit's subject ("docs(pr-reviews): audit review round 1 of PR 3142", "docs(pr-reviews): record the round 1 reply URLs of PR 3142", "docs(pr-reviews): audit review round 2 of PR 3142", "docs(pr-reviews): record the round 2 reply URLs of PR 3142" and "docs(pr-reviews): audit review round 3 of PR 3142"). The commit-id check of `open-pull-request` forbids PR-branch commit ids in a review audit, and the Processing Log is append-only; replacing only the ids is the least rewriting that makes the check pass. No other text of those entries changed.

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
