---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 3194
spec-path: docs/issues/open/3194-sync-missing-issue-specs/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-28 18:00"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/README.md
    - docs/issues/open/README.md
    - docs/issues/drafts/README.md
---

<!-- skill-link: create-issue -->

# EPIC #3194 - Give Every Maintainer Issue Its Spec in the Repository

**Parent EPIC:** none.

## Goal

Make the repository the source of truth for the work items. A GitHub issue opened by a maintainer (josecelano or
da2ce7) has a folder-style specification in the repository. Issues of that kind that were filed before this rule, when
GitHub was the only record, are called **legacy issues**; this EPIC gives each of them its spec. An issue opened by
someone who is not a maintainer stays GitHub-only until a maintainer decides to work on it; the maintainer then writes
the official spec.

## Why This Is Needed

On 2026-12-02 (base `torrust/develop` at `7db78c6a5`) 45 open issues of `torrust/torrust-tracker` had no folder under
`docs/issues/open/`, `docs/issues/drafts/` or `docs/issues/closed/` (matched by the leading issue number of the
folder name). Their scope lives only in GitHub issue bodies and comments, which agents cannot review in a pull request
and which drift from the repository. Issues of josecelano-bot are treated as josecelano's, because the bot acts for him.

## Maintainer Decisions (2026-12-08)

The maintainer decided these in the session of this EPIC; they replace the open questions of the first draft.

1. **A legacy issue gets a spec even when it is done.** A done or obsolete legacy issue gets its spec in
   `docs/issues/closed/` in a spec-only pull request whose body says `Closes #N`, so merging it closes the issue and
   the repository keeps the record. We do not ask the maintainer to close it by hand.
2. **Issues of non-maintainers stay GitHub-only.** No spec and no comment, not even a recommendation to close:
   #70, #73, #317, #968, #1554, #2877 and #3087. Only josecelano and da2ce7 are maintainers. The maintainer decides what
   to do with them when he starts working on one.
3. **No owner is assigned in this sync.** It is convenient to check whether an issue belongs to an existing EPIC, or
   whether some could form a new one, and a batch session may set `epic:` when the parent is explicit. Assigning
   an owner is not part of this EPIC. #2986 and #3095 are therefore written like the others, in a batch here.
4. **Legacy specs are copied, not reviewed.** Every legacy spec is a copy of the GitHub issue (body and comments),
   written as an open spec whatever the state of the issue, and it says so in a visible note: it was copied when the
   repository record was created and was not reviewed against the code. The sync does not review any issue, because that
   would cost too much time. A spec, however old, is a description of something that happened in the past: when work on
   the issue starts, the issue is analysed again and compared with the current code, even if it was opened two days
   ago.
   "Open spec" is about the content, not the folder: the folder follows the state of the issue, so the spec of an issue
   that is already done goes to `docs/issues/closed/` (decision 1), also when the issue was closed after the triage
   (maintainer, 2026-12-25, in the session chat of the coordinator of this EPIC; answers finding F7 of the review record
   of PR #3346).
5. **Special cases.**
   - #633 (Roadmap): will become its own document in the repository; it is not yet decided whether it is an EPIC or a
     special document. Its spec only says that, and keeps a link to the issue instead of copying its body.
   - #601 (Live Demo status): its spec is written and the issue is closed with it. A link to the tracker demo repository
     can be added to the README if the demo is enabled again; it was disabled some months ago until some policies are
     defined.
   - #2429 (templated documentation): converted into a discussion (`docs/discussions/2429-templated-documentation/`),
     whose path is discussion, then feature spec, then issue spec. Its spec only says that the issue is still in the
     discussion phase and points to the discussion documents, and keeps a link to the issue instead of copying its body.
     Both specs are exempt from the "matches the issue body" checks (the delivery check and AC2); they are still marked
     as not reviewed.
6. **EPIC rows.** The batches add a row for each child to the Subissues tables of EPIC #2003 and EPIC #2278: rows only,
   appended at the end, status `TODO`; the maintainer orders them when he schedules the work.
7. **The #2003 children are two pull requests**, not one.
8. **No spec-link comments on GitHub.** The batches do not edit or comment on the GitHub issues.
9. **One batch at a time, on Sonnet 5.5**, in the order of the Subissues table; the review rounds of each pull request
   run on Opus 5.5 when the maintainer switches the model.
10. **Where the two legacy-issue rules are written.** Decisions 1 and 2 are added to the `create-issue` skill and to
    `docs/issues/open/README.md` in the pull request of this EPIC spec (the maintainer allowed it), so the batches
    follow a documented process.

## Scope

### In Scope

- A spec for each legacy issue listed in the triage table, copied from the issue and marked as not reviewed.
- Rows in the Subissues tables of EPIC #2003 and EPIC #2278 for their children (decision 6).
- An EPIC specification for #1457 (Docker Security Overhaul), which has five sub-issues on GitHub and no spec.
- The wording of the two legacy-issue rules in `create-issue` and `docs/issues/open/README.md` (decision 10).

### Out of Scope

- Implementing any of the issues, reviewing them against the code, or changing their scope.
- Specs for the issues of non-maintainers (decision 2).
- The specs of #3122 and #3125: they are rows 14 and 15 of EPIC #2758, whose issue sessions write the specs first. This
  EPIC does not write them, and the final comparison of open issues with `docs/issues/` waits for them.
- Closing issues by hand, and any comment on a GitHub issue.

## Triage of the Legacy Issues

| Batch | Issues | Decision |
| --- | --- | --- |
| 1 | #1775, #601 | Specs in `docs/issues/closed/`; the pull request says `Closes #1775` and `Closes #601` (decisions 1 and 5). #1775 was done by #2765 (PR #2901) |
| 2 | #3124, #2986, #3095, #3069, #3085, #2941, #3058, #2332 | Copied specs. #2941's issue says its spec is written with the implementation pull request: the batch asks the maintainer whether to write it now; if he defers it, the batch skips #2941 and the exit criteria and AC1 exclude it until its implementation pull request writes the spec |
| 3 | #2969, #2972, #2973, #2974, #2976, #2977 | Copied specs, children of EPIC #2003; rows in its table |
| 4 | #2978, #2979, #2980, #2981 (children of EPIC #2003) and #2982 (child of EPIC #2278) | Copied specs; rows in both tables |
| 5 | #1457 (EPIC), #1458, #1461 | An EPIC spec and two specs; #1459, #1460 and #1463 are already archived |
| 6 | #1372, #909, #1676, #831 | Copied specs (benchmarking and profiling); #1372 is an EPIC on GitHub |
| 7 | #163, #977, #1166, #1448, #1651, #633, #2429 | Copied specs; #633 and #2429 are the special cases of decision 5 |
| Not here | #70, #73, #317, #968, #1554, #2877, #3087 | GitHub-only (decision 2) |
| Not here | #3122, #3125 | Written by the issue sessions of EPIC #2758 |

The lists are dated at the base `7db78c6a5`. `develop` moves while this EPIC is open (since the base it added the spec of #3137
and rows 14 and 15 of EPIC #2758), so each batch session rechecks its list against `develop` and `gh issue list` when it
starts, and does not write a duplicate spec for an issue that gained one in the meantime. It still adds the EPIC table
row for that issue if the row is missing. It does not review the content of the issues.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`. Each batch is one sub-issue with one spec pull request and one
session. The sub-issues are created only after the maintainer approves this EPIC; the maintainer links them on GitHub.

| Order | Issue | Local Spec | Status | Notes |
| ----- | ----- | ---------- | ------ | ----- |
| 1 | #3201 - Closed specs for #1775 and #601 | `docs/issues/closed/3201-3194-specs-closed-legacy-issues/ISSUE.md` | DONE | PRs #3204 (closed specs of #1775 and #601) and #3214 (close-out of the #3201 spec) merged; #3201 closed |
| 2 | #3333 - Specs for recent bugs and chores (#3124, #3069, #3085, #2941, #3058, #2332) | `docs/issues/closed/3333-3194-specs-recent-bugs-and-chores/ISSUE.md` | DONE | PRs #3334 (six copied specs) and #3346 (close-out of the #3333 spec) merged; #3333 closed. #2986 and #3095 were skipped (specs already in `docs/issues/closed/`). #2941 was included (maintainer, 2026-12-22). The specs of #3069 and #3058 moved to `docs/issues/closed/` (decision 4) |
| 3 | No sub-issue - Specs for the #2003 children, part 1 (#2969 to #2977) | None | DONE | Not needed: PR #3162 (EPIC #2003) added the six specs and rows 27 to 32 of the EPIC #2003 table after the triage |
| 4 | No sub-issue - Specs for the #2003 and #2278 children, part 2 (#2978 to #2982) | None | DONE | Not needed: PR #3162 added the five specs, rows 33 to 36 of the EPIC #2003 table and row 12 of the EPIC #2278 table |
| 5 | #[To be assigned] - Specs for the Docker Security Overhaul (#1457, #1458, #1461) | `docs/issues/open/{number}-3194-specs-docker-security-overhaul/ISSUE.md` | IN_PROGRESS | One `EPIC.md` and two `ISSUE.md` |
| 6 | #[To be assigned] - Specs for benchmarking and profiling (#1372, #909, #1676, #831) | `docs/issues/open/{number}-3194-specs-benchmarking-and-profiling/ISSUE.md` | TODO | #1372 is itself an EPIC on GitHub |
| 7 | #[To be assigned] - Specs for the old backlog and the special cases (#163, #977, #1166, #1448, #1651, #633, #2429) | `docs/issues/open/{number}-3194-specs-old-backlog/ISSUE.md` | TODO | Decision 5 gives the content of #633 and #2429. #1166 is skipped: it was closed on 2026-12-24 and its spec is in `docs/issues/closed/` |

## Delivery Strategy

Order: the recent issues first (1, 2), then the #2003 children (3, 4), then the older work (5 to 7). The order is a
schedule, not a file dependency: batches 3 and 4 edit the EPIC #2003 table and must not run at the same time.

Per batch, the sub-issue session follows the `create-issue` skill for the specs and the `open-pull-request` skill for the
pull request (this EPIC adds no other process): copy the issue body and comments into the spec without changing the
scope, mark the spec as copied and not reviewed, set the frontmatter (`github-issue`, `epic`, `spec-path`, `status`,
`last-updated-utc`), run `linter all` and the frontmatter validator, and open one spec-only pull request that says
`Related to #n` (batch 1 says `Closes #n`). A batch does not edit or comment on a GitHub issue.

For these sub-issues the default completion policy of the template applies with one adaptation: automatic checks
(`linter all` and the frontmatter validator) pass, every issue of the batch has a spec whose frontmatter matches its
folder (except an issue the maintainer defers, such as #2941), and the EPIC table rows named in the batch exist. The manual verification scenario runs on the pull request
branch before the merge: open each spec of the batch by its path, and check that the folder name, `github-issue`,
`spec-path` and `epic` agree with the issue and that the body matches the issue text. The commands and their output are
recorded in the issue-local `manual-verification-evidence.md` of the batch sub-issue (its status in the sub-issue's
progress log). For batch 1 the evidence also records that the pull request body carries the closing keywords. No
exception to the template's manual verification rule is claimed.

### Phase 1: Recent work

- Outcome: batches 1 to 4 merged.
- Exit criteria: every issue of those batches has a spec (except #2941 if the maintainer defers it), and the tables of EPIC #2003 and EPIC #2278 list their children.

### Phase 2: Older work

- Outcome: batches 5 to 7 merged.
- Exit criteria: a script check lists no open issue without a folder other than the issues of non-maintainers
  (decision 2), a deferred #2941, and #3122 and #3125, whose specs come from EPIC #2758; those two are checked again when
  their specs exist.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer (PR #3149, merged 2026-12-09)
- [x] Open questions answered by the maintainer (2026-12-08)
- [x] GitHub epic issue created and issue number added to this spec (#3194)
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:58 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Drafted the EPIC from the triage of the 43 issues without a spec; no per-issue spec is written until the maintainer approves it.
- 2026-12-03 17:27 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Addressed the review of da2ce7 and the two follow-ups of CodeRabbit on PR #3149 (`docs/pr-reviews/pr-3149-review/PR-REVIEW.md`).
- 2026-12-08 17:31 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Rewrote the EPIC for the maintainer decisions of 2026-12-08 (legacy-issue rules, external issues GitHub-only, copied unreviewed specs, special cases, seven batches) and addressed the third review of da2ce7 (findings F23 to F29 of the review record).
- 2026-12-09 16:05 UTC - AI assistant (Claude Code, Claude Opus 5.5) - Excepted #3122 and #3125 in the first sentence of AC1 and scoped AC2 to specs created by this EPIC (findings F41 and F42 of the review record).
- 2026-12-09 16:41 UTC - AI assistant (Claude Code, Claude Opus 5.5) - The maintainer approved the EPIC (PR #3149 merged) and asked to start batch 1; created issue #3194 and moved the spec from `docs/issues/drafts/` to `docs/issues/open/`.
- 2026-12-09 20:12 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Batch 1 merged (PR #3204, sub-issue #3201): the closed specs of #1775 and #601 are in `docs/issues/closed/`, and both issues are closed. Row 1 of the Subissues table is IN_PROGRESS until the close-out of the #3201 spec (acceptance review recorded, spec moved to `docs/issues/closed/`).
- 2026-12-10 09:10 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Batch 1 close-out merged (PR #3214): the #3201 spec is in `docs/issues/closed/` and #3201 is closed. Row 1 of the Subissues table is DONE.
- 2026-12-25 19:44 UTC - AI assistant (Claude Code, Claude Opus 5.5) - Batch 2 done (sub-issue #3333 closed; PRs #3334 and #3346 merged). Row 2 of the Subissues table is DONE. The maintainer decided that the folder of a copied spec follows the state of the issue (decision 4); the specs of #3069 and #3058, closed as completed after the triage, moved to `docs/issues/closed/`.
- 2026-12-28 18:00 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Batches 3 and 4 need no work: PR #3162 (merged 2026-12-09) had already added the specs of their eleven issues and the rows of EPIC #2003 and EPIC #2278. The maintainer decided on 2026-12-28, in the session chat of the coordinator of this EPIC, to mark both rows DONE without a sub-issue and to start batch 5. Row 7 notes that #1166 already has its spec.

## Acceptance Criteria

- [ ] AC1: Every legacy issue of the triage table, except #2941 if the maintainer defers it and #3122 and #3125 (see
  below), has a spec in
  `docs/issues/open/` or `docs/issues/closed/`. The open issues without a folder at close-out are only the issues of
  non-maintainers, a deferred #2941 (until its implementation pull request writes the spec), and #3122 and #3125 until
  EPIC #2758 writes their specs.
- [ ] AC2: Every spec created by this EPIC is marked as copied from the issue and not reviewed, and matches the issue
  body (except the special cases #633 and #2429); no scope was added. A spec that already existed when its batch ran
  (and was skipped) is not checked here.
- [ ] AC3: The tables of EPIC #2003 and EPIC #2278 list their children, appended with status `TODO`.
- [ ] AC4: `linter all` and the frontmatter validator pass in every batch pull request.
- [ ] AC5: The manual verification of each batch is recorded in its `manual-verification-evidence.md`.
- [ ] AC6: The `create-issue` skill and `docs/issues/open/README.md` state the two legacy-issue rules (done in the pull
  request of this spec).

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | `gh issue list --repo torrust/torrust-tracker --state open --limit 1000 --json number` (a limit above the number of open issues, so the list cannot be truncated) compared with `docs/issues/` folders, recorded at close-out |
| AC2 | TODO | Batch pull requests |
| AC3 | TODO | PR #3162, which did the work of batches 3 and 4 |
| AC4 | TODO | Batch pull request checks |
| AC5 | TODO | `manual-verification-evidence.md` of each batch |
| AC6 | TODO | The pull request of this spec |

## Risks and Trade-offs

- A copied spec may describe code that no longer exists. This is accepted: each spec says it was not reviewed, and the
  issue is analysed again against the current code when work on it starts (decision 4).
- New issues are filed while this EPIC runs. Mitigation: the final acceptance check re-runs the comparison of open
  issues with `docs/issues/`, and new maintainer issues follow the `create-issue` skill from the start.
- A spec in `docs/issues/open/` can be read as a reviewed plan. Mitigation: the visible note of decision 4.

## References

- Related issues: #2003, #2278, #2758, #1457, #1775, #2765, #601, #633, #2429
- Process: `.claude/skills/create-issue/SKILL.md`, `docs/issues/README.md`
