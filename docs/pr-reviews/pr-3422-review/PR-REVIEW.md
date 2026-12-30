---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3422 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3422.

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
| F1 | review-finding:pr-3422-f1 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3422-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3422-f3 | coderabbitai[bot] | Minor | metadata | RE_RAISE_OF:F1 | NO_ACTION | SUPERSEDED |
| F4 | review-finding:pr-3422-f4 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3422-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3422-f6 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3422-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3422-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3422-f9 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The new skill's semantic links are ignored

- PR number: 3422
- Source review ID: 6544375072
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085419963
- Concern: The new skill puts `semantic-links` at the top level of its frontmatter, but the validator reads only `metadata.semantic-links` for skills.
- Solution: Nested the block under `metadata` in the new skill and in `add-workspace-member`, which this pull request also edits.
- Current-tree verification: Read `docs/skills/semantic-skill-link-convention.md` and ran `frontmatter-validator` on both files: exit 0.
- Resolution reference: docs(skills): [#3386] nest the semantic links of the two package skills under metadata
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085567809

### F2 - Default membership depends on use, not only on kind

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085459022
- Concern: A library used only by a console tool is not part of the tracker or its tests, but the table made every library a default member.
- Solution: The table says `default-members` is decided by use for a library or a server, and a paragraph states the condition of `add-workspace-member`.
- Current-tree verification: Read `references/package-kinds.md`.
- Resolution reference: docs(skills): [#3386] choose default membership of libraries and servers by use
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085568302

### F3 - Nest the semantic links under metadata

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085459030
- Concern: The same concern as F1.
- Solution: No further change.
- Current-tree verification: Same verification as F1.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085568643
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085568643

### F4 - The skill has no Skill Links section

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085459036
- Concern: `add-new-skill` asks for a short "Skill Links" section that lists the artifacts.
- Solution: Added the section.
- Current-tree verification: Read the end of `SKILL.md`.
- Resolution reference: docs(skills): [#3386] add the Skill Links section to create-workspace-package
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085569005

### F5 - A wrapper could be added for a forbidden edge

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085459046
- Concern: Step 9 and `packages/AGENTS.md` told contributors to add consumers to `wrappers` without checking that the dependency is permitted.
- Solution: Both now require checking the layer rules first.
- Current-tree verification: Read step 9 and `packages/AGENTS.md`.
- Resolution reference: docs: [#3386] require the layer rules before adding a deny.toml wrapper
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085569289

### F6 - The evidence lacks the program output of M1

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085459050
- Concern: The M1 observed result listed commands and exit codes, not what the commands printed.
- Solution: Added the last lines of the output of the M1 and M2 commands, taken from the logs of those runs. The reviewer then asked which run the M1 `cargo machete --with-metadata` result came from and for the `cargo metadata` output; the record now says it is the run shown under V2 and gives an excerpt of the V1 JSON.
- Current-tree verification: Compared the added block with the logs of the runs.
- Resolution reference: docs(issues): [#3386] record the program output of the M1 and M2 runs; docs(issues): [#3386] say which run gave each M1 result and add the metadata excerpt
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085569593

### F7 - The directory trees of docs/packages.md are not listed

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#pullrequestreview-6544422365
- Concern: A new package leaves the `packages/` tree of `docs/packages.md` stale, and the artifacts list does not name it.
- Solution: Added the directory trees to the artifacts table of the skill and of the specification.
- Current-tree verification: Read the trees in `docs/packages.md` and both tables.
- Resolution reference: docs(skills): [#3386] list the directory trees among the artifacts that name packages
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#issuecomment-8184963367

### F8 - The deny.toml self entry is not always required

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#pullrequestreview-6544422365
- Concern: A `testing` feature needs no `deny.toml` self entry in a crate that has no ban entry.
- Solution: The self entry is required only when the crate has a ban entry; the artifacts tables and step 10 of the specification say the same.
- Current-tree verification: Read the self entries in `deny.toml`, which sit in `wrappers` lists, and both texts.
- Resolution reference: docs(skills): [#3386] require the deny.toml self entry only for a crate with a ban entry
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#issuecomment-8184963367

### F9 - Step 13 of the specification gives a command that fails

- PR number: 3422
- Source review ID: 6544422365
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3422#pullrequestreview-6544422365
- Concern: Step 13 listed plain `cargo machete`, which failed in V1, while the skill uses `--with-metadata`.
- Solution: Step 13 gives `cargo machete --with-metadata` and the workspace packaging check.
- Current-tree verification: Read the step 13 row and the Verification section of the skill.
- Resolution reference: docs(issues): [#3386] align step 13 with the commands the skill runs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3422#issuecomment-8184963367

## Processing Log

- 2026-12-29 12:09 UTC - Started and filled the audit, after the fixes were pushed (head `d318627e3`, 12:08 UTC) and the replies were posted; creating the record only now is a late start. Reviews processed: 6544375072 (`greptile-apps[bot]`) and 6544422365 (`coderabbitai[bot]`, five inline comments and three findings in its body). Review 6544313774 (`claude[bot]`) is not processed: that account is not one of the reviewers the author processes, and the maintainer was told.
- 2026-12-29 12:09 UTC - `coderabbitai[bot]` had resolved its five threads; the author resolved the thread of F1. A GraphQL fetch before that resolution showed five threads resolved and the thread of F1 open.
- 2026-12-29 12:16 UTC - `coderabbitai[bot]` answered on the thread of F6 (review 6544579308) that the evidence still lacked two outputs. Fixed, pushed and replied: https://github.com/torrust/torrust-tracker/pull/3422#discussion_r5085642929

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
