---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3238 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3238.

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

One row for each independent concern, from the inline comments of da2ce7 review 6304341937 (round 1, F1 to F7).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3238-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3238-f2 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3238-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3238-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3238-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3238-f6 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3238-f7 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The acceptance criteria were ticked by the implementation

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892174982
- Concern: Acceptance criteria AC1 to AC6 and the re-review checkpoints were ticked by the implementation, though the task reviewer ticks them; the Acceptance Verification table and the M2 and M3 rows still read TODO.
- Solution: The criteria and the two review checkpoints are unticked; the AC rows say implemented, awaiting task review, and cite their evidence; M2 and M3 are DONE with their evidence sections.
- Current-tree verification: Read the Acceptance Criteria, Acceptance Verification and Manual Verification Scenarios sections of `docs/issues/open/3207-compact-peer-decoding/ISSUE.md` on the current tree: AC1 to AC6 are `- [ ]`, the AC rows cite evidence, M2 and M3 read DONE.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892306906

### F2 - No test for a response without the peers6 key

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892174993
- Concern: The test strategy case for a response with no `peers6` key has no test, so losing `#[serde(default)]` would stay green.
- Solution: Added `it_should_deserialize_a_response_without_the_peers6_key_as_an_empty_ipv6_list`, which deserializes a bencoded dictionary with no `peers6` key through `DeserializedCompact::from_bytes` and decodes it.
- Current-tree verification: `cargo test -p torrust-tracker-http-protocol --lib deserialization` passes with the new test; the test builds a body that has no `peers6` key.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892307341

### F3 - The peers6 remainder check was never seen red

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892175000
- Concern: V2b ran only the `peers` remainder mutation; the evidence also lacks the probe code and command of V3, and the front matter and opening paragraph are stale.
- Solution: Ran the third mutation (remainder check of `peers6` removed): `it_should_reject_a_trailing_partial_ipv6_entry` failed, 7 passed and 1 failed, file restored. V3 now records the probe code and command; `last-updated-utc` and the opening paragraph are updated.
- Current-tree verification: Read V2b and V3 of `manual-verification-evidence.md` on the current tree: the third mutation row, the probe code and the command are there; the front matter reads 2026-12-11 18:43.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892307818

### F4 - The failure half of AC6 has no command-level test

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892175010
- Concern: Removing the `write_diagnostic` call or returning `Ok(())` in the compact partial-entry branch keeps every test green.
- Solution: Added two tests to `console/tracker-client/tests/output_contract.rs` using `serve_once`: a compact body with one entry prints the decoded peer; a body whose `peers` holds 9 bytes gives exit 1, empty stdout and the `invalid_compact_peers` and `runtime_failure` records.
- Current-tree verification: `cargo test -p torrust-tracker-client --test output_contract` passes with the two new tests.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892308350

### F5 - The README breaking-changes list omits this change

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892175018
- Concern: The Breaking changes list in `console/tracker-client/README.md` does not say that `peers` changed from byte values to address strings, that `peers6` is gone, and that a partial entry now exits 1.
- Solution: Added a Compact announce response bullet to the list with the before and after.
- Current-tree verification: Read the Breaking changes list of `console/tracker-client/README.md` on the current tree: the bullet names issue #3207, the new shape and the failure.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892308862

### F6 - The round-trip test never calls the encoder

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892175024
- Concern: `a_compact_peer_decoded_from_bytes_round_trips_with_the_encoder` built the bytes itself and repeated the constructor test.
- Solution: Renamed it `a_compact_peer_decoded_from_the_encoder_output_round_trips`; it collects the peers into `CompactPeersEncoded` and decodes the bytes, for IPv4 and IPv6.
- Current-tree verification: Read the test in `packages/http-protocol/src/v1/responses/announce/encoding.rs` on the current tree: it uses `CompactPeersEncoded` and both constructors.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892309339

### F7 - IPv6 wire order is not pinned

- PR number: 3238
- Source review ID: 6304341937
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892175031
- Concern: The ordering test used two identical IPv6 entries and checked entries 1 to 3 only by variant.
- Solution: The test uses two distinct IPv4 and two distinct IPv6 entries and one `assert_eq!` on the whole list.
- Current-tree verification: Read `it_should_list_ipv4_peers_before_ipv6_peers_in_wire_order` in `deserialization.rs` on the current tree: one `assert_eq!` on a four-peer list with distinct addresses.
- Resolution reference: test(http-protocol): [#3207] cover the missing peers6 key, IPv6 order, the encoder round trip and the CLI failure path
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3238#discussion_r4892309887

## Processing Log

- 2026-12-11 17:52 UTC - Review 6303645317 by `claude[bot]` only says that automated review is disabled for fork pull requests; it is not from a listed reviewer account and carries no finding. CodeRabbit comment 7629556635 is a rate-limit notice with no finding.
- 2026-12-11 18:37 UTC - Review 6304341937 by da2ce7 (APPROVED at 1992598d2) with seven inline findings (F1 to F7), all read in full and verified against the current tree. The maintainer's ACK on 1992598d2 was already posted; the push of the fixes makes it stale, which the maintainer chose (fix now).
- 2026-12-11 18:45 UTC - Round 1: the fixes for F1 to F7 were committed in one commit.
- 2026-12-11 18:50 UTC - Round 1: the fix commit and the audit were pushed, F1 to F7 were replied to (reply URLs recorded) and their seven threads resolved.
- 2026-12-11 19:27 UTC - Review 6305104200 by da2ce7 (APPROVED at 5798a3d96, no findings): the approval of the final head, after the seven findings of review 6304341937 were answered. The maintainer's ACK on the same head followed and PR 3238 was merged at 20:35 UTC.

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
