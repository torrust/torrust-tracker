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

F14 to F19 are the six inline findings of review 6172904604 by da2ce7 (round 4, submitted on the head `ACK`ed in comments 7383261175 and 7383669330, now dismissed), in source order. That review was missed when it arrived: the poller of the session that owns the pull request had timed out two minutes earlier, and two commits were pushed after it before it was processed (see the Processing Log). F20 to F22 are the three inline findings of review 6173912888 by da2ce7 (round 4, on the head "docs(issues): record the decision history of the announce ip behavior"), in source order. F23 is the one new actionable assertion of that review's body: the decision pointer now also covers the reversal of the empty `ip=` decision. The rest of that body restates that the six threads of review 6172904604 are open, which is a verdict and gets no row.

F24 to F26 are the three inline findings of review 6174510541 by `coderabbitai[bot]` (round 5, on the head "docs(pr-reviews): drop the branch commit id quoted in the F20 concern of PR 3142"), in source order of their comments. The review body lists the same three findings and holds no other actionable assertion, so it gets no row of its own.

F27 to F31 are round 6, in the order the reviews were submitted. F27 and F28 are the two actionable assertions of the body of review 6174874899 by da2ce7 (submitted 17:22:55 UTC on the head "docs(pr-reviews): record the round 4 reply URLs of PR 3142", DISMISSED by later pushes); the review has no inline comment, and da2ce7 says both concerns are those of review 6174510541 (F24, F25). F29 is the inline finding of review 6175709078 by `coderabbitai[bot]`, whose body lists only that finding. F30 is the only content of review 6175793931 by `coderabbitai[bot]`: a reply in the resolved F25 thread that repeats F29. F31 is the one actionable assertion ("One gap") of the body of review 6176039561 by da2ce7 (APPROVED), which repeats F29. The rest of those two da2ce7 bodies (process, change, decision record, hygiene and check statements) holds no request and gets no row. Not recorded as findings, because they hold no actionable assertion: the `ACK` comments 7386418003 (da2ce7), 7387056616 (josecelano) and 7388312654 (da2ce7).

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
| F14 | review-finding:pr-3142-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3142-f15 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3142-f16 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3142-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3142-f18 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3142-f19 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3142-f20 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3142-f21 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3142-f22 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3142-f23 | da2ce7 | Minor (inferred) | documentation | RE_RAISE_OF:F14 | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3142-f24 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3142-f25 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3142-f26 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3142-f27 | da2ce7 | Minor (inferred) | correctness | RE_RAISE_OF:F24 | FIXED | NON_RESOLVABLE |
| F28 | review-finding:pr-3142-f28 | da2ce7 | Minor (inferred) | testing | RE_RAISE_OF:F25 | FIXED | NON_RESOLVABLE |
| F29 | review-finding:pr-3142-f29 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3142-f30 | coderabbitai[bot] | Minor (inferred) | testing | RE_RAISE_OF:F29 | FIXED | RESOLVED |
| F31 | review-finding:pr-3142-f31 | da2ce7 | Minor (inferred) | testing | RE_RAISE_OF:F29 | FIXED | NON_RESOLVABLE |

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
- Solution: The maintainer already decided to patch the old ADR in place for this issue. (He gave the decision outside GitHub, in the session that owns this pull request; recorded later in PR comment https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7385042131, item 2.) The new section "In-place amendment or a new ADR" records the argument against it (both ADRs, and why the cited precedents are weaker), the maintainer's choice and why it fits (the core decision stands, only the failure mode changed, the closing paragraph anticipated it), and the dependency on the separate ADR on patching ADRs (a patch-log entry in the amendment). T2, the risk and open question 2 (answered) follow.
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
- Solution: The maintainer kept the empty fallback. (Given outside GitHub, in the session that owns this pull request, and reversed later the same day: the empty `ip=` is rejected; both are recorded in PR comment https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7385042131, items 4 and 5.) AC1 now follows the Decision section. The Decision section says no register row is needed, because the #2842 ADR's inventory classifies the `ip` field as "Not a leniency on HTTP today": an empty value carries no address and is handled as the absent optional parameter, not as a malformed value normalized to something else. The inventory row update (scope, T2, AC4) states that reason. Open question 3 is marked answered.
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

### F14 - The decision points to a record a reader cannot find

- PR number: 3142
- Source review ID: 6172904604
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787055597
- Concern: "The maintainer chose **A** on 2026-12-03 (review round 1 of PR #3142)" sends a reader to this pull request, whose record holds no comment stating Option A, the in-place patch or the kept empty `ip=`; the same pointer is used for open questions 1 to 3 and T1.
- Solution: The maintainer gave his decisions outside GitHub, in the agent session that owns this pull request; that session recorded them in PR comment https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7385042131 (posted by the bot, 2026-12-03 16:33:28 UTC). The Decision section, the "In-place amendment" section, the Decision History row of review round 1, T1 and open questions 1 to 3 say that the decisions were given by the maintainer `josecelano` outside GitHub, in that session, on 2026-12-03, and link or cite that comment.
- Current-tree verification: Read comment 7385042131 with `gh-bot api repos/torrust/torrust-tracker/issues/comments/7385042131` (items 1 to 5); `grep -n "7385042131" docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md` lists the pointers.
- Resolution reference: docs(issues): point the announce ip decisions at the comment that records them
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788268533

### F15 - T2 depends on work that has no reference

- PR number: 3142
- Source review ID: 6172904604
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787055621
- Concern: "a separate session (no issue yet) is writing an ADR on how ADRs are patched" names no issue, pull request or path.
- Solution: The dependency now has a reference: PR #3165 (open, not merged), whose spec "Record how the repository maintains ADRs (amend in place or supersede)" plans the root ADR. The section "In-place amendment or a new ADR" and the T2 row link it. The ADR's own path is not cited: the spec of PR #3165 does not fix it yet.
- Current-tree verification: `gh-bot pr view 3165 --repo torrust/torrust-tracker --json title,state,files` shows the open PR and its spec `docs/issues/drafts/maintain-adrs-by-amending-or-superseding/ISSUE.md`; read the dependency paragraph and T2 of `docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md`.
- Resolution reference: docs(issues): link the ADR maintenance spec that T2 of the announce ip spec depends on
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788269139

### F16 - Step 10 of the migration guide does not describe the same order

- PR number: 3142
- Source review ID: 6172904604
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787055642
- Concern: The guide's precedence list puts `network.external_ip` for a loopback connection before the right-most `X-Forwarded-For` address; the code does the reverse, so the guide is a further stale statement.
- Solution: Verified: `resolve_remote_client_addr` takes the right-most `X-Forwarded-For` address when the reverse proxy mode is on, and `external_ip_for_loopback_connection` replaces only an address that is itself loopback; step 10 lists `external_ip` (its step 2) before `X-Forwarded-For` (its step 3). Background drops "describes the same order" and states both orders; the Scope bullet of step 10 and T4 add the precedence list as a further stale statement.
- Current-tree verification: Read `resolve_remote_client_addr` (`packages/http-protocol/src/v1/services/peer_ip_resolver.rs` line 34), `select_peer_ip_with_policy` and `external_ip_for_loopback_connection` (`packages/http-core/src/services/announce.rs` lines 274 to 302), and lines 351 to 381 of `packages/configuration/docs/migrate-v2-to-v3.md`.
- Resolution reference: docs(issues): add the migration guide's peer address precedence to the stale ip statements
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788269823

### F17 - One scope bullet still says "connection IP"

- PR number: 3142
- Source review ID: 6172904604
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787055656
- Concern: "including `ip=` (empty) falling back to the connection IP" was not updated with the table and AC1.
- Solution: The bullet was rewritten by the spec commit pushed after the review, when the empty `ip=` was decided to be rejected; it now says "including an empty `ip=` rejected under both policies and a literal with the option off". No further change.
- Current-tree verification: `grep -n "connection IP" docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md` finds only the ADR quote in Background, the 2026-07-16 Decision History row (the old ADR's behavior) and AC1 (the first case of the resolved client address); the Scope bullet reads "including an empty `ip=` rejected under both policies".
- Resolution reference: docs(issues): reject an empty announce ip in the ip ADR alignment spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788270682

### F18 - The processing log cites branch commits by id

- PR number: 3142
- Source review ID: 6172904604
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787055670
- Concern: The commit-id check of `open-pull-request` reports five PR-branch ids in the Processing Log.
- Solution: The log is append-only, and the commit-id check forbids PR-branch ids in a review audit. Least rewriting: in the entries of 14:39, 14:51, 14:55, 15:00 and 15:05 UTC only the five ids were replaced, each with its commit's subject, and a correction entry appended at 16:49 UTC names the edit. New entries name heads by subject or by forge item.
- Current-tree verification: The commit-id check of `open-pull-request` (run from the repository root against `torrust/develop`) prints nothing after this round's commits.
- Resolution reference: docs(pr-reviews): name the PR 3142 heads by subject in the processing log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788271294

### F19 - This Solution still states the claim that a later entry corrects

- PR number: 3142
- Source review ID: 6172904604
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787055686
- Concern: The F6 Solution keeps "`ip=localhost` and `ip=example.com` were rejected under both policies" with no pointer to the F13 correction.
- Solution: The sentence stays, followed by "(Corrected by review-finding:pr-3142-f13: `ip=example.com` was sent only to the default policy.)". Sweep: the F3 and F4 Solutions state the maintainer's decisions without a record; they get a pointer to PR comment 7385042131, and the F4 Solution a pointer to the reversal of its decision.
- Current-tree verification: Read the F6, F3 and F4 detail entries of this record.
- Resolution reference: docs(pr-reviews): point the F6 solution of PR 3142 at its F13 correction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788271920

### F20 - The Decision History cites a branch commit, and T2 copies it into the ADR

- PR number: 3142
- Source review ID: 6173912888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787850655
- Concern: "after both ACKs of head" followed by a PR-branch commit id (in the Decision History and the progress-log entry of 16:02) names a PR-branch commit, which T2 would copy into the ADR.
- Solution: Both places cite the `ACK` comments 7383261175 (da2ce7) and 7383669330 (josecelano) instead; the Decision History row also cites PR comment 7385042131, item 5. The 16:02 progress-log entry was edited in place for this only, and a later progress-log entry says so.
- Current-tree verification: The commit-id check prints nothing; `gh-bot api repos/torrust/torrust-tracker/issues/comments/<id>` shows both `ACK` comments naming that head.
- Resolution reference: docs(issues): cite the ACK comments instead of a branch commit in the announce ip history
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788272514

### F21 - 3.0.0 has a release tag, and that release did not read `ip`

- PR number: 3142
- Source review ID: 6173912888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787850681
- Concern: "3.0.0 is not released, so no released version changes behavior" is wrong: the tag `v3.0.0` exists and its HTTP announce parser declares no `ip` parameter.
- Solution: The risk sentence is replaced by a new risk: clients of the released `v3.0.0` that send `ip` (any value, empty or not, not read there) are refused after `3820989e6` and this issue for an empty or non-literal value, and for a valid literal with the default configuration. The Decision History starts with a `v3.0.0` row, which also says when `develop` first read a peer-address parameter (`peer_addr`, commit `a3172b12f`, 2026-07-14, renamed `ip` in `3de7341d6`). Scope and T4 require step 10 of the migration guide to state the change; open question 7 asks the maintainer whether it changes his decisions, open question 8 whether the next release notes state it too (the repository keeps no tracked release notes). The decisions are unchanged.
- Current-tree verification: `git tag -l 'v3*'` lists `v3.0.0`, an annotated tag of 2024-10-02 ("release: version v3.0.0"); `git show v3.0.0:src/servers/http/v1/requests/announce.rs` declares the parameters `info_hash`, `peer_id`, `port`, `downloaded`, `uploaded`, `left`, `event`, `compact` and `numwant`, and `TryFrom<Query> for Announce` reads only those. `git log -S'const PEER_ADDR' torrust/develop` gives `a3172b12f` and `3de7341d6`; `git merge-base --is-ancestor a3172b12f v3.0.0` fails.
- Resolution reference: docs(issues): state the announce ip change against the released v3.0.0
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788273038

### F22 - The date and the commit of the #2842 row name different events

- PR number: 3142
- Source review ID: 6173912888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4787850689
- Concern: The row gives 2026-11-14 (the merge of PR #2851) with the ADR commit `30af1a1ef`.
- Solution: The row names one event: the #2842 ADR merged into `develop` with PR #2851 on 2026-11-14, merge commit `2e64dff3a`.
- Current-tree verification: `gh-bot pr view 2851 --json mergedAt,mergeCommit` gives 2026-11-14T22:54:12Z and merge commit `2e64dff3a`; `git merge-base --is-ancestor 2e64dff3a torrust/develop` succeeds.
- Resolution reference: docs(issues): date the inbound tolerance ADR row by the merge of PR 2851
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788273591

### F23 - The decision pointer also covers the reversal

- PR number: 3142
- Source review ID: 6173912888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6173912888
- Concern: Review-body assertion: the record holds the maintainer's `ACK` 7383669330 of a head that kept the empty fallback, and no comment that records the reversal. Same change as F14.
- Solution: PR comment 7385042131 records the reversal (item 5); the Decision section's reversal paragraph and open question 3 point at it (F14), and the reversal row of the Decision History cites it (F20). The PR description, which named the ACKed head by id and said open questions 4 and 6 remain, was corrected; the review-body reply states it.
- Current-tree verification: `grep -n "7385042131" docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md`; read item 5 of comment 7385042131.
- Resolution reference: docs(issues): point the announce ip decisions at the comment that records them
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7385770700

### F24 - The spec concludes that a client sending an empty `ip=` also sends `numwant=` and `event=`

- PR number: 3142
- Source review ID: 6174510541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788319838
- Concern: Background said a client covered by the #1987 rationale "would also send `numwant=` and `event=`", and the Decision History row of the reversal said such a client "would already fail on `numwant=` or `event=`". A client can send an empty `ip=` with a non-empty `numwant` and no `event`; the quoted rationale does not establish the conclusion.
- Solution: Background, the Decision section and the Decision History row of the reversal say what the evidence shows: read literally, the #1987 reason describes a client that sends every known parameter name with an empty value where it has none, and such a client fails today on any announce where it sends `numwant=` or `event=`; a client that sends only an empty `ip=` is possible, and none is known. The libtorrent source evidence that the session owning the pull request gathered is recorded in Background by the separate commit "docs(issues): record the maintainer's answers to open questions 7 and 8 of the announce ip spec". Sweep: the PR description, the decisions comment 7385042131 and the earlier replies of the bot hold no such conclusion (`gh-bot api` listing of the bot's review and conversation comments, filtered for `numwant`, `event=`, `would also` and `already fail`, returned only comment 7385042131, whose item 5 says only that the #1987 reason names no client); the progress-log entry of 16:02 UTC, the evidence file and this record (outside this entry) do not state it.
- Current-tree verification: `grep -n "numwant=\|event=" docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md` after the fix; read the parameter table in Background against `packages/http-protocol/src/v1/requests/announce.rs`.
- Resolution reference: docs(issues): limit the announce ip conclusion about #1987 clients to what the parser shows
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4789210870

### F25 - M1a and M1b do not isolate the peer of each manual case

- PR number: 3142
- Source review ID: 6174510541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788319854
- Concern: If every announce of M1a and M1b reuses one announce identity, the accepted absent-`ip` case stores a peer before the empty-`ip` case runs, so "no peer stored" for a rejected case cannot be checked.
- Solution: M1a and M1b require a fresh announce identity for each case (a distinct `info_hash`, or a distinct `peer_id` and port) or a cleared store, and read the stored peers of each rejected case's torrent, which must hold none. The notes say so. Sweep of the evidence file: V1 used its own info hash for every step (`a1` to `a7`, `b1` to `b4`), so no step shared a torrent with an earlier one, but it read the stored peer only for accepted steps ("not read" for the rejected ones); no statement there claims that a rejected announce stored no peer. Its Coverage paragraph now states both facts. No new run was made.
- Current-tree verification: In `manual-verification-evidence.md`, the V1 script calls `announce` with a distinct hex byte per step and `peers` only after A1, A2, B1 and B4; the Observed Result table says "not read" for A3 to A7, B2 and B3. Read the M1a and M1b rows and the notes of the spec.
- Resolution reference: docs(issues): isolate the peer of each manual announce ip case
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4789211702

### F26 - The round 4 rows say RESOLVED with pending reply URLs

- PR number: 3142
- Source review ID: 6174510541
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4788319861
- Concern: On the reviewed head, F14 to F22 were `RESOLVED` while their reply URLs were pending and the last log entry said no reply was posted.
- Solution: Already fixed on the current tree by the commit pushed after the reviewed head: the nine reply URLs are recorded and the log entry of 16:59 UTC records the replies, the resolutions and the refresh. No further change.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/comments/<id>` for each recorded reply (4788268533 to 4788273591) shows a `josecelano-bot` comment whose `in_reply_to_id` is the source comment of its row (4787055597 to 4787850689), posted 16:58:28 to 16:58:50 UTC; a GraphQL query of the review threads shows those nine threads `isResolved: true`. This thread was already resolved when it was read in this round (`viewerCanResolve: false`).
- Resolution reference: docs(pr-reviews): record the round 4 reply URLs of PR 3142
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4789212436

### F27 - The #1987 conclusion names `numwant=`, which the reading does not show

- PR number: 3142
- Source review ID: 6174874899
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6174874899
- Concern: Review-body assertion, raised on the head before the round 5 fix of F24: a client that emits every parameter name with an empty value where the value does not apply sends `event=` on an interval announce, which is refused today; it does not follow that it sends `numwant=`, which usually has a value. Narrow the sentence and its Decision History cell to `event=` before T2 copies them into the ADR. Same concern as F24.
- Solution: The round 5 fix of F24 still said such a client "fails on any announce where it sends `numwant=` or `event=`". Background, the Decision section and the Decision History row of the reversal now say: on a regular announce (no `started`, `stopped` or `completed` event) such a client has no event to give, so it sends `event=`, which the parser rejects, and it already fails on every regular announce; the reading does not show that it sends `numwant=`. The Background sentence adds that the libtorrent source recorded below sends neither an empty `ip=` nor `event=`, which is what that section states. A progress-log entry of the spec records the change. The F24 entry is kept as written.
- Current-tree verification: `grep -n "numwant" docs/issues/drafts/align-ip-adr-with-rejecting-code/ISSUE.md` lists only the empty-parameter table row, the new Background sentence that says the reading does not show `numwant=`, the parameter list of the `v3.0.0` Decision History row, and the progress-log entries of rounds 5 and 6; `Event::from_str` in `packages/http-protocol/src/v1/requests/announce.rs` parses only `started`, `completed`, `stopped` and `empty`; the libtorrent bullets of Background say it never sends an empty `ip=` and never sends `event=`.
- Resolution reference: docs(issues): narrow the announce ip conclusion about #1987 clients to event=
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7393027222

### F28 - M1 should give each announce its own info hash

- PR number: 3142
- Source review ID: 6174874899
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6174874899
- Concern: Review-body assertion, raised on the head before the round 5 fix of F25: M1a and M1b should give each announce its own info hash, as V1 did; with one torrent for every case, the peer stored by the absent case hides whether the empty case stored one. Same concern as F25.
- Solution: The round 5 fix of F25 allowed a distinct `info_hash` or a distinct `peer_id` and port, which still lets cases share a torrent (F29). M1a now gives each case its own `info_hash` (as V1 did) or clears the store before each case, and says why a distinct `peer_id` and port is not enough; M1b refers to it and adds that its info hashes are not shared with M1a.
- Current-tree verification: Read the M1a and M1b rows of the spec; `grep -rn "fresh announce identity\|distinct .peer_id" docs/issues/drafts/align-ip-adr-with-rejecting-code` finds only the M1a sentence that rejects the alternative and the progress-log entries of rounds 5 and 6.
- Resolution reference: docs(issues): give each manual announce ip case its own info hash
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7393027222

### F29 - M1a and M1b let a rejected case reuse a torrent that already holds a peer

- PR number: 3142
- Source review ID: 6175709078
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4789272809
- Concern: M1a and M1b accept "a distinct `peer_id` and port" on the same `info_hash` as a fresh identity, but expect each rejected case's torrent to hold no peer; the peer of an earlier accepted case stays in that torrent, so a correct rejection reads as a failure. The F25 entry of this record describes the same procedure.
- Solution: The round 5 fix of F25 introduced the inconsistency. Of the two ways the reviewer offered, the spec keeps the "its torrent holds no peer" check and drops the alternative: each case gets its own `info_hash` (as V1 did), or the store is cleared before each case; M1a says a distinct `peer_id` and port on a shared `info_hash` is not enough. The F25 entry is kept as written: its Solution states the round 5 procedure, and this entry corrects it (review-finding:pr-3142-f29). Sweep: `manual-verification-evidence.md` states no such procedure (its Coverage paragraph records what V1 ran: its own info hash per step, one `peer_id` and port for all), so it is unchanged; the F25 reply (https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4789211702) states the alternative and gets a correction reply in its thread (F30).
- Current-tree verification: Read the M1a and M1b rows of the spec; `grep -rn "fresh announce identity\|distinct .peer_id" docs/issues/drafts/align-ip-adr-with-rejecting-code` finds only the M1a sentence that rejects the alternative and the progress-log entries of rounds 5 and 6.
- Resolution reference: docs(issues): give each manual announce ip case its own info hash
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4791861530

### F30 - The F25 thread: M1a still allows a shared `info_hash`

- PR number: 3142
- Source review ID: 6175793931
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6175793931
- Concern: The finding is the follow-up comment https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4789339490 in the resolved F25 thread; as for F13, the Source URL is the review, which the validator maps. It accepts the V1 coverage note, says M1a still allows a new `peer_id` and port with the same `info_hash` while expecting no peer, and asks for a fresh `info_hash` or a cleared store. Same change as F29.
- Solution: Fixed by the F29 change.
- Current-tree verification: As F29. The F25 thread was resolved when read in this round (`viewerCanResolve: false`).
- Resolution reference: docs(issues): give each manual announce ip case its own info hash
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4791862106

### F31 - One gap: M1a and M1b accept a distinct `peer_id` and port

- PR number: 3142
- Source review ID: 6176039561
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3142#pullrequestreview-6176039561
- Concern: Review-body assertion ("One gap"): M1a and M1b accept a distinct `peer_id` and port and expect every rejected case's torrent to hold no peer, so a correct rejection reads as a failure and the rows' own purpose is not met; the matching audit Solution (F25) repeats the alternative. Same change as F29.
- Solution: Fixed by the F29 change; the F25 entry is corrected by F29 rather than rewritten.
- Current-tree verification: As F29.
- Resolution reference: docs(issues): give each manual announce ip case its own info hash
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7393027222

## Processing Log

- 2026-12-03 14:32 UTC - Started audit for round 1: da2ce7 review 6166103041 (APPROVED) with nine inline findings (F1 to F9) and one review-body Nit (F10). The five spec commits of this round were made before this record; no reply was posted yet.
- 2026-12-03 14:39 UTC - The six commits were pushed by the second `git-bot-push` run, before the description edit (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 1 of PR 3142"); its first run stopped in the pre-push hook at the test `it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails` (`AddrInUse`), which passed when rerun alone. Then the PR description was edited (14:38:03 UTC), the nine threads were replied to (14:38:10 to 14:38:31 UTC), the F10 conversation reply was posted (14:38:37 UTC), and the nine threads were resolved; each mutation returned `isResolved: true`. `validate-audit-record.py` was not run by this agent: it calls plain `gh`, the maintainer's identity.
- 2026-12-03 14:51 UTC - Started round 2: `coderabbitai[bot]` review 6172063583 (COMMENTED, on the head commit "docs(pr-reviews): record the round 1 reply URLs of PR 3142") with two inline Minor findings (F11, F12); both verified against the current tree and fixed in one commit each. No reply was posted yet.
- 2026-12-03 14:55 UTC - The two fix commits and the round 2 audit commit were pushed by one `git-bot-push` run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 2 of PR 3142"). Then the F11 and F12 threads were replied to (14:54:53 and 14:54:55 UTC) and resolved; each mutation returned `isResolved: true`, and a refresh showed 0 unresolved threads. `validate-audit-record.py` was not run by this agent: it calls plain `gh`, the maintainer's identity.
- 2026-12-03 15:00 UTC - Started round 3: `coderabbitai[bot]` review 6172294333 (COMMENTED, on the head commit "docs(pr-reviews): record the round 2 reply URLs of PR 3142"), whose only content is the reply 4786596856 in the resolved F11 thread: one new finding (F13), verified against the current tree and fixed in one commit. The sweep found the same claim in the F6 Solution of this record and in the F6 reply; F13 corrects both. No reply was posted yet.
- 2026-12-03 15:05 UTC - The F13 fix commit and the round 3 audit commit were pushed by one `git-bot-push` run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 3 of PR 3142"). Then the F11 thread got the F13 reply (15:05:06 UTC) and the F6 thread a correction reply (https://github.com/torrust/torrust-tracker/pull/3142#discussion_r4786689260, 15:05:08 UTC). Both threads were already resolved and stayed resolved after the replies; a refresh showed 0 unresolved threads. `validate-audit-record.py` was not run by this agent: it calls plain `gh`, the maintainer's identity.
- 2026-12-03 15:10 UTC - Correction: the Source URL of F13 was changed from the follow-up comment (discussion_r4786596856) to its review URL (pullrequestreview-6172294333), because the validator maps a reply to the first comment of its thread; the comment URL stays in the Concern. `validate-audit-record.py` then exited 0 with 13 rows and 0 failures, run as the bot by the PR-owning session.
- 2026-12-03 16:49 UTC - Correction (review-finding:pr-3142-f18): the entries of 14:39, 14:51, 14:55, 15:00 and 15:05 UTC were edited in place, only to replace the abbreviated PR-branch commit id of each head they name with that commit's subject ("docs(pr-reviews): audit review round 1 of PR 3142", "docs(pr-reviews): record the round 1 reply URLs of PR 3142", "docs(pr-reviews): audit review round 2 of PR 3142", "docs(pr-reviews): record the round 2 reply URLs of PR 3142" and "docs(pr-reviews): audit review round 3 of PR 3142"). The commit-id check of `open-pull-request` forbids PR-branch commit ids in a review audit, and the Processing Log is append-only; replacing only the ids is the least rewriting that makes the check pass. No other text of those entries changed.
- 2026-12-03 16:52 UTC - Round 4: da2ce7 reviews 6172904604 (submitted 2026-12-03 15:30:23 UTC on the head `ACK`ed in comments 7383261175 and 7383669330, now DISMISSED) and 6173912888 (COMMENTED, 16:27:25 UTC, on the head "docs(issues): record the decision history of the announce ip behavior"), processed together from 16:30 UTC. Late start: review 6172904604 was missed when it arrived, because the poller of the session that owns the pull request had timed out two minutes earlier; its six threads had no reply, no audit row and no resolution, and two spec commits were pushed after it before it was processed. Findings F14 to F23 verified against the current tree; F17 was already fixed by one of those two commits. Fix commits made: one per finding (F18 and F19 in this record), one commit for the maintainer's answers to open questions 4 and 6, and one linking PR #3167 for open question 6. Sweep: the F3 and F4 Solutions get pointers to PR comment 7385042131; the earlier replies hold no PR-branch commit id; the PR description repeats the branch id and the open questions, and is corrected after the push. No reply was posted yet.
- 2026-12-03 16:59 UTC - The round 4 commits (twelve: ten fix or answer commits and two audit commits) were pushed by one `git-bot-push` run, whose pre-push hook passed on the first run (`git ls-remote` then showed the head commit "docs(pr-reviews): drop the branch commit id quoted in the F20 concern of PR 3142"). The commit-id check of `open-pull-request` printed nothing before the push. Then the nine threads of F14 to F22 were replied to (16:58:28 to 16:58:50 UTC), the PR description was edited (16:59:00 UTC) to drop the branch commit id, the round 1 pointer and the stale open-question line, the review-body reply for F23 was posted (16:59:04 UTC), and the nine threads were resolved; each mutation returned `isResolved: true`, and a refresh showed 0 unresolved threads. `validate-audit-record.py` was not run by this agent: it calls plain `gh`; the PR-owning session runs it.
- 2026-12-03 18:02 UTC - Round 5: `coderabbitai[bot]` review 6174510541 (COMMENTED, 17:02:23 UTC, on the head "docs(pr-reviews): drop the branch commit id quoted in the F20 concern of PR 3142") with three inline Minor findings (F24 to F26), verified against the current tree. F24 and F25 fixed in one commit each; F26 was already fixed by the commit "docs(pr-reviews): record the round 4 reply URLs of PR 3142", and its thread was already resolved when read. Also committed: the maintainer's answers to open questions 7 and 8 with the libtorrent evidence, and the fixes found by a re-read of the whole spec. No reply was posted yet.
- 2026-12-03 18:09 UTC - The five round 5 commits were pushed by one `git-bot-push` run, whose pre-push hook passed on the first run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 5 of PR 3142"). The commit-id check of `open-pull-request` printed nothing before the push. Then the maintainer's answers to open questions 7 and 8 were recorded in PR comment https://github.com/torrust/torrust-tracker/pull/3142#issuecomment-7387631554 (18:06:59 UTC), the F24, F25 and F26 threads were replied to (18:07:09 to 18:07:15 UTC), the F24 and F25 threads were resolved (each mutation returned `isResolved: true`; the F26 thread was already resolved), a refresh showed 0 unresolved threads, and the PR description was edited (18:07:33 UTC) for the answered open questions and the round 5 validation. The spec pointer to that comment is committed separately ("docs(issues): point the announce ip spec at the comment that records answers 7 and 8"). `validate-audit-record.py` was not run by this agent: it calls plain `gh`; the PR-owning session runs it.
- 2026-12-03 21:31 UTC - Round 6, approved by the maintainer: da2ce7 review 6174874899 (17:22:55 UTC, now DISMISSED; two body assertions, F27 and F28, both re-raises of round 5 findings), `coderabbitai[bot]` review 6175709078 (18:11:33 UTC, one inline finding, F29), `coderabbitai[bot]` review 6175793931 (18:16:51 UTC, a reply in the resolved F25 thread, F30) and da2ce7 review 6176039561 (18:32:59 UTC, APPROVED, one body assertion, F31), all verified against the current tree. Correction (review-finding:pr-3142-f29): the round 5 fix of F25 introduced the inconsistency that F29, F30 and F31 report: it allowed a distinct `peer_id` and port on a shared `info_hash`, while the rows expect each rejected case's torrent to hold no peer. The F25 entry and its reply are kept as written; F29 records the correction, the spec drops the alternative, and the F25 thread gets a correction reply. F27 completes the round 5 fix of F24, which still named `numwant=`; the F24 entry is kept as written. Fix commits made: "docs(issues): narrow the announce ip conclusion about #1987 clients to event=" (F27) and "docs(issues): give each manual announce ip case its own info hash" (F28 to F31). `manual-verification-evidence.md` states no such procedure and is unchanged. No reply was posted yet.
- 2026-12-03 21:35 UTC - The three round 6 commits were pushed by one `git-bot-push` run, whose pre-push hook passed on the first run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 6 of PR 3142"). Then the F29 thread was replied to (21:35:34 UTC), the F25 thread got the F30 correction reply (21:35:36 UTC), the da2ce7 review bodies got the conversation reply for F27, F28 and F31 (21:35:47 UTC), and the F29 thread was resolved (the mutation returned `isResolved: true`; the F25 thread was already resolved); a refresh showed 0 unresolved threads of 24. Before this audit commit, `validate-audit-record.py`, run as the bot, reported only the pending F29 reply URL.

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
