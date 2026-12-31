---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3443 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3443.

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
| F1 | review-finding:pr-3443-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3443-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3443-f3 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3443-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3443-f5 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3443-f6 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3443-f7 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3443-f8 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3443-f9 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3443-f10 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3443-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3443-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3443-f13 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3443-f14 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3443-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3443-f16 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3443-f17 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F18 | review-finding:pr-3443-f18 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F19 | review-finding:pr-3443-f19 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3443-f20 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F21 | review-finding:pr-3443-f21 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The reproduction commands stop early when run from a terminal

- PR number: 3443
- Source review ID: 6561759323
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5099234944
- Concern: The reproduction steps do not say that the output has to be redirected. Run directly in a terminal, the commands end with `tty_refusal` and exit code 2 before any request is sent. Recorded exit codes should be those of `tracker_client`, not of a downstream command.
- Solution: The "Environment and Prerequisites" section of the evidence file now says that the output has to go to a pipe or a file, that the recorded runs were piped to `tee`, whose exit codes are not the recorded ones, and how to repeat one command by hand.
- Current-tree verification: With `script` providing a terminal, `tracker_client http announce` printed `tty_refusal` and exited with 2; the form now documented, run the same way against the stand-in tracker, exited with 1 and printed `unrecognized_response`.
- Resolution reference: docs(issues): say that the reproduction commands need their output piped
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5099306015

### F2 - The goal promises more for the checker than the plan delivers

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107557433
- Concern: The checker decodes only the non-compact type, as Q5 of #3207 left it, but the goal covers every announce response for both commands and nothing excludes compact replies.
- Solution: The goal, step 3 of the background, "Out of Scope", AC5 and V2 of the evidence limit the checker to non-compact responses.
- Current-tree verification: `check_http_announce` calls `serde_bencode::from_bytes::<DeserializedNormal>` only; the closed #3207 specification says the same in Q5 and in "Out of Scope".
- Resolution reference: docs(issues): limit the announce check of the checker to non-compact responses
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107927940

### F3 - Finding F9 of issue #3192 is not in its specification

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107557440
- Concern: The draft cites finding F9 of #3192, but the findings register on `develop` ends at F8.
- Solution: The background and the references say that the row is on the unmerged branch of slice S3 and that this specification is the record of the finding; the progress log has a correcting entry.
- Current-tree verification: The register of the #3192 specification on `develop` ends at F8. The tree cannot show the row of F9: it is on the branch of slice S3, which is only in the author's local checkout.
- Resolution reference: docs(issues): say where finding F9 of the announce optional keys is recorded
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107928328

### F4 - The order with #3192 is decided in the draft

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107557447
- Concern: "Whichever merges second adapts" settles an order that engineering policy 10 gives to the maintainer, and describes tests that are not in the tree.
- Solution: Question Q4 asks the maintainer for the order, with the default of the policy as the other option; the risk entry points to it.
- Current-tree verification: Policy 10 of `AGENTS.md` says to ask the maintainer when a known bug concerns the files and no fix is in progress.
- Resolution reference: docs(issues): ask the maintainer for the order of the announce fix and issue 3192
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107928659

### F5 - A fourth type carries the compact output

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: `CompactAnnounceOutput` must change with the three response types to compile.
- Solution: Q1 and the scope name it.
- Current-tree verification: `unified/http.rs` declares the three keys of `CompactAnnounceOutput` as `u32` and fills them from the parsed response.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F6 - `Option` alone prints `null`

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: Q2 needs a skip attribute on `CompactAnnounceOutput` and `DeserializedNormal`.
- Solution: Q2 says so.
- Current-tree verification: The announce command serializes these two types to JSON, and neither has a skip attribute.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F7 - Decode-only tests stop guarding the server

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: Three checks only decode a reply, so they would no longer notice a server that drops the keys; the byte tests in `encoding.rs` would.
- Solution: The regression test strategy names the three checks and the byte tests as the guard.
- Current-tree verification: The three checks end in a successful decode; the tests of `encoding.rs` compare the whole response.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F8 - A peer without `peer id` is not mentioned

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: It stays refused, and the draft does not say so.
- Solution: Added to "Out of Scope" with the reason.
- Current-tree verification: `DictionaryPeer` declares `peer_id` without a default.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F9 - Scrape is excluded without a reason

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: The #672 specification names a public tracker that omits `downloaded`.
- Solution: "Out of Scope" gives the reason and cites #672.
- Current-tree verification: The closed #672 specification names the tracker and the missing field.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F10 - The real binary can be tested against a fixed reply in Rust

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: `serve_once` in `tests/output_contract.rs` could keep AC4 tested.
- Solution: The strategy, T4 and the acceptance table use new cases there; the stand-in is only for the manual runs.
- Current-tree verification: `serve_once` answers one request with a fixed body, and the compact response with every key has its test there.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F11 - The script calls itself by another name

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: The docstring says `fake_tracker.py`.
- Solution: It says `fake-tracker.py`.
- Current-tree verification: The file is `fake-tracker.py`.
- Resolution reference: docs(issues): correct the script name and the trailing spaces of the announce evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F12 - The disposable script names no retention owner

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: The issue template asks for one.
- Solution: The implementer of the issue owns the script.
- Current-tree verification: `docs/templates/ISSUE.md` and the `create-issue` skill ask for a retention owner.
- Resolution reference: docs(issues): name the types and the tests that the announce optional keys fix touches
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F13 - Two evidence lines end in a space

- PR number: 3443
- Source review ID: 6572198889
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6572198889
- Concern: Lines 44 and 48 of the evidence file.
- Solution: The spaces are removed.
- Current-tree verification: No line of the evidence file ends in a space.
- Resolution reference: docs(issues): correct the script name and the trailing spaces of the announce evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8250322458

### F14 - The plan does not require the review of the new tests

- PR number: 3443
- Source review ID: 6572666044
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107943183
- Concern: The plan adds tests, but it does not require the progressive test-development loop or a recorded prose-first Arrange-Act-Assert review.
- Solution: A "Test Development" part in the regression test strategy requires both, also for the cases that use `serve_once`; T2, T3 and T4 name the review.
- Current-tree verification: The `create-issue` skill and `docs/templates/ISSUE.md` ask for the loop and the recorded review in every plan that adds tests.
- Resolution reference: docs(issues): require the test review in the plan of the announce optional keys fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107987594

### F15 - A log entry records the fixes before they were made

- PR number: 3443
- Source review ID: 6572694498
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5107967226
- Concern: The entry of 09:30 UTC says that all findings were fixed, but the last fix commit is later.
- Solution: A new entry corrects it, and the entry of 09:43 UTC with the same mistake; the log is append-only, so the entries stay.
- Current-tree verification: `git log` gives 09:34:23 UTC for the last fix of F2 to F13 and 09:43:04 UTC for the fix of F14.
- Resolution reference: docs(pr-reviews): correct the times of two entries in the review log of PR #3443
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5108038023

### F16 - The reasons for the proposed order cannot be checked

- PR number: 3443
- Source review ID: 6573049009
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5108256527
- Concern: Q4 rests on tests in a branch that a reader cannot reach, and does not cite the rule of the #3192 specification that gives the default order. Row F3 of this audit gives the branch as current-tree verification.
- Solution: Q4 names the branch, says that it is local, marks the recommendation as an exception and cites both rules. The verification of F3 is corrected.
- Current-tree verification: `git ls-remote` of the fork does not list the branch; step 3 of "Findings During Implementation" says that bugs and security findings go first.
- Resolution reference: docs(issues): give the maintainer the full reasons for the order of the announce fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#discussion_r5108293339

### F17 - No task says that the fix may wait for slice S3

- PR number: 3443
- Source review ID: 6573049009
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6573049009
- Concern: If Q4 is answered as proposed, the fix waits, but T2 names no dependency.
- Solution: T2 depends on T1 and, in that case, on the merge of slice S3.
- Current-tree verification: T2 had no dependency in its row.
- Resolution reference: docs(issues): plan the order and the checker test of the announce optional keys fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8251392468

### F18 - AC5 has only manual evidence

- PR number: 3443
- Source review ID: 6573049009
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6573049009
- Concern: One case with `serve_once` could assert the announce result of `check`.
- Solution: The strategy, T4 and the acceptance table have that case.
- Current-tree verification: The checker announces before it scrapes, and `serve_once` answers the first request.
- Resolution reference: docs(issues): plan the order and the checker test of the announce optional keys fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8251392468

### F19 - The description gives only the proposal of Q4

- PR number: 3443
- Source review ID: 6573049009
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6573049009
- Concern: The default order is the reverse.
- Solution: The description says so.
- Current-tree verification: Read back from GitHub after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8251392468
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8251392468

### F20 - The checker is listed as a caller to update

- PR number: 3443
- Source review ID: 6573049009
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6573049009
- Concern: It discards the decoded value and needs no edit.
- Solution: The scope says so.
- Current-tree verification: `checks/http.rs` maps the decoded announce to `()`.
- Resolution reference: docs(issues): plan the order and the checker test of the announce optional keys fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8251392468

### F21 - The evidence stamp is older than the last change

- PR number: 3443
- Source review ID: 6573049009
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3443#pullrequestreview-6573049009
- Concern: The file changed again after its `last-updated-utc`.
- Solution: The stamp is updated.
- Current-tree verification: The stamp has the time of the commit of this fix.
- Resolution reference: docs(issues): plan the order and the checker test of the announce optional keys fix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3443#issuecomment-8251392468

## Processing Log

- 2026-12-30 14:39 UTC - Started processing the review of `greptile-apps[bot]` (6561759323): one finding, confirmed and fixed. CodeRabbit posted no review because its free limit was reached.
- 2026-12-30 14:43 UTC - Pushed the fix, replied to F1 and resolved its thread.
- 2026-12-31 09:30 UTC - Started processing the approving review of `da2ce7` (6572198889): three inline findings and nine in the review body, all confirmed and fixed in five commits. In this audit, F9 is a review finding, not finding F9 of issue #3192.
- 2026-12-31 09:38 UTC - Pushed the fixes, replied to F2, F3 and F4 and resolved their threads, and answered F5 to F13 in one conversation comment. The push makes the earlier `ACK` comments stale.
- 2026-12-31 09:43 UTC - Started processing the review of `coderabbitai[bot]` (6572666044): one finding, confirmed and fixed.
- 2026-12-31 09:47 UTC - Pushed the fix, replied to F14 and resolved its thread.
- 2026-12-31 09:51 UTC - Correction to two entries of 2026-12-31: at 09:30 UTC and at 09:43 UTC only the processing started. The last fix of F2 to F13 was committed at 09:34:23 UTC, and the fix of F14 at 09:43:04 UTC.
- 2026-12-31 09:54 UTC - Processed the review of `coderabbitai[bot]` (6572694498): pushed the correction, replied to F15 and resolved its thread.
- 2026-12-31 10:24 UTC - Started processing the second approving review of `da2ce7` (6573049009): one inline finding and five in the review body.
- 2026-12-31 10:28 UTC - All six are confirmed and fixed. Pushed the fixes, updated the description, replied to F16 and resolved its thread, and answered F17 to F21 in one conversation comment. Corrected the verification text of F3. The push makes the `ACK` of the previous head stale.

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
