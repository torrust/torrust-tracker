---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3182-review/PR-REVIEW.md. -->

# PR #3182 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3182.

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

One row for each independent concern, from CodeRabbit inline comments (round 1: review 6266375500, head `99940eda5`; round 2: review 6266863796, head `17594df9b`).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3182-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3182-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3182-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3182-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3182-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3182-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3182-f7 | coderabbitai[bot] | Minor | correctness | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F8 | review-finding:pr-3182-f8 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3182-f9 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - ISSUE.md rule 1 attributed to a repeat the specification does not forbid

- PR number: 3182
- Source review ID: 6266375500
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861299099
- Concern: The draft cited ADR rule 1 (a value the protocol does not allow) and rule 3 (a malformed value) for option A and B, but BEP 3 does not say whether a query key may repeat.
- Solution: The intro, the option table and recommendation 1 now say that the specification is silent, that rules 1 and 3 do not apply literally, and that option A is a policy choice that follows the intent of rule 1, justified by the pollution argument and the counter reasoning. The Bug-Fix Process classification says the same.
- Current-tree verification: Searched ISSUE.md for `rule 1`: every remaining mention says intent or policy reading; the table cells for A, B and C no longer say the choice follows or violates rule 1 as such.
- Resolution reference: docs(issues): address CodeRabbit findings on the repeated announce parameter spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861735249

### F2 - ISSUE.md maintainer stop did not precede the final test commit

- PR number: 3182
- Source review ID: 6266375500
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861299120
- Concern: The commit table let T4 (the contract test) be committed after the test design review, while the maintainer stop came only before final verification or the PR.
- Solution: The T4 row now says it is the final test increment and that the stop for maintainer review comes after the test design review and before its commit, final verification or the pull request.
- Current-tree verification: Read the commit table: the T4 row carries the stop; the paragraph under the table still says the stop is after the final increment, before final verification or a pull request, and does not contradict it.
- Resolution reference: docs(issues): address CodeRabbit findings on the repeated announce parameter spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861735708

### F3 - ISSUE.md relied on the draft counter of #3148 as a mitigation

- PR number: 3182
- Source review ID: 6266375500
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861299130
- Concern: PR #3148 merged a spec for the rejection counter, not an implementation, so the counter is not an available mitigation if this change lands first.
- Solution: The risk entry and item 4 of the recommendation now say the counter is a spec only with no implementation. The interim detection is stated from what V1 observed: the INFO `request` lines carry the full `uri`. M1 now records what the `request` and `response` lines show for a refused announce.
- Current-tree verification: Read the Risks section and recommendation item 4; checked `.tmp/dup-repro/tracker.log` of V1: nine `request` lines carry the `uri` (one contains `port=1111&port=2222`) and the `response` lines carry only the status. Also corrected an earlier statement of the evidence file that the log held no line for the requests.
- Resolution reference: docs(issues): address CodeRabbit findings on the repeated announce parameter spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861736179

### F4 - manual-verification-evidence.md did not contain the script and every raw reply

- PR number: 3182
- Source review ID: 6266375500
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861299144
- Concern: The evidence file said the script and replies were copied into it, but the request table was abridged, the raw replies covered only requests 1 and 2 (the second truncated), and the script lived only in the git-ignored `.tmp/dup-repro/`.
- Solution: The file now contains the complete `probe.sh` and the complete `probe.out` (all replies, untruncated), and the Preserving Verification Artifacts sentence says what is and is not copied (the tracker configuration is described under Setup, its file is not copied).
- Current-tree verification: Compared the two code blocks of the evidence file with `.tmp/dup-repro/probe.sh` and `probe.out`: same content.
- Resolution reference: docs(issues): address CodeRabbit findings on the repeated announce parameter spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861736679

### F5 - ISSUE.md gave the tracker version for the HTTP protocol package

- PR number: 3182
- Source review ID: 6266863796
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861707768
- Concern: The plan called `torrust-tracker-http-protocol` a `3.0.0-develop` package, but that is the tracker binary's version; the package declares `0.1.0`.
- Solution: The Where bullet now names the package as independently versioned, `0.1.0` in its `Cargo.toml`, and `3.0.0-develop` as the binary's version.
- Current-tree verification: `grep '^version' packages/http-protocol/Cargo.toml` prints `version = "0.1.0"`; the spec no longer applies `3.0.0-develop` to the package (remaining mentions are of the Cargo workspace's own version or the Decision History, which does not name it a package version).
- Resolution reference: docs(issues): address round 2 CodeRabbit findings on the repeated announce parameter spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861803044

### F6 - ISSUE.md promised release notes with no channel or task

- PR number: 3182
- Source review ID: 6266863796
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861707786
- Concern: The plan says the breaking change is noted for the release notes, but the package has no changelog and its release process creates no GitHub release, and no task records the notice.
- Solution: The notice channel is now the rustdoc of `get_param` (task T5, extended) and the pull request description; the spec says the version bump belongs to the package release, not to this issue.
- Current-tree verification: Read `docs/release-process/workspace-packages.md` (no GitHub release for a package; changelog only when the package keeps one) and `ls packages/http-protocol` (no changelog file); read the Where bullet, the T5 row and the Risks bullet of ISSUE.md: all three name the same channel.
- Resolution reference: docs(issues): address round 2 CodeRabbit findings on the repeated announce parameter spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861803531

### F7 - The Goal still stated the ADR as a literal requirement

- PR number: 3182
- Source review ID: 6266921807
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#pullrequestreview-6266921807
- Concern: A reply of the reviewer (comment 4861754379, inside review 6266921807) in the F1 thread; the row is anchored to the review because GitHub threads the answer under the F1 root comment: the Goal still said the ADR asks for rejection of a value the tracker would otherwise ignore, which omits the condition that the protocol disallows the value, and the F1 fix did not cover it.
- Solution: The Goal now says BEP 3 is silent and that the decision is a policy choice following the intent of the ADR; the sentence under the recommendation says it rests on the intent of rule 1.
- Current-tree verification: Searched ISSUE.md for `ADR` and `rule 1`: no remaining sentence presents rule 1 or 3 as literally applying to a repeated key. Sweep done for the same mistake: the F1 audit text was also checked.
- Resolution reference: docs(issues): state the repeated announce parameter goal as a policy choice
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4861969591

### F8 - The completeness guard looped over a hand-kept list

- PR number: 3182
- Source review ID: 6267432713
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4862163602
- Concern: A loop over a hand-maintained list does not detect a new extractor whose key is not added to the list, so the claim that the loop catches every new parameter does not hold.
- Solution: The design now names one authoritative set in `announce.rs`, built from the existing name constants, that the parser checks before any extractor and that the completeness test iterates. It states what no test catches (an extractor that reads a key outside the set and discards the error, or uses `get_param_vec`). P-10 says it covers exactly that set, P-11 pins the set to the ten names, and P-4 and P-5 follow from the up-front check.
- Current-tree verification: Read the "One place for the rule" bullet and rows P-4, P-5, P-10 and P-11 of ISSUE.md; `grep -n '^const' packages/http-protocol/src/v1/requests/announce.rs` lists the ten name constants the set is built from.
- Resolution reference: docs(issues): name one announce parameter set and make the red phase compile
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4862434457

### F9 - The red tests could not compile before the API change

- PR number: 3182
- Source review ID: 6267432713
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4862163626
- Concern: Q-1 and Q-2 expect `Ok(Some)` and `Ok(None)`, but `get_param` returns `Option` until T3, so the T2 tests would fail to compile, not fail on behavior.
- Solution: T2 now starts with API scaffolding and no behavior change (a `Result` that is always `Ok`, the error type and variant, the authoritative set, callers compiling), then adds the tests, which compile and fail on behavior. T3 only changes behavior.
- Current-tree verification: Read the T2 and T3 rows of the Implementation Plan in ISSUE.md.
- Resolution reference: docs(issues): name one announce parameter set and make the red phase compile
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3182#discussion_r4862434902

## Processing Log

- 2026-12-09 18:37 UTC - Started audit, before the first reply. Round 1: CodeRabbit review 6266375500 on head `99940eda5`, four inline findings.
- 2026-12-09 18:37 UTC - Review comment 6247657557 by `claude[bot]` (earlier, on head `cf382448c`) is not from a listed reviewer account and was not processed; the maintainer is told.
- 2026-12-09 18:42 UTC - Round 1 fixed in one commit, pushed, replies posted and threads F1 to F4 resolved; reply URLs recorded.
- 2026-12-09 18:42 UTC - Round 2: CodeRabbit review 6266863796 on head `17594df9b` (arrived while round 1 was processed), findings F5 and F6, fixed in a second commit.
- 2026-12-09 18:45 UTC - Round 2 pushed, replies to F5 and F6 posted and both threads resolved; reply URLs recorded.
- 2026-12-09 18:53 UTC - Round 3: CodeRabbit review 6266921807 (a reply in the F1 thread, on head `17594df9b`, posted after F1 was resolved): finding F7, a re-raise of F1 on the Goal. Fixed in a commit.
- 2026-12-09 18:57 UTC - Round 3 pushed and the reply to F7 posted in the F1 thread, which was already resolved; reply URL recorded.
- 2026-12-09 19:00 UTC - The validator failed on F7 (its reply sits on the F1 thread root, not on the reviewer's reply comment); F7's Source URL was changed to the review URL so the row is review-anchored. The previous push carried the failing form.
- 2026-12-09 19:30 UTC - Round 4: CodeRabbit review 6267432713 on head `67edc0a09`, findings F8 and F9; the maintainer said in the session to fix both. Fixed in one commit.
- 2026-12-09 19:34 UTC - Round 4 pushed, replies to F8 and F9 posted; GraphQL shows all eight threads resolved (the resolve command printed nothing for these two, so who resolved them was not established); reply URLs recorded.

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
