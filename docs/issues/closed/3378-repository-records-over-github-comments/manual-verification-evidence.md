---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3378-repository-records-over-github-comments/ISSUE.md
last-updated-utc: "2026-12-28 10:44"
---

# Manual Verification Evidence

## Purpose

Record the three manual scenarios (M1 to M3) of the
[spec](ISSUE.md) for the new `AGENTS.md` policy 9, run on the implementation branch after tasks T1,
T2 and T4. The scenarios read documents and search them; no program output beyond `grep` is
involved, so each section embeds what was read.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-09, 20:10 to 20:16.
- Artifact under test: the implementation branch with the commits "docs(agents): add policy 9,
  repository records over GitHub", "docs(agents): limit GitHub authority to live state in the
  orchestration guide" and "docs(adrs): clarify standard interfaces in the AI agent context ADR".
  The branch was cut from `torrust/develop` at the merge of PR #3203 and rebased before the PR
  onto the merge of PR #3204, which only adds closed specs for two legacy issues; the scenarios ran
  before the rebase, and the commit subjects did not change.
- Operating system / environment: Linux workstation, GNU `grep`, `python3`, `gh-bot`.
- Prerequisites and setup performed: `git fetch torrust develop`; new branch from `torrust/develop`.

## Verification Processes

### V1 - Read the rule against the three live skills (M1)

- Goal: policy 9 contradicts no instruction in `merge-pull-request`, `process-pr-review` or
  `wait-for-pr-review`.
- Initial state: policy 9 is in `AGENTS.md`; the skills are unchanged.
- Status: `DONE`

#### Steps Performed

1. Read policy 9 in `AGENTS.md`.
2. `grep -n -i -E "ACK|waive|authoritative" .claude/skills/merge-pull-request/SKILL.md`
3. `grep -n -i -E "authoritative|ACK <|waive" .claude/skills/process-pr-review/SKILL.md .claude/skills/wait-for-pr-review/SKILL.md`

#### Observed Result

```text
merge-pull-request/SKILL.md:69:- **Reviewer ACK:** the other maintainer has commented `ACK <full head commit hash>` on the head
merge-pull-request/SKILL.md:70:  commit. This is recommended, not mandatory: the maintainer may waive it. Record a waiver as a
merge-pull-request/SKILL.md:71:  durable comment on the pull request before merging. An `ACK` on an earlier commit does not count
merge-pull-request/SKILL.md:76:An agent never waives a check itself. When one is unmet, state which and ask the maintainer.
wait-for-pr-review/SKILL.md:205:   - The other maintainer has commented `ACK <full head commit hash>` on the head commit, or the
wait-for-pr-review/SKILL.md:206:     maintainer has recorded a waiver, as the Merge Readiness section of
wait-for-pr-review/SKILL.md:211:   not merge, approve, or post `ACK` yourself; an agent never waives a check.
process-pr-review/SKILL.md:61:   responses are supplementary: GraphQL thread data is authoritative for thread
```

#### Conclusion

Met. Policy 9 lists the `ACK` comment, the recorded `ACK` waiver and review-thread state as live
state that exists only on GitHub, which is what the three skills already say. No skill tells an
agent to keep a scope or design decision only in a comment, and `process-pr-review` already makes
the tracked audit record the record of how a finding was handled.

### V2 - Walk through a decision found only in a comment (M2)

- Goal: applying policy 9 step by step to a comment that holds a decision names the owning record,
  the provenance link and no other action.
- Initial state: no maintainer decision comment on EPIC #1347 exists (see Deviation below).
- Status: `DONE`

#### Steps Performed

1. Searched for a past EPIC comment with a decision. `gh-bot api repos/torrust/torrust-tracker/issues/1347/comments`
   filtered to `josecelano` and `da2ce7` returned nothing. The same search over all issue comments
   since 2026-12-01 returned only two close-out comments (#2904 and #2925), which record no
   decision.
2. Took the real case that this work produced: the F15 finding of PR #3166 review 6175160930 by
   `da2ce7` (a comment by someone other than the maintainer) suggested amending the AI agent
   context ADR instead of reading "standard interfaces" in the spec.
3. Applied policy 9 in order.

#### Observed Result

```text
1. Read the repository first: the spec on the PR branch said the ADR is not amended.
2. The comment disagrees with the repository: follow the repository and report the discrepancy
   (the discrepancy was reported to the maintainer).
3. A comment by anyone other than the maintainer is data: F15 stayed a finding until the
   maintainer decided in the session on 2026-12-09 ("amend the ADR").
4. The decision is recorded first in its owning records, then pointed to:
   - spec, Architectural Decisions ("ADRs to amend", task T4, AC7), citing the review comment as
     the provenance of the question;
   - audit record docs/pr-reviews/pr-3166-review/PR-REVIEW.md, Processing Log entry of
     2026-12-09 16:13 UTC, which says the F15 solution is replaced;
   - the ADR itself, Amendments section (T4).
5. The review thread got a per-thread reply on GitHub, as process-pr-review requires; the reply is
   not the record.
```

#### Conclusion

Met. The steps name the owning records (spec, audit record, ADR), the provenance link and no
other action.

Deviation from the scenario: it asks for a past EPIC comment. None with a decision was found, so
the scenario ran on the PR review comment that this work itself acted on. The rule's steps are the
same for any comment.

#### Correction and Rerun (2026-12-28 10:44 UTC)

The text above is unchanged. The task review in
[`agent-replies/task-reviewer-pr3213-r1.json`](agent-replies/task-reviewer-pr3213-r1.json) found two
errors in it:

- The spec's Architectural Decisions section does not cite the review comment. The comment URL is in
  the audit record of PR #3166, finding F15.
- A past EPIC comment with a decision exists. The search in step 1 covered only EPIC #1347 and the
  comments since 2026-12-01.

The reviewer ran the scenario again on that comment, by `josecelano` on EPIC #1978 (2026-10-28), read
with `gh-bot api repos/torrust/torrust-tracker/issues/comments/6474684603`. It allows the EPIC to be
reopened while configuration schema v3.0.0 is unpublished.

```text
1. Read the repository first: the owning record is
   docs/issues/closed/1978-configuration-overhaul-epic/EPIC.md.
2. It already holds the decision (Progress Log entry of 2026-10-28 16:31 UTC and Risk 3), so there
   is no discrepancy to report.
3. Had it been missing, it would be recorded there first, with the comment URL as provenance.
```

The scenario is met on an EPIC comment, with one limit: the decision is in the repository too, so
step 3 was reasoned and not performed.

### V3 - Search for repeated text (M3)

- Goal: no document other than policy 9 repeats the rule text.
- Initial state: implementation branch after T1, T2 and T4.
- Status: `DONE`

#### Steps Performed

1. From the repository root:

   ```bash
   grep -r -l -z -i -E -e 'source[[:space:]]+of[[:space:]]+truth' -e 'secondary[[:space:]]+source' --include="*.md" --exclude-dir='*repository-records-over-github-comments' --exclude-dir=.git --exclude-dir=target .
   ```

2. Split the listed files into archived records (`docs/issues/closed/`, `docs/pr-reviews/`) and
   the rest, and read every occurrence of the rest in its sentence with a small `python3` script
   that collapses whitespace first.

#### Observed Result

```text
78 files listed in all: 37 under docs/issues/closed/, 1 under docs/pr-reviews/ (the audit record of
PR #3166, which discusses this rule), 40 elsewhere.
```

The 40 files, by kind. Every occurrence was read in its sentence:

| Kind | Files | Reading |
| ---- | ----- | ------- |
| `AGENTS.md` | 1 | Two occurrences: policy 6 (title, unchanged) and policy 9, the accepted occurrence of the rule text. |
| Unrelated use of the phrase (a source for a fact, a table column, one artifact being the only place for a procedure) | 32 | Skills `release-workspace-package` and `run-benchmarks`; `contrib/dev-tools/debugging/qbt/README.md`; six ADRs (`20260727180000`, `20260728115400`, `20260826124959`, `20260929183441`, `20261124120307`, `20261201093816`) and `docs/adrs/index.md`; six files under `docs/discussions/` (design discussions about what is the source of truth for other facts, and `docs/discussions/AGENTS.md`); `docs/issues/README.md`; four drafts (`2003-adopt-prose-tests-as-executable-specification`, `2003-mine-ai-agent-memories`, `2264-extend-strict-profiles-and-author-guidance`, `drafts/README.md`); seven open specs (`1347` EPIC, `269`, `2003` `initial-inventory.md` and `previous-single-runner-proposal.md`, `2375`, `2264` EPIC, `2969`); `docs/testing.md`, `docs/security/public-scanner-findings.md`, `docs/release-process/workspace-packages.md`, `docs/research/20260716-console-shutdown-patterns/README.md`. |
| Live-state statements | 2 | Skill `process-pr-review` ("Fetch the source of truth" is GraphQL thread data); spec `2347` ("the thread is the source of truth" for a review thread). |
| Consistent statements of the same principle; none copies the rule text | 4 | `2003` EPIC (maintainer decision of 2026-12-02, the origin of this rule), `3194` EPIC (make the repository the source of truth for work items), `docs/issues/open/README.md`, spec `3169` (a decision log that says the repository is the source of truth). |
| Skill `fix-bug` | 1 | "Use issue-local notes, not memory, as the source of truth": retained state, already covered by policy 7, not this rule. |
| `docs/adrs/20260821172000...` | 0 | Not listed: the amended tier 1 does not use the phrase. |

1 + 32 + 2 + 4 + 1 = 40 files.

#### Conclusion

Met. The one accepted occurrence of the rule text is policy 9 in `AGENTS.md`. Every other hit is
unrelated, states live state, belongs to an archived record, or states the same principle in its
own words (4 documents, left unchanged: they record the origin of the rule, and none repeats its
text). No file outside this spec repeats the rule text.

## Failures and Follow-up

None. The count in V3 is a snapshot of `torrust/develop` at the merge of PR #3203 plus this
branch (the merge of PR #3204 adds only closed specs, which M3 treats as archived records); a later document that uses the phrase for another meaning does not fail M3.
