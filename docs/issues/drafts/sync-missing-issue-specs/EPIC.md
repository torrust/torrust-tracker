---
schema-version: 1
doc-type: epic
status: draft
epic: null
github-issue: null
spec-path: docs/issues/drafts/sync-missing-issue-specs/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-03 17:27"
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

# EPIC #[To be assigned] - Give Every Open GitHub Issue Its Spec in the Repository

**Parent EPIC:** none.

## Goal

Make the repository the source of truth for the work items: every open GitHub issue that is meant to be worked on has a
folder-style specification under `docs/issues/open/`, and the GitHub issue points at it, not the reverse. An open issue
that deliberately has no specification has a recorded reason in this EPIC, and an obsolete one is closed.

## Why This Is Needed

On 2026-12-02 (base `torrust/develop` at `7db78c6a5`) 45 open issues of `torrust/torrust-tracker` had no folder under
`docs/issues/open/`, `docs/issues/drafts/` or `docs/issues/closed/` (matched by the leading issue number of the
folder name). Their scope lives only in GitHub issue bodies and comments, which agents cannot review in a pull request
and which drift from the repository. Two of the 45, #2986 and #3095, are handled outside this EPIC: the progress log of
EPIC #1347 (entry of 2026-12-02 18:04 UTC) lists both as open follow-ups "filed and handled outside this EPIC", and the
coordinator session of EPIC #1347 owns their specs. No batch here covers them. The GitHub parent links cannot be read
from the repository; if they show a different parent, the maintainer says so. This EPIC covers the other 43.

Process facts that shape the plan (from `create-issue` and `docs/issues/*/README.md`):

- A spec for an issue that already exists goes to `docs/issues/open/{number}-{slug}/ISSUE.md` (`EPIC.md` for an
  EPIC), with `{number}-{epic}-{slug}` for a sub-issue. `docs/issues/drafts/` is only for issues not yet on GitHub.
- Each spec is written faithfully from the GitHub issue body and comments. No scope is invented; unknowns are open
  questions.
- Spec-only pull requests use `Related to #n`, never `Closes #n`.

## Scope

### In Scope

- One specification per issue of the six batches below, written from the issue body.
- Rows in the Subissues tables of EPIC #2003 and EPIC #2278 for the issues that belong to them (see Open Question 3).
  EPIC #2758 needs none from here: on `develop` its table already has rows 14 (#3122) and 15 (#3125), and it keeps #3124
  outside the EPIC by a maintainer decision.
- Updating `docs/issues/open/README.md`, whose note says that not every open issue has a spec and that specs are added
  when work starts: it is done in the close-out of this EPIC, once the plan has been carried out.
- An EPIC specification for #1457 (Docker Security Overhaul), which has five sub-issues on GitHub and no spec.
- Recording the skip list and the close decisions in this EPIC.

### Out of Scope

- Implementing any of the issues.
- #2986 and #3095 (handled outside this EPIC, see above).
- Changing the scope of an issue while copying it into a spec. A scope change is a separate maintainer decision on the
  issue itself.
- Closing GitHub issues. Only the maintainer closes them; this EPIC lists the proposals.

## Triage of the 43 Issues

| Group | Issues | Decision |
| --- | --- | --- |
| Batch 1 | #3124 | Create a spec (follow-up of #2766, outside EPIC #2758). #3122 and #3125 are rows 14 and 15 of EPIC #2758, whose issue sessions write their specs first |
| Batch 2 | #2969, #2972, #2973, #2974, #2976, #2977, #2978, #2979, #2980, #2981 (parent #2003), #2982 (parent #2278) | Create specs |
| Batch 3 | #3069, #3085, #2941, #3058, #3087, #2332 | Create specs; #2332 is partly fixed on `develop` (`security/` is now in `docs/index.md`), verify first. #3137 had no spec at the base but has one on `develop` since #3141, so it is out. #2941's issue says its spec is written with the implementation PR: the batch session asks the maintainer whether to write it earlier |
| Batch 4 | #1457 (EPIC), #1458, #1461 | Create an EPIC spec and two specs; #1459, #1460, #1463 are already archived |
| Batch 5 | #1372, #909, #1676, #831 | Create specs (benchmarking and profiling) |
| Batch 6 | #317, #977, #1166, #163, #73, #1651, #1448 | Create specs, lowest priority; the discussion and research items are Open Question 4 |
| Skip | #633 (Roadmap), #601 (Live Demo status), #2429 (templated documentation), #2877 (WebTorrent) | No spec. #633 and #601 are tracking pages with no work item. The discussions of #2429 and #2877 already live in `docs/discussions/2429-templated-documentation/` and `docs/discussions/2877-webtorrent-support/` |
| Decide | #1775, #968, #1554, #70 | Open Questions 1 and 2 |

The lists are dated at the base `7db78c6a5`. `develop` moves while this EPIC is open (since the base it added the spec of #3137
and rows 14 and 15 of EPIC #2758), so each batch session rechecks its list against `develop` and `gh issue list` when
it starts, and removes any issue that gained a spec in the meantime.

Checks done against `develop` on 2026-12-02: #3069 (the upload workflow still triggers on `Generate Coverage Report (PR)`
while the generator is named `Generate Coverage Reports (PR)`), #3085, #2941 (the `uncommon_codepoints` allow, the
second `allow` block, is still in `packages/udp-protocol/src/lib.rs`), #3087 (the three `span.record("request_id", ...)` calls are still there) and #3125
(`set -x` is still in `share/container/entry_script_sh`) are still real. #1775 is already done by #2765 (PR #2901):
`console/tracker-client/src/bin/` holds only `tracker_client.rs`.

## Open Questions for the Maintainer

1. **#1775 (remove the legacy client binaries):** it was done by #2765 (PR #2901). Close it as completed, with no
   spec? Recommended: yes.
2. **#968 (Keep-Alive behind CloudFlare, an Actix report; the tracker uses Axum), #1554 (deb packages, no plan), #70
   (release binaries, empty body) and #1448 (2025 demo-log noise):** close them, or keep them open and write a spec?
   Recommended: close #968 and #1448 as obsolete; keep #70 and #1554 as wishes without a spec until someone plans them.
3. **Editing other EPICs:** may the batch sub-issues add rows to the Subissues tables of the #2003 EPIC spec and the
   #2278 one (for #2982)? Recommended: yes, each in the PR of its batch, rows only. #2758 needs none (see Scope).
4. **Old backlog:** skip the discussion and research items (#163, #977, #73, #1651) and write specs only for #317, #1166
   and #1448 (if kept)? #1166 is not only a discussion: the specs of EPIC #2387 and EPIC #2993 treat it as the owner of
   the request-handling log levels. Recommended: write all seven, copied faithfully with `status: planned` (an allowed
   frontmatter value), because a spec costs little and removes the gap; but it is the maintainer's call.
5. **Batch 2 size:** one pull request for eleven specs, or two of about five? Recommended: two.
6. **Spec link on each issue:** may the batch session post a `Spec: <link>` comment on each GitHub issue after its spec
   is merged, so the issue points to the spec? The link is a permalink to the merge commit, because a link to
   `docs/issues/open/...` on `develop` breaks when the spec moves to `docs/issues/closed/`. Recommended: yes, one
   comment per issue, as josecelano-bot. If the maintainer chooses another way, the verification scenario below follows it.
7. **Model and parallelism:** specs are copy-work from the issue bodies. Run one batch session at a time on a cheaper
   model, or two in parallel? Recommended: one at a time, in the order below, because the maintainer reviews each PR.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`. Each batch is one sub-issue with one spec pull request and one
session. The sub-issues are created only after the maintainer approves this EPIC.

| Order | Issue | Local Spec | Status | Notes |
| ----- | ----- | ---------- | ------ | ----- |
| 1 | #[To be assigned] - Spec for the shared CLI output contract crate (#3124) | `docs/issues/open/{number}-{epic}-spec-3124-shared-cli-output-crate/ISSUE.md` | TODO | Smallest; no EPIC table row (EPIC #2758 keeps #3124 outside it) |
| 2 | #[To be assigned] - Specs for the #2003 and #2278 children (#2969 to #2982) | `docs/issues/open/{number}-{epic}-specs-2003-children/ISSUE.md` | TODO | Adds EPIC table rows; may be two sub-issues (Open Question 5) |
| 3 | #[To be assigned] - Specs for recent bugs and chores (#3069, #3085, #2941, #3058, #3087, #2332) | `docs/issues/open/{number}-{epic}-specs-recent-bugs-and-chores/ISSUE.md` | TODO | Verify #2332 first; bugs carry the `fix-bug` sections |
| 4 | #[To be assigned] - Specs for the Docker Security Overhaul (#1457, #1458, #1461) | `docs/issues/open/{number}-{epic}-specs-docker-security-overhaul/ISSUE.md` | TODO | One `EPIC.md` for #1457 and two `ISSUE.md` |
| 5 | #[To be assigned] - Specs for benchmarking and profiling (#1372, #909, #1676, #831) | `docs/issues/open/{number}-{epic}-specs-benchmarking-and-profiling/ISSUE.md` | TODO | #1372 is itself an EPIC on GitHub |
| 6 | #[To be assigned] - Specs for the old backlog (#317, #977, #1166, #163, #73, #1651, #1448) | `docs/issues/open/{number}-{epic}-specs-old-backlog/ISSUE.md` | TODO | Lowest priority; contents depend on Open Questions 2 and 4 |

## Delivery Strategy

Order: the issues that other specs already reference come first (1, 2), then the recent bugs (3), then the older work
(4 to 6). The order is a schedule, not a file dependency: batches 1, 2 and 4 touch different EPIC tables.

Per batch, the sub-issue session follows the `create-issue` skill for the specs and the `open-pull-request` skill for the
pull request (this EPIC adds no other process): write the specs from the issue
bodies (original problem statement kept, unknowns as open questions), set the frontmatter (`github-issue`, `epic`,
`spec-path`, `status`, `last-updated-utc`), run `linter all` and the frontmatter validator, and open one spec-only
pull request that says `Related to #n`. A batch does not edit the body of a GitHub issue. Once its spec PR is merged,
the batch session posts one comment on each issue with the link to the merged spec (a short `Spec:` line), as
josecelano-bot, if the maintainer approves this in Open Question 6; this is how each GitHub issue comes to point to its
spec. The close decisions stay with the maintainer.

For these sub-issues the default completion policy of the template applies with one adaptation: automatic checks
(`linter all` and the frontmatter validator) pass, every issue of the batch has a spec whose frontmatter matches its
folder, and the EPIC table rows named in the batch exist. The manual verification has two scenarios, with the commands
and their output recorded in the issue-local `manual-verification-evidence.md` of the batch sub-issue (its status in the
sub-issue's progress log):

1. Before the merge, on the pull request branch: open each spec of the batch by its path, and check that the folder name,
   `github-issue`, `spec-path` and `epic` agree with the issue and that the body matches the issue text.
2. After the merge, only if Open Question 6 is approved: open each comment link posted on the issues and check that it
   resolves to the merged spec. If the maintainer chooses another way to link the issues, this scenario follows it. The
   result is recorded in the batch's close-out pull request, which moves the sub-issue spec to `docs/issues/closed/`.

No exception to the template's manual verification rule is claimed.

### Phase 1: Referenced work

- Outcome: batches 1 and 2 merged.
- Exit criteria: every issue of the two batches has a spec in `docs/issues/open/`, and EPIC #2003 and EPIC #2278 list
  their children (Open Question 3).

### Phase 2: Remaining work

- Outcome: batches 3 to 6 merged and the skip and close decisions recorded.
- Exit criteria: the triage table has no `Decide` row left, and a script check lists no open issue without a folder
  other than the skip list and #2986 and #3095 (handled outside this EPIC), and `docs/issues/open/README.md` no longer
  says that most open issues have no spec.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [ ] Epic spec reviewed and approved by user/maintainer
- [ ] Open questions answered by the maintainer
- [ ] GitHub epic issue created and issue number added to this spec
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
- 2026-12-02 18:36 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Addressed CodeRabbit round 1 on PR #3149: spec-link comment step and Open Question 6, manual verification scenario, #2986 and #3095 exempt from the exit check.
- 2026-12-03 17:27 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Addressed the review of da2ce7 and the two follow-ups of CodeRabbit on PR #3149 (`docs/pr-reviews/pr-3149-review/PR-REVIEW.md`): batches rechecked against `develop`, `status: planned`, manual verification evidence file and checkpoint, link form, README update, #2278 in Phase 1, `--limit` in AC1.

## Acceptance Criteria

- [ ] AC1: Every issue of the triage table that is not on the skip list or closed has a spec in `docs/issues/open/`. The
  open issues without a folder at close-out are only the skip list and #2986 and #3095.
- [ ] AC2: The skip list and every close decision are recorded here with the reason.
- [ ] AC3: Every spec matches its GitHub issue body; no scope was added and unknowns are open questions.
- [ ] AC4: The EPIC tables of #2003 and #2278 list their children, as the maintainer decided in Open Question 3.
- [ ] AC5: `linter all` and the frontmatter validator pass in every batch pull request.
- [ ] AC6: Every issue with a spec has a comment (or, if the maintainer decides otherwise, another recorded way) that
  points to its merged spec, and the manual verification scenario is recorded per batch.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | `gh issue list --repo torrust/torrust-tracker --state open --limit 1000 --json number` (a limit above the number of open issues, so the list cannot be truncated) compared with `docs/issues/` folders, recorded at close-out |
| AC2 | TODO | This spec |
| AC3 | TODO | Batch pull requests |
| AC4 | TODO | Batch 2 pull request |
| AC5 | TODO | Batch pull request checks |
| AC6 | TODO | Issue comments and the `manual-verification-evidence.md` of each batch |

## Risks and Trade-offs

- A spec copied from a years-old issue may describe code that no longer exists. Mitigation: the batch session checks
  each claim against `develop` and marks stale parts as open questions instead of rewriting scope.
- Specs for discussion issues add maintenance cost. Mitigation: Open Question 4 lets the maintainer skip them.
- New issues are filed while this EPIC runs. Mitigation: the final acceptance check re-runs the comparison of open
  issues with `docs/issues/`.

## References

- Related issues: #1347 (handles #2986 and #3095), #2003, #2278, #2758, #1457, #1775, #2765
- Process: `.claude/skills/create-issue/SKILL.md`, `docs/issues/README.md`
