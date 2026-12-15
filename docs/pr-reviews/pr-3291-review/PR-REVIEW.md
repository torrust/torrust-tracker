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

All rows come from CodeRabbit (`coderabbitai[bot]`) inline threads: F1 to F3 from review 6346802928 and F4 from review 6351311111. F1 to F3 were fixed in the same commit as F4, in one batch.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3291-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3291-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3291-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3291-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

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
- Current-tree verification: `grep -n torrents_added_total` in the #3293 spec: the only hit is the full registered name `swarm_coordination_registry_torrents_added_total` in M3.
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

## Processing Log

- 2026-12-15 12:55 UTC - Started audit for review 6351311111 (head c71a56e49); review 6346802928 findings F1 to F3 were still unanswered and are recorded in the same round.
- 2026-12-15 12:55 UTC - Pushed ee8b332dd, replied on the four threads (F1 to F4) and recorded the reply URLs; the start entry above was stamped from an estimate made before the push, not from a clock reading; thread F1 was resolved by this session, F2 to F4 were already resolved by GitHub when checked.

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
