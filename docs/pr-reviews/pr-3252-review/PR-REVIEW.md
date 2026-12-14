---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3252 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3252.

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

One row for each independent concern, from the inline comments of CodeRabbit review 6328135522 (round 1, F1 to F5) and from CodeRabbit review 6329532374, a reply on the F5 thread (round 2, F6).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3252-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3252-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3252-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3252-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3252-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3252-f6 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F5 | FIXED | RESOLVED |

## Finding Details

### F1 - The reproduction was not recorded before review

- PR number: 3252
- Source review ID: 6328135522
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4911056221
- Concern: The fix-bug skill wants the reproduction recorded before maintainer review, but T1 deferred it and the issue folder had no evidence file.
- Solution: Reproduced the unbounded read with a local server streaming 1 GiB and recorded it as V1 in the new `manual-verification-evidence.md` (peak memory 1.07 GB; the failure path then aborted asking for 72 times the body, added as Q6). T1 now covers only the UDP buffers; the recheck is V2.
- Current-tree verification: The evidence file exists in `docs/issues/drafts/bounded-http-response-read/` with V1 DONE; the M1 row in the spec cites it.
- Resolution reference: docs(issues): record the reproduction and fix the review findings of the bounded HTTP read spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4912134014

### F2 - The red test, the fix and the green recheck were one task

- PR number: 3252
- Source review ID: 6328135522
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4911056232
- Concern: T2 combined the red and green runs; fix-bug wants a recorded red test, then the fix, then green plus recheck as separate tasks.
- Solution: Split into T2 (red regression test), T3 (fix: the helper), T5 (fix: the callers) and T6 (green run, like-for-like recheck, AC review); T4 is the decoder pin; commit points updated.
- Current-tree verification: The Implementation Plan and Commit Points tables of the spec list T1 to T6 with those roles.
- Resolution reference: docs(issues): record the reproduction and fix the review findings of the bounded HTTP read spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4912134627

### F3 - The decoder test did not observe allocation

- PR number: 3252
- Source review ID: 6328135522
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4911056240
- Concern: The T3 decoder test only checked the end-of-stream error, which a decoder that allocated from the declared length would also return, so it would not protect AC3.
- Solution: The test now runs under a counting global allocator and asserts the largest single allocation stays far below the declared length (own integration-test binary); AC3, finding 4, the test strategy and the risks say so.
- Current-tree verification: The Regression Test Strategy, AC3, finding 4 and Risks sections of the spec describe the allocation-observing test.
- Resolution reference: docs(issues): record the reproduction and fix the review findings of the bounded HTTP read spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4912135181

### F4 - An oversized non-success response never reaches the body read

- PR number: 3252
- Source review ID: 6328135522
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4911056252
- Concern: An oversized non-success response returns `UnsuccessfulResponse` before any body is read, so AC1's limit error cannot apply to it.
- Solution: Scope now says responses with a non-success status are outside AC1 because no body is read, citing `packages/tracker-client/src/http/client/mod.rs` and the checker; AC1 is limited to bodies the client reads.
- Current-tree verification: Out of Scope and AC1 in the spec; `Client::announce` returns `unsuccessful_response` before the caller reads the body (read at the current tree).
- Resolution reference: docs(issues): record the reproduction and fix the review findings of the bounded HTTP read spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4912135750

### F5 - AC1 could be read as rejecting a body of exactly the limit

- PR number: 3252
- Source review ID: 6328135522
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4911056269
- Concern: AC1 said the read stops at the limit, which a literal reader may take as rejecting a body of exactly the limit or accepting a truncated one.
- Solution: AC1 now says the client retains at most `limit` body bytes, may read further to detect the overflow, fails at the first byte beyond the limit, and accepts a body of exactly `limit` bytes.
- Current-tree verification: AC1 in the spec has that wording.
- Resolution reference: docs(issues): record the reproduction and fix the review findings of the bounded HTTP read spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4912136313

### F6 - The regression test strategy still said the helper must not read past the limit

- PR number: 3252
- Source review ID: 6329532374
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3252#pullrequestreview-6329532374
- Concern: In its reply comment 4912152045 on the F5 thread (a reply is not a thread root, so the row cites its review), CodeRabbit noted that after the AC1 fix, line 149 (Regression Test Strategy) still said the helper must not read past the limit, and the T2 row said the read stops past the limit, both conflicting with AC1, which lets the client read one byte further to detect the overflow.
- Solution: Both lines now say at most the limit's bytes are retained, the read stops at the first byte beyond the limit, and a body of exactly the limit is accepted.
- Current-tree verification: `grep -n "past the limit" docs/issues/drafts/bounded-http-response-read/ISSUE.md` prints only the progress-log entry that quotes the old wording; the Regression Test Strategy and the T2 row carry the AC1 wording.
- Resolution reference: docs(issues): [#3207] align the bounded HTTP read test strategy with AC1
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3252#discussion_r4912543229
