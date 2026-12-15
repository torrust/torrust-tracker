---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3291 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3291.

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

All rows come from CodeRabbit (`coderabbitai[bot]`) inline threads: F1 to F3 from review 6346802928 and F4 from review 6351311111. F1 to F3 were fixed in the same commit as F4, in one batch. F5 to F8 are from review 6351616272 (round 2).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3291-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3291-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3291-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3291-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3291-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3291-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3291-f7 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3291-f8 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - TorrentAdded invariant not enforced: insert-to-send window

- PR number: 3291
- Source review ID: 6346802928
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4926078771
- Concern: The spec's invariant said TorrentAdded is only sent for a swarm that was in the map when sent, but between the insert and the send the swarm is empty and cleanup can remove it; neither option A nor the peerless-removal retry closes that window.
- Solution: Narrowed the invariant in the #3293 spec to one TorrentAdded per swarm, sent by the call that put its handle in the map, and stated that membership at send time is not guaranteed. Named the insert-to-send window in Out of Scope, explained why AC4 of #3290 does not cover it, and assigned the decision to whoever implements the #3290 fix. The #3290 acceptance criteria are unchanged.
- Current-tree verification: Read the Invariants and Out of Scope sections of the #3293 spec after the edit: the invariant makes no membership claim and Out of Scope names the window and its owner; `git diff --stat` shows the #3290 acceptance criteria untouched.
- Resolution reference: docs(issues): [#3293] address CodeRabbit review of the double TorrentAdded spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929693039

### F2 - AC3 replays only loser events, which are empty

- PR number: 3291
- Source review ID: 6346802928
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4926078783
- Concern: AC3 replays only the loser's events; the pre-seeded swarm sends no event and the loser sends none, so the replay is empty and the gauge stays 0 while one swarm is held.
- Solution: AC3 and the test strategy now run the winner first and then the loser with one recording sender, replay both into a Repository and expect the gauge to equal one; the loser still asserts that it sends no TorrentAdded.
- Current-tree verification: `grep -n AC3` and the Test Strategy paragraph in the #3293 spec show the winner-then-loser replay with one sender and the expected gauge of one.
- Resolution reference: docs(issues): [#3293] address CodeRabbit review of the double TorrentAdded spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929693441

### F3 - M3 uses an unregistered counter name

- PR number: 3291
- Source review ID: 6346802928
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4926078790
- Concern: M3 names torrents_added_total, but the registered metric is swarm_coordination_registry_torrents_added_total.
- Solution: M3 now uses swarm_coordination_registry_torrents_added_total.
- Current-tree verification: `grep -n torrents_added_total` in the #3293 spec: two hits, both the full registered name `swarm_coordination_registry_torrents_added_total`: line 66 (the problem statement) and the M3 row. No bare `torrents_added_total` remains. (Corrected in round 2, finding F5; the first version said M3 was the only hit.)
- Resolution reference: docs(issues): [#3293] address CodeRabbit review of the double TorrentAdded spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929693815

### F4 - Stale 'not reproduced' statement in #3290 out-of-scope bullet

- PR number: 3291
- Source review ID: 6351311111
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929601078
- Concern: The start of the out-of-scope bullet in the #3290 spec still said the double TorrentAdded ordering was not reproduced, while the same bullet said it was confirmed.
- Solution: Reworded the bullet to say it was read from the code and then reproduced on 2026-12-15 and is treated in the #3293 spec; wrapped the line. Swept both specs for 'not reproduced': the remaining hits in the #3290 spec (lines 41, 102) refer to the peerless-removal race itself, and the progress-log entry quotes the old wording on purpose.
- Current-tree verification: `grep -n 'not reproduced'` over the #3290 and #3293 specs: no remaining hit in the out-of-scope bullet; sed of lines 121-128 of the #3290 spec shows the reworded bullet.
- Resolution reference: docs(issues): [#3293] address CodeRabbit review of the double TorrentAdded spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929694248

### F5 - Record the transient negative gauge of the insert-to-send window

- PR number: 3291
- Source review ID: 6351616272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929845909
- Concern: If cleanup's TorrentRemoved is processed before the first TorrentAdded, the gauge can read -1 until the add event is processed; the Out of Scope text said only the order differs.
- Solution: Added the observable effect to the Out of Scope bullet of the #3293 spec, marked as raised in review and not reproduced, for the #3290 implementer to weigh. No #3290 text was changed.
- Current-tree verification: Read the Out of Scope bullet of the #3293 spec after the edit: it names the transient low gauge and its owner.
- Resolution reference: docs(issues): [#3293] record the transient negative gauge and correct the audit of PR 3291
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4930047359

### F6 - Recorded grep result of F3 missed a second match

- PR number: 3291
- Source review ID: 6351616272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929845923
- Concern: The grep recorded for F3 also matches the metric at line 66 of the #3293 spec; only one hit was recorded.
- Solution: Corrected the F3 Current-tree verification to name both hits (line 66 and the M3 row), with a note of the correction.
- Current-tree verification: `grep -n torrents_added_total` over the #3293 spec returns line 66 and the M3 row, both with the full registered name; the F3 entry now says so.
- Resolution reference: docs(issues): [#3293] record the transient negative gauge and correct the audit of PR 3291
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4930047812

### F7 - Audit start entry stamped 12:55 contradicts the reply times

- PR number: 3291
- Source review ID: 6351616272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929845938
- Concern: The start entry says F1 to F3 were unanswered at 12:55 UTC, but GitHub records the replies at 12:54:31 to 12:54:35 UTC.
- Solution: Appended a correction to the Processing Log: the 12:55 stamp of the start entry is wrong; the audit was started before the replies (GitHub reply times 12:54:31 to 12:54:37 UTC) and the commit that first added the record is dated 12:51:17 UTC. No exact start time is claimed. The old entries are kept.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3291/comments` shows the four replies of the bot created at 12:54:31Z, 12:54:33Z, 12:54:35Z and 12:54:37Z; `git log` shows the first commit at 12:51:17Z.
- Resolution reference: docs(issues): [#3293] record the transient negative gauge and correct the audit of PR 3291
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4930048254

### F8 - Log cites branch commits by id, not by subject

- PR number: 3291
- Source review ID: 6351616272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4929845948
- Concern: The Processing Log names c71a56e49 and ee8b332dd, commit ids of this PR branch that a rebase can invalidate.
- Solution: Appended a correction mapping c71a56e49 to its unique subject `docs(issues): [#3293] spec for double TorrentAdded on concurrent first announces` and ee8b332dd to `docs(issues): [#3293] address CodeRabbit review of the double TorrentAdded spec`. The old entries are kept, as the log is append-only.
- Current-tree verification: `git log --format='%h %s' c71a56e49 ee8b332dd` shows the two subjects, which the correction entry quotes.
- Resolution reference: docs(issues): [#3293] record the transient negative gauge and correct the audit of PR 3291
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3291#discussion_r4930048716

## Processing Log

- 2026-12-15 12:55 UTC - Started audit for review 6351311111 (head c71a56e49); review 6346802928 findings F1 to F3 were still unanswered and are recorded in the same round.
- 2026-12-15 12:55 UTC - Pushed ee8b332dd, replied on the four threads (F1 to F4) and recorded the reply URLs; the start entry above was stamped from an estimate made before the push, not from a clock reading; thread F1 was resolved by this session, F2 to F4 were already resolved by GitHub when checked.
- 2026-12-15 13:17 UTC - Round 2 (review 6351616272, head c78d0324c): F5 to F8 recorded. Correction 1: the start entry of this log, stamped 12:55 UTC, is wrong; GitHub records the replies to F1 to F3 at 12:54:31 to 12:54:35 UTC, so the audit was started before those replies; the commit that first added this record has the committer time 12:51:17 UTC (`git log`). No exact start time is claimed.
- 2026-12-15 13:17 UTC - Correction 2: the log names two commits of this PR branch by id. `c71a56e49` is `docs(issues): [#3293] spec for double TorrentAdded on concurrent first announces` and `ee8b332dd` is `docs(issues): [#3293] address CodeRabbit review of the double TorrentAdded spec`. Cite the subjects; the ids can change after a rebase.
- 2026-12-15 13:21 UTC - Round 2 pushed (head subject `docs(issues): [#3293] record the transient negative gauge and correct the audit of PR 3291`), replied on the threads of F5 to F8 and recorded the reply URLs; all four threads were already resolved on GitHub when checked.

Append entries only. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again.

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
