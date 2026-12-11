---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3227 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3227.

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

Review 6302721901 (`da2ce7`, an approval submitted 2026-12-11 16:50 UTC on the head `docs(issues): [#3219] record the implementation and its manual verification`) holds four inline findings, F1 to F4. The maintainer's `ACK` comment of 2026-12-11 16:47 UTC names the same head and holds no finding. Review 6303227298 (`da2ce7`, an approval submitted 2026-12-11 17:23 UTC on the head `docs(pr-reviews): [#3219] record the replies and resolutions of PR 3227 round 1`) holds one finding in its body (F5) and one inline finding (F6).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3227-f1 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3227-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3227-f3 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3227-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3227-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3227-f6 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Pin the 128-bit overrides and name the float case

- PR number: 3227
- Source review ID: 6302721901
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4890899554
- Concern: A test case takes the float path, and no test reaches the 128-bit overrides: the integer above `u64::MAX` is read by serde_json as a float, so the case duplicates `a_float`, and its leak assertion passes on the derived impl as well. Removing `visit_i128` and `visit_u128` leaves every test green.
- Solution: The case is renamed `an_integer_above_u64_read_as_a_float`. Two new tests drive the 128-bit overrides through serde's `U128Deserializer` and `I128Deserializer` and assert the fixed message and the absence of the value. Mutate-then-restore with the overrides removed: all five new tests fail (evidence V5).
- Current-tree verification: Read the `key_deserialization` case list and the module `key_deserialization_from_other_kinds_of_values` in `packages/tracker-core/src/authentication/key/peer_key.rs`; ran `cargo test -p torrust-tracker-core key_deserialization` (20 passed) and the mutant run of V5 (5 failed).
- Resolution reference: fix(tracker-core): [#3219] accept a Key handed over as bytes and pin the 128-bit paths
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4891023063

### F2 - Scope the Secrecy sentence to what the type controls

- PR number: 3227
- Source review ID: 6302721901
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4890899565
- Concern: The Secrecy sentence says no deserialization error holds the rejected input, but the format renders the error: the `toml` crate quotes the source line, so the claim is wider than what the type controls. The sentence also sat before the `Debug` sentence and ran to 148 characters.
- Solution: The sentence moves to its own paragraph and is scoped: no error that `Deserialize` builds holds the rejected input, and a format may still quote its own source, as the `toml` crate does. The first sentence of the section is back to its original text.
- Current-tree verification: Read the `# Secrecy` section of the `Key` rustdoc; `cargo doc -p torrust-tracker-core --no-deps` builds without warnings.
- Resolution reference: fix(tracker-core): [#3219] accept a Key handed over as bytes and pin the 128-bit paths
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4891023536

### F3 - Accept a key handed over as bytes

- PR number: 3227
- Source review ID: 6302721901
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4890899574
- Concern: The visitor has no `visit_bytes`, so a format that hands a string over as bytes (bencode through `deserialize_any`) rejects every key, which the derived impl accepted. Nothing deserializes a `Key` from bencode, so nothing breaks at this head.
- Solution: Added `visit_bytes`: UTF-8 bytes go through `visit_str`, so they get the same validation and the same errors; bytes that are not UTF-8 get the fixed message. The `Validation` section names this. Three tests (valid bytes, wrong length, not UTF-8) use serde's `BytesDeserializer` and fail without the override.
- Current-tree verification: Read `KeyVisitor::visit_bytes` and the `# Validation` section in `peer_key.rs`; ran the five new tests (green) and the mutant (red).
- Resolution reference: fix(tracker-core): [#3219] accept a Key handed over as bytes and pin the 128-bit paths
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4891023978

### F4 - Tick the completion-review checkpoint

- PR number: 3227
- Source review ID: 6302721901
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4890899584
- Concern: The completion-review checkpoint under Workflow Checkpoints stays unticked although the `Implementation Completion Review` section and the progress log record it.
- Solution: Ticked the checkpoint.
- Current-tree verification: Read `Workflow Checkpoints` in `docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md`.
- Resolution reference: docs(issues): [#3219] record the round 1 changes and rerun the final recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4891024431

### F5 - The description is out of date

- PR number: 3227
- Source review ID: 6303227298
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3227#pullrequestreview-6303227298
- Concern: The description, which the merge tool copies into the merge commit, still said 15 new unit tests and 434 unit tests, did not mention the bytes path and did not list the audit record under the files.
- Solution: Edited the pull request description (through the REST API): it now says 20 new tests in two modules and 439 unit tests, describes the bytes path, mentions the review round 1 answers and lists the audit record.
- Current-tree verification: Read the body returned by the `PATCH repos/torrust/torrust-tracker/pulls/3227` call that set it, against the commit range of the branch. The description is not in the tree.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3227#issuecomment-7629107264
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3227#issuecomment-7629107264

### F6 - A continuation line starts with a semicolon

- PR number: 3227
- Source review ID: 6303227298
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4891304338
- Concern: A continuation line of the V1 section of the evidence file starts with a semicolon, so the item renders with a space before the semicolon.
- Solution: Moved the semicolon onto the line above, after the closing backtick.
- Current-tree verification: Read the first item of section V1 in `docs/issues/open/3219-key-validate-on-deserialize/manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3219] close the gap before a semicolon in the evidence file
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3227#discussion_r4891444757

## Processing Log

- 2026-12-11 16:56 UTC - Started audit. Review 6302721901 (`da2ce7`, submitted 2026-12-11 16:50 UTC) triaged into F1 to F4; all four fixed in local commits, nothing pushed or replied to yet. The macOS build job of the head was cancelled with no failed step; it is not a finding.
- 2026-12-11 17:01 UTC - Round 1: pushed the fixes of F1 to F4 with the commit `docs(pr-reviews): [#3219] start the review audit of PR 3227` as head, replied on the four threads and resolved them (`resolveReviewThread` returned `isResolved: true` for each).
- 2026-12-11 17:25 UTC - Round 2: review 6303227298 (`da2ce7`, an approval submitted 2026-12-11 17:23 UTC, found by the poller) triaged into F5 and F6. F6 fixed in a local commit; the description of F5 was edited. Nothing pushed or replied to yet for this round.
- 2026-12-11 17:35 UTC - Round 2: pushed the fix of F6 with the commit `docs(pr-reviews): [#3219] record review round 2 in the PR 3227 audit` as head, replied on its thread and resolved it (`resolveReviewThread` returned `isResolved: true`). F5: the description was edited before the push and a consolidated response was posted on the pull request.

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
