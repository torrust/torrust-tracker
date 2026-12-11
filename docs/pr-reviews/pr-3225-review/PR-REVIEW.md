---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3225 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3225.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3225-f1 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3225-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3225-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3225-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3225-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3225-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The output-contract ADRs exclude `profiling`, so the spec's premise is wrong

- PR number: 3225
- Source review ID: 6300567283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4889195738
- Concern: Both output-contract ADRs exclude the `profiling` binary by name, and the contract's spec lists this `println!` as out of scope; the logging ADR classifies only the daemon as `no-stdout-result`. The spec's claims that the line violates the ADR, that (b) needs an amendment, and the bug classification do not hold; the PR and commit bodies repeat the premise.
- Solution: The spec now cites both exclusions and the contract spec, restates the motive as consistency (the binary already installs the shared JSON logger), re-weighs (b) as allowed without amendment, keeps (a) on consistency grounds, and is reclassified `issue-type: task` with the bug sections marked not applicable. The PR body is corrected; the first commit's body keeps the old premise (history is not rewritten) and the fix commit's body says so.
- Current-tree verification: `grep -n "excluded from the" docs/adrs/20260519000000_define_global_cli_output_contract.md` matches line 121; `grep -n "issue-type" docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md` prints `task`; `grep -c "violates the ADR" docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md` prints `0`.
- Resolution reference: docs(issues): rework the profiling stdout spec after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4890928537

### F2 - `docs/profiling.md` already shows the JSON record; only the rustdoc keeps the stale line

- PR number: 3225
- Source review ID: 6300567283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4889195746
- Concern: `docs/profiling.md` already shows the JSON `Loading extra configuration from file` record and says logs are JSON on stderr; only the rustdoc keeps the stale `Loading configuration file` line. Scope, T3, AC4 and the evidence say otherwise.
- Solution: Scope, T3 and AC4 now name only `docs/profiling.md:62` (the stdout line) and `src/console/profiling.rs:66-67`; the evidence's last paragraph names only the rustdoc.
- Current-tree verification: `grep -n "Loading" docs/profiling.md` matches only JSON records (lines 61, 92); `sed -n 66,67p src/console/profiling.rs` shows the stale lines.
- Resolution reference: docs(issues): rework the profiling stdout spec after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4890929209

### F3 - The tracker's equivalent line is in `src/app.rs:196`, not `src/main.rs`

- PR number: 3225
- Source review ID: 6300567283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4889195755
- Concern: The equivalent line is logged in `report_shutdown` (`src/app.rs:196`) with target `torrust_tracker`; the two sibling `tracing` messages are in `wait_for_shutdown`, not `run`; the spec should name the target of the new record.
- Solution: The Background and Decision now cite `src/app.rs:196` and `wait_for_shutdown` (lines 243, 246), and the Decision names the target: the module default `torrust_tracker_lib::console::profiling`, like the two sibling messages.
- Current-tree verification: `grep -n "successfully shutdown" src/app.rs` matches line 196; `grep -c "src/main.rs" docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md` prints `0`.
- Resolution reference: docs(issues): rework the profiling stdout spec after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4890929934

### F4 - The planned test does not cover AC2

- PR number: 3225
- Source review ID: 6300567283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4889195764
- Concern: The planned test asserts only an empty stdout and JSON stderr, names no `trace_filter`, and asserts no shutdown record, so a fix that drops the line passes it; the profiling configuration keeps fixed ports.
- Solution: The test strategy now runs two cases: `trace_filter = "info"` asserting empty stdout and the last record being the `INFO` `log` record with the message (AC1, AC2), and `trace_filter = "error"` asserting empty stdout and no message; it writes its own configuration with free ports and a temporary database. AC5 and the fallback name the criteria covered.
- Current-tree verification: Inspection of the `Regression Test Strategy` section and AC5 in the spec.
- Resolution reference: docs(issues): rework the profiling stdout spec after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4890930597

### F5 - The `info` run of the evidence is paraphrased

- PR number: 3225
- Source review ID: 6300567283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4889195774
- Concern: The `info` run is paraphrased, and "has no shutdown message record" reads against the `Torrust timed shutdown.` record.
- Solution: Re-ran the `info` case (16:45 UTC) and quoted stdout and the stderr records with "shutdown" in the message and the last record verbatim; the sentence now says no record says `successfully shutdown`.
- Current-tree verification: `grep -n "Torrust timed shutdown" docs/issues/drafts/profiling-stdout-shutdown-message/manual-verification-evidence.md` matches the quoted record.
- Resolution reference: docs(issues): rework the profiling stdout spec after review round 1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3225#discussion_r4890931286

### F6 - The PR body has no validation line

- PR number: 3225
- Source review ID: 6300567283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3225#pullrequestreview-6300567283
- Concern: `open-pull-request` lists a validation line under "PR body must include"; the PR body has none.
- Solution: The PR body now has a validation line (pre-commit gate, `linter markdown`, `linter cspell`) and the corrected premise.
- Current-tree verification: PR body edit; see the reply.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3225#issuecomment-7627853908
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3225#issuecomment-7627853908

## Processing Log

- 2026-12-11 16:48 UTC - Started audit for review 6300567283 (da2ce7, CHANGES_REQUESTED). Review 6300125146 (`claude[bot]`) is not from a listed reviewer and is not processed; the CodeRabbit comment 7623193210 is a rate-limit notice with no findings.
- 2026-12-11 16:53 UTC - Pushed the fix and audit commits, edited the PR title and body (F6), replied on and resolved the five threads (F1-F5), and posted the consolidated response for review 6300567283.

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
