---
schema-version: 1
doc-type: epic
status: planned
epic: 2003
github-issue: 2278
spec-path: docs/issues/open/2278-2003-strengthen-pr-review-author-self-audit/EPIC.md
epic-owner: da2ce7
last-updated-utc: "2026-12-03 13:35"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
    - fetch-review-threads
  related-artifacts:
    - "issue #2003"
    - "issue #2219"
    - "issue #2233"
    - "issue #2264"
    - "issue #2266"
    - docs/pr-reviews/pr-2270-review/review-retrospective.md
    - docs/pr-reviews/pr-2271-review/review-retrospective.md
    - docs/pr-reviews/pr-2272-review/review-retrospective.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/process-pr-review/scripts/validate-audit-record.py
    - .claude/skills/fetch-review-threads/SKILL.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/templates/PR-REVIEW-TEMPLATE.md
    - contrib/dev-tools/checks/agent-review-report-contract/src/main.rs
    - docs/issues/open/2278-2003-strengthen-pr-review-author-self-audit/retrospective-improvement-matrix.md
---

<!-- skill-link: create-issue -->

# EPIC #2278 - Strengthen PR Review Author Self-Audit and Evidence Generation

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

This is a child EPIC of #2003. It was created as task #2278 through PR #2279 and converted into an
EPIC once its first task, the improvement matrix, showed that the remaining work spans several
independently reviewable artifacts. The conversion changed the document shape, not the goal or the
approved scope.

## Goal

Make the pull-request author's review-processing workflow converge reliably by requiring claims to
be derived from the current tree and durable sources before they are recorded, replied, or resolved.
Add narrowly scoped deterministic validation or generation helpers where objective evidence can
replace transcription, while preserving the canonical audit trail and human review judgment.

## Why This Is Needed

The retrospectives for PRs #2270, #2271, and #2272 show a common author-side failure despite the
reviewer's findings being correct: the audit record and replies contained factual claims that had
not been re-derived from the current tree, Git history, or GitHub data. Attempts to correct those
claims introduced further unverified claims, producing repeated `RE_RAISE_OF` findings and review
rounds focused on the audit rather than the delivered change.

PR #2270 recorded 25 of 43 findings about audit or progress-log accuracy. PR #2271 recorded 31 of
42 human findings about the audit record. PR #2272 showed that a correct four-line workflow change
still incurred recursive audit-only review because the process did not scale its evidence burden
to change risk. The existing `process-pr-review` skill and prototype validator establish useful
foundations, but the validator does not verify all structural relationships and the workflow does
not force a self-audit before a reply reaches GitHub.

The maintainer's review of the EPIC #2003 comment thread
(<https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5767266486>) adds a
second evidence source: a register of `F1`-`F81` frictions filed across review rounds since
2026-08-27. Its Theme E items show that the author-side skill and the audit template now state
contradictory rules for the same case (outdated threads, the field roster, the consolidated-response
condition, review-body rows), and that the append-only and re-raise rules the retrospectives rely on
are not written where the record lives. An author cannot self-audit against a contract that
disagrees with itself, so reconciling those contradictions comes first.

This EPIC concerns the PR author process. It does not select a model for any review role; model
capability and availability change too frequently to be a durable repository policy. The process
must instead make each role's evidence and verification boundary explicit, so any capable model or
human can perform the work reproducibly.

## Decision Record

[`retrospective-improvement-matrix.md`](retrospective-improvement-matrix.md) is the approved
decision input for every subissue. It maps each proposal from the PR review retrospectives its
introduction lists and each author-side item of the #2003 friction register to `Adopt`, `Defer`,
`Reject`, or `Out of scope`, with owner and rationale, and records the boundaries with EPIC #2264.
Subissues implement the matrix; they do not reopen its dispositions without a maintainer decision
recorded in this EPIC's progress log.

Decisions the matrix fixes and that subissues must respect:

- one audit row per re-raised thread; re-raise rows are not collapsed into the original;
- `Resolution reference` keeps its commit-subject or durable-URL form; reply URLs alone are not a
  substitute for a repository change;
- no new per-finding fields; every change reuses or reconciles the existing roster;
- automation covers objective relationships only; narrative `Current-tree verification` text stays
  a manual, evidence-derived claim;
- the audit validator validates the audit body only; frontmatter and `review-finding:` target
  existence belong to EPIC #2264.

Decisions recorded from the PR #2428 discussions (2026-10-04; [goals-and-boundaries Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/README.md#outcome), [review 5400754664](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5400754664) of 2026-10-03):

- the audit record is contract: a gate checks it from tracked bytes and GitHub state, whatever tool produced it;
- copies of GitHub state: the record's identifiers stay, and every state it copies is stamped with its capture time or checked; that is the premise of the validator rows, and the record's thread states, which copy review-thread resolution, are already checked against thread captures;
- `epic-owner` copies the GitHub assignee: PR #2428 repaired it on this EPIC and #2264, and it drifts again unless a check is added or the field defers to the assignee;
- the specifications-and-rationale outcome sends no work to this EPIC: marking the issue template's optional and conditional sections is #2003's planning-template follow-up ([Outcome](../../../discussions/2003-overhaul-guardrails-and-automation/20261003-specifications-and-rationale/README.md#outcome), [review 5402713128](https://github.com/torrust/torrust-tracker/pull/2428#pullrequestreview-5402713128), round 3).

## Scope

### In Scope

- Reconcile the author-side contract so `process-pr-review` and `PR-REVIEW-TEMPLATE.md` state one
  rule per case, and single-source the audit field roster.
- Add an explicit author self-audit gate before each audit commit, reply, thread resolution, and
  re-review request, with re-derivation triggers after a second re-raise and after context
  compaction, and an evidence-first ordering that prevents intent from being recorded as fact.
- Port the `fetch-review-threads` shell scripts to a tested Rust tool with parity, then align it
  with the author workflow so both see all threads.
- Port the audit validator to Rust with parity fixtures, then extend it to the objective invariants
  the matrix adopts.
- Stop `agent-review-report-contract` from being cited as audit evidence and fix its pin granularity.
- Evaluate and implement only the evidence-generation helpers that demonstrably remove manual
  transcription.
- Decide, with maintainer approval, whether and how evidence requirements scale for small, low-risk
  changes.
- Retain the canonical audit, immutable finding references, append-only evidence intent,
  finding-specific replies, and the GraphQL completion check.

### Out of Scope

- Selecting, requiring, or routing work to a named LLM model or vendor. The
  `tiered-model-routing-design.md` from #2233 remains design input and is not revisited here.
- Weakening, deleting, or bulk-rewriting historical audit records.
- Removing finding-specific replies or resolving threads without a durable disposition.
- Building a shared guardrail runner, cache, policy engine, or CI integration, including invoking
  the audit validator or `agent-review-report-contract` from `testing.yaml`; these remain EPIC
  #2003 architecture decisions.
- Changing reviewer behavior, severity vocabulary, or GitHub's review interface. The reviewer-side
  `review-pr` items in the #2003 register are recorded in the matrix as input for a separate
  reviewer-side issue.
- Frontmatter validation of audit records, `review-finding:` target-existence checks, and any new
  marker syntax; these belong to EPIC #2264 and its subissues.
- Planning-template, semantic-link, linter, and CI-workflow items from the register; their owners
  are named in the matrix.
- Making an audit helper a prerequisite for the manual self-audit gate. The workflow must remain
  usable with direct Git and GitHub evidence while automation is unavailable.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Each subissue is one pull request. Register items are the `F<k>` numbers from the #2003 friction
register; retrospective items are cited by PR. Orders 3 to 10 were renumbered on 2026-09-23 when
the `fetch-review-threads` work was split into a Rust parity port and the behavior change;
subissue specifications written before that date cite the earlier numbering (old 3-9 are now 4-10).

| Order | Issue | Local Spec | Status | Notes |
| ----- | ----- | ---------- | ------ | ----- |
| 1 | #2295 - Single-source the audit field roster and mark copied template sections | `docs/issues/closed/2295-2278-single-source-audit-roster/ISSUE.md` | DONE | F58, F77, F63. Completed by merged PR #2300; GitHub issue closed. Unblocks 2, 5, and 8. |
| 2 | #2308 - Reconcile skill and template rule contradictions | `docs/issues/closed/2308-2278-reconcile-audit-contract-rules/ISSUE.md` | DONE | F60, F73, F76, F79, F80, F61, F62, F66. Completed by merged PR #2313; GitHub issue closed. Depends on 1. |
| 3 | #2318 - Port the review-thread shell scripts to a Rust tool | `docs/issues/closed/2318-2278-port-review-thread-scripts-to-rust/ISSUE.md` | DONE | Parity port of the four `fetch-review-threads` scripts as a `contrib/dev-tools/` crate with fixture tests and `stdout-result-data` output contract; scripts removed. No dependencies. |
| 4 | #2333 - Align `fetch-review-threads` with the author workflow | `docs/issues/closed/2333-2278-fetch-all-review-threads/ISSUE.md` | DONE | F17, F32, F18 on the Rust tool: all threads by default, `resolvedBy` and `line`, skill contract. Depends on 3. |
| 5 | #2503 - Add the author self-audit gate to `process-pr-review` | `docs/issues/open/2503-2278-author-self-audit-gate/ISSUE.md` | TODO | F65; PR #2270 and #2271 adopted items; PR #2484 items 1 (manual sweep) and 2 (verification anchors). Docs only. Depends on 1 and 2. |
| 6 | #2349 - Make `agent-review-report-contract` state what it reads | `docs/issues/open/2349-2278-contract-checker-evidence-boundary/ISSUE.md` | TODO | F56 (false-evidence part), F57. Small Rust change. No dependencies. |
| 7 | #[To be assigned] - Port the audit validator to Rust with parity fixtures | `docs/issues/open/{number}-2278-port-audit-validator-to-rust/ISSUE.md` | TODO | F7. Behaviour parity only, `no-stdout-result` output contract. Depends on #2266 recording its integration-point decision. |
| 8 | #[To be assigned] - Extend the audit validator to the adopted invariants | `docs/issues/open/{number}-2278-extend-audit-validator-invariants/ISSUE.md` | TODO | F64, F75, F74, F58, F63; `review-finding:pr-2300-f10` (pin the whole roster on both sides so a rename or reorder fails); decides PR #2484 item 1's audit-body check (quoted phrases in verifications). Depends on 1 and 7. |
| 9 | #[To be assigned] - Generate finding-detail skeletons from source comments | `docs/issues/open/{number}-2278-generate-finding-detail-skeleton/ISSUE.md` | TODO | PR #2270 tooling proposal 3. Consumes the thread data from 3 and the roster the validator enforces. Depends on 4 and 7. |
| 10 | #[To be assigned] - Decide proportionate evidence for low-risk changes | `docs/issues/open/{number}-2278-proportionate-review-evidence/ISSUE.md` | TODO | PR #2272 proposals 3 and 4; F55 as a self-audit step; PR #2484 item 3 (non-blocking findings after an approval). Decision note first, maintainer approval, then the limited change. Depends on 5. |
| 11 | #2362 - Reconcile the residual audit-contract rules from the PR #2313 post-merge review | `docs/issues/open/2362-2278-reconcile-residual-audit-contract-rules/ISSUE.md` | TODO | `review-finding:pr-2313-f4`, `-f5`, `-f6`, `-f7`, `-f9`, routed by #2347. Docs plus one pinned placeholder. Depends on 2; coordinates with 6 (pins) and 8 (copied-section byte-diff). |
| 12 | #2982 - A review-round tool that runs start, check and publish in a fixed order | `docs/issues/open/2982-2278-review-round-tool/ISSUE.md` | TODO | From the retrospective of PR #2854 (issue #2853). One tool for the mechanical order of a review round; it reuses the thread tool of orders 3 and 4 and calls the validator of order 7. Filed on 2026-11-19 without a specification, which was written on 2026-12-03 and is not yet reviewed by the maintainer. The language decision of 2026-09-23 below applies to it: a Rust workspace crate under `contrib/dev-tools/`. Its placement inside `contrib/dev-tools/`, its write access to GitHub and its relation to order 5 (the self-audit gate, which stays a manual gate) are open decisions in the specification. Starts from the state after #2904, #2949 and #3037. |

Subissue specifications are drafted one at a time as `docs/issues/drafts/2278-{slug}/ISSUE.md`
and created only after maintainer approval, following the `create-issue` skill.

Language decision for helper tooling (2026-09-23): developer tools this EPIC creates or touches are
Rust workspace crates under `contrib/dev-tools/`, invoked with `cargo run --package`, following
the `clippy-allow-reasons` and `frontmatter-validator` precedent. The Agent Skills specification
allows any executable in a skill's `scripts/` directory, but a Cargo crate cannot be built from
there without becoming a workspace member, so skills document the `cargo run` invocation rather
than carrying Bash wrappers. Remaining Bash is acceptable only for scripts that stay trivial.

## Delivery Strategy

Deliver in dependency order with the smallest reviewable change per pull request. Subissues 1, 3,
and 6 have no dependencies and may run in parallel. Subissue 7 waits for #2266 so both check crates
give the same answer to placement and output-contract questions.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an issue-local
   retrospective for reusable lessons, material design changes, or meaningful deviations from the
   plan; otherwise record why one was unnecessary in the issue progress log.

Every subissue pull request is itself processed with `process-pr-review`. Those audits are the
EPIC's own validation evidence: a subissue that changes the author workflow is exercised by the
review of the pull request that delivers it.

### Phase 1: Consistent contract

- Outcome: subissues 1, 2, 3, and 4 merged. The skill, template, and helper skill agree on every
  case the matrix lists, the roster exists once, and the thread helper is a tested Rust tool.
- Exit criteria: a side-by-side reading of skill and template finds no contradictory rule for the
  same case; `fetch-review-threads` returns resolved and outdated threads.

### Phase 2: Author gate and honest checkers

- Outcome: subissues 5 and 6 merged. The self-audit gate is normative and no check that ignores the
  audit can be cited as audit evidence.
- Exit criteria: a pull request processed with the revised skill records the self-audit before each
  reply; `agent-review-report-contract` documents or honors its input.

### Phase 3: Deterministic validation

- Outcome: subissues 7, 8, and 9 merged. The Rust validator enforces the adopted objective
  invariants with fixtures; mechanical fields are generated rather than transcribed.
- Exit criteria: mutation fixtures for each invariant fail with an actionable diagnostic; the
  Python prototype is removed.

### Phase 4: Proportionate evidence and closure

- Outcome: subissue 10 decided and applied; EPIC validation scenarios recorded.
- Exit criteria: the scenarios below are satisfied by real subissue review evidence, and the
  acceptance criteria are checked against it.

## Validation Scenarios

These scenarios close the EPIC. They are satisfied by the audits of this EPIC's own subissue pull
requests where possible; a fixture is used only when no real review produced the case.

| ID | Scenario | Expected Result |
| -- | -------- | --------------- |
| M1 | Substantive finding self-audit | The reply claim names evidence observed after the change; no audit or reply claim is copied from intent or an earlier draft. |
| M2 | Audit correction and re-raise | The validator identifies objective defects before a reply, and the author records the re-raise relationship against the audit-local finding ID. |
| M3 | Low-risk evidence decision | The documented rules give a reproducible decision, preserve required traceability, and escalate a similar-looking higher-risk counterexample. |
| M4 | Automation unavailable | With the helper unavailable, the author collects direct Git and GitHub evidence and correctly blocks reply or resolution when evidence cannot be established. |

## Progress Tracking

### Workflow Checkpoints

- [x] Spec drafted, approved, and merged as task #2278 through PR #2279
- [x] GitHub issue #2278 created and linked as a sub-issue of #2003
- [x] Improvement matrix approved by the maintainer
- [x] Converted to a child EPIC with maintainer approval of the conversion steps
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-09-21 16:15 UTC - GitHub Copilot - Drafted from the author-side review-process evidence in PR #2270, PR #2271, and PR #2272 retrospectives; awaiting maintainer review before GitHub issue creation.
- 2026-09-21 16:25 UTC - GitHub Copilot - Maintainer approved the specification; created GitHub sub-issue #2278 under EPIC #2003 and moved this specification to its numbered open-issue folder.
- 2026-09-21 18:21 UTC - GitHub Copilot - PR #2279 merged into `develop` as merge commit `ffa3528cfd9ed170eeb910c6273bf675637dd3d1`.
- 2026-09-21 18:31 UTC - GitHub Copilot - Completed T1 with `retrospective-improvement-matrix.md`; awaiting maintainer review of its dispositions.
- 2026-09-22 06:28 UTC - GitHub Copilot - Extended the matrix with the author-side items of the EPIC #2003 friction register (comment 5767266486) and recorded the boundaries with EPIC #2264 and #2266.
- 2026-09-22 06:59 UTC - GitHub Copilot - Maintainer approved the matrix dispositions and the conversion of #2278 into a child EPIC split into nine one-PR subissues. Converted `ISSUE.md` to `EPIC.md` in place.
- 2026-09-22 09:40 UTC - GitHub Copilot - PR #2288 merged; GitHub issue #2278 relabelled `task` to `EPIC` and its body replaced with this specification. Created subissue #2295 (order 1) after maintainer approval of its specification.
- 2026-09-22 13:16 UTC - GitHub Copilot - Implemented #2295 T1-T5 on its implementation branch; manual verification evidence recorded and the subissue is awaiting its implementation PR.
- 2026-09-22 17:26 UTC - GitHub Copilot - PR #2300 merged and automatically closed subissue #2295. Archived its specification under `docs/issues/closed/`; subissues 2, 4, and 7 are unblocked.
- 2026-09-23 07:24 UTC - GitHub Copilot - Created and linked subissue #2308 for the adopted audit skill/template contract rules; its spec-only PR is pending.
- 2026-09-23 09:27 UTC - GitHub Copilot - PR #2310 merged; implemented #2308 T1-T4, recorded M1-M4 and acceptance review, and opened its implementation branch; implementation PR pending.
- 2026-09-23 11:00 UTC - GitHub Copilot - PR #2313 merged and automatically closed subissue #2308. Archived its completed specification under `docs/issues/closed/`; subissue 4 is unblocked.
- 2026-09-23 12:10 UTC - GitHub Copilot - Maintainer chose Rust for the `fetch-review-threads` helper and approved splitting it into a parity port (new order 3) and the F17/F18/F32 change (order 4); orders 5-10 renumbered from 4-9, so the 11:00 entry's "subissue 4" is now order 5. Drafted both specs under `docs/issues/drafts/`; GitHub issues not yet created.
- 2026-09-23 12:30 UTC - GitHub Copilot - Maintainer approved both drafts. Created and linked subissue #2318 (order 3) and moved its specification to `docs/issues/open/`; order 4 stays in `docs/issues/drafts/` until #2318 is under way. Spec-only PR pending.
- 2026-09-23 13:02 UTC - GitHub Copilot - PR #2319 merged the #2318 specification. #2318 implementation began on its reserved branch; order 3 is `IN_PROGRESS`.
- 2026-09-24 08:01 UTC - GitHub Copilot - PR #2322 merged as `d37bafd7` and closed #2318; order 3 is `DONE` and its specification is archived under `docs/issues/closed/`. Order 4 (`docs/issues/drafts/2278-fetch-all-review-threads/`) is now unblocked.
- 2026-09-24 16:07 UTC - GitHub Copilot - Refreshed the order-4 draft against the delivered `github-review-threads` crate; maintainer re-approved it. Created and linked subissue #2333 (order 4) and moved its specification to `docs/issues/open/2333-2278-fetch-all-review-threads/`. Spec-only PR pending.
- 2026-09-24 17:28 UTC - GitHub Copilot - PR #2334 merged the #2333 specification as `a39935ca`. #2333 implementation began on its reserved branch; order 4 is `IN_PROGRESS`.
- 2026-09-24 18:46 UTC - GitHub Copilot - #2333 T1-T4 done on its implementation branch: `github-review-threads` returns all threads with `resolvedBy` and `line`, `--unresolved-only` selects the action view, the `fetch-review-threads` skill contract is rewritten, and M1-M4 passed against PR #2320. The AC2 evidence had still listed subissue 3 as remaining after #2318 closed; it now names PR #2322. Implementation PR pending.
- 2026-09-26 09:46 UTC - GitHub Copilot - PR #2339 merged as `a20e8f3a` and closed #2333; order 4 is `DONE`, its specification is archived under `docs/issues/closed/`, and AC2 is `DONE`, completing Phase 1. Three review findings on PR #2339 were still unprocessed at merge; with maintainer approval (<https://github.com/torrust/torrust-tracker/pull/2339#issuecomment-5844522320>) they are handled in a follow-up PR from `develop`, which also extends `process-pr-review`'s post-merge rule to findings unprocessed at merge. Orders 5 and 6 are unblocked.
- 2026-09-26 13:33 UTC - GitHub Copilot - Maintainer set the order after Phase 1: order 6 next, then order 5 once PR #2344 merges and #2347 triage settles which audit-contract findings belong to it, because orders 5, #2344, and #2347 all edit `process-pr-review`. Maintainer approved the order 6 specification with the `no-stdout-result` output migration; created and linked subissue #2349 and moved its specification to `docs/issues/open/2349-2278-contract-checker-evidence-boundary/`. Spec-only PR pending. For order 7, #2266 recorded its placement decision (`contrib/dev-tools/checks/`, `cargo run --package`, `no-stdout-result`), so it is unblocked; the maintainer approved three decisions for its specification: keep `no-stdout-result` and record dropping the Python prototype's stdout JSON summary as a deliberate parity deviation; do not wait for #2281, adopting its NDJSON diagnostic catalog if it has merged when order 7 starts; and no pre-commit integration, because the validator needs `gh` and network access.
- 2026-09-28 10:08 UTC - GitHub Copilot - #2347 triage settled which audit-contract findings belong where. None goes to order 5. `review-finding:pr-2313-f4`, `-f5`, `-f6`, `-f7`, and `-f9` go to the new order 11, which the maintainer approved; created and linked subissue #2362. `review-finding:pr-2300-f10` goes to order 8 (T3 approval <https://github.com/torrust/torrust-tracker/issues/2347#issuecomment-5865646588>).
- 2026-10-03 17:09 UTC - da2ce7 - Drafted the order 5 specification (author self-audit gate) in `docs/issues/drafts/2278-author-self-audit-gate/ISSUE.md`; awaiting maintainer review before GitHub issue creation. Row 5 stays `TODO` with its placeholder path until the issue exists.
- 2026-10-04 19:18 UTC - da2ce7 - Recorded the audit-record decisions of the PR #2428 goals-and-boundaries discussion under Decision Record (review 5400754664): the record as contract, stamped-or-checked copies of GitHub state, and `epic-owner`; the specifications discussion (review 5402713128) sends no work to this EPIC.
- 2026-10-08 16:50 UTC - da2ce7 - Recorded the six proposals of the PR #2484 review retrospective in the matrix: items 1 (the manual sweep) and 2 adopted for order 5, item 1's tool deferred to order 8, item 3 deferred to order 10, and items 4 to 6 left to EPIC #2003's register. No fixed decision of the Decision Record changes.
- 2026-10-08 17:28 UTC - da2ce7 - Answered review 5460432014 on PR #2494: the Decision Record, AC1 and References now cover the PR #2484 retrospective, and the matrix's pre-push sweep fails only on a current reference to a deleted or renamed path, allowing references marked historical.
- 2026-10-09 11:16 UTC - da2ce7 - Carried the two findings that review 5467975631 on PR #2494 deferred to this change: R2 drops the References clause on when the PR #2484 retrospective reaches `develop`, since PR #2484 has merged, and R4 makes the PR #2484 sweep row's Disposition name its tree-wide tool checks Out of scope beside the deferred audit-body check.
- 2026-10-13 12:32 UTC - da2ce7 - Maintainer approved the order 5 specification (PR #2431, merged as `c7aeaf46c`); created and linked subissue #2503 and moved its specification to `docs/issues/open/2503-2278-author-self-audit-gate/`.
- 2026-12-03 13:35 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Added order 12 (#2982, a review-round tool) with its open specification. The issue was filed on 2026-11-19 and linked as a GitHub sub-issue without a specification; the specification brings this file in step with GitHub. The GitHub issue body of this EPIC was replaced by a short pointer to this file on 2026-12-03 (maintainer).

## Acceptance Criteria

- [ ] AC1: Every proposal in the PR review retrospectives the matrix lists (PR #2270, #2271, #2272, and #2484) and every author-side #2003 register item has a recorded disposition, rationale, and owner in the matrix.
- [x] AC2: `process-pr-review`, its helper skills, and `PR-REVIEW-TEMPLATE.md` state one rule for every case the matrix lists; the field roster appears once, one field per line, and matches the detail skeleton. (Subissues 1, 2, 3, 4.)
- [ ] AC3: The author workflow requires current-source self-audit before every audit commit, reply, thread resolution, and re-review request; states the evidence source for each claim; never accepts intent as verification; and defines the second-re-raise and context-compaction triggers. (Subissue 5.)
- [ ] AC4: No check that ignores the audit record can be cited as audit evidence. (Subissue 6.)
- [ ] AC5: A Rust audit validator verifies its documented objective invariants with offline fixture tests, emits actionable diagnostics under the `no-stdout-result` contract, does not mutate repository or GitHub state, and does not validate frontmatter or `review-finding:` targets. (Subissues 7, 8.)
- [ ] AC6: Mechanical audit fields are generated from source identifiers rather than transcribed. (Subissue 9.)
- [ ] AC7: A documented maintainer decision addresses proportionate evidence for low-risk changes, including eligibility, escalation, and preserved audit requirements, without relying on a named model or vendor. (Subissue 10.)
- [ ] AC8: Scenarios M1-M4 are satisfied by recorded evidence without relaxing reply, traceability, or GraphQL completion requirements.
- [ ] All subissues are created, linked, and their statuses reflect actual state.
- [ ] Every completed subissue includes automated verification, manual verification, post-implementation acceptance review, and an implementation completion review.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | DONE | `retrospective-improvement-matrix.md`; maintainer approval recorded in the 2026-09-22 06:59 UTC progress entry; the PR #2484 rows recorded in the 2026-10-08 16:50 UTC entry. |
| AC2 | DONE | #2295, #2308, #2318, and #2333 are DONE via merged PRs #2300, #2313, #2322, and #2339. |
| AC3 | TODO | Subissue 5. |
| AC4 | TODO | Subissue 6. |
| AC5 | TODO | Subissues 7, 8. |
| AC6 | TODO | Subissue 9. |
| AC7 | TODO | Subissue 10. |
| AC8 | TODO | Subissue PR audits under `docs/pr-reviews/`; fixtures where no real case arose. |

## Risks and Trade-offs

- A validator that attempts to prove narrative current-tree claims will create false confidence or
  brittle parsing. Limit automation to objective relationships and require named manual evidence
  for semantic judgment.
- Adding fields or mandatory commands can recreate the fixed-cost burden this EPIC addresses. Every
  requirement must replace a manual transcription or prevent a demonstrated failure mode.
- A risk tier can be gamed or misclassified. Eligibility must be objective, conservative, and
  include escalation triggers; uncertain cases use the full path.
- Two check crates answering placement and output questions differently would decide architecture
  before #2003 does. Subissue 7 follows the #2266 decision rather than making its own.
- Ten small pull requests each carry review overhead. The EPIC accepts that cost because each is
  independently revertible and each review is validation evidence for the workflow under change.
- The process must be independent of model identity. Evidence, command output, and acceptance
  criteria are the durable controls, not presumed model capability.

## References

- Parent EPIC: #2003.
- Sibling child EPIC with the shared check-crate shape: #2264 (subissues #2266, #2280, #2281).
- EPIC #2003 friction register summary: <https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5767266486>.
- Prior process work: #2219 and #2233.
- Source retrospectives: PR #2270, PR #2271, PR #2272, and PR #2484 under `docs/pr-reviews/`.
- Spec-only PR for the original task: #2279.
- Related ADR: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`.
