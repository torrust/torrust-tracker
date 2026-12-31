---
schema-version: 1
doc-type: epic
status: draft
epic: null
github-issue: null
spec-path: docs/issues/drafts/{short-description}/EPIC.md
epic-owner: null
last-updated-utc: "YYYY-MM-DD HH:MM"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# EPIC #[To be assigned] - {Title}

## Goal

Describe the high-level outcome this EPIC should deliver.

## Why This Is Needed

Describe the current pain, risk, or missed opportunity.

## Scope

### In Scope

- Item 1
- Item 2

### Out of Scope

- Item 1
- Item 2

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| Order | Issue                                | Local Spec                                  | Status | Notes                  |
| ----- | ------------------------------------ | ------------------------------------------- | ------ | ---------------------- |
| 1     | #[To be assigned] - {Subissue title} | `docs/issues/open/{number}-{slug}/ISSUE.md` | TODO   | {Dependencies/remarks} |
| 2     | #[To be assigned] - {Subissue title} | `docs/issues/open/{number}-{slug}/ISSUE.md` | TODO   | {Dependencies/remarks} |

## Delivery Strategy

Describe rollout phases, dependency order, and merge strategy.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Assess each scope within the subissue as the "Manual Verification Applicability" section of
   `.claude/skills/create-issue/SKILL.md` requires. Link `manual-verification-evidence.md` for
   executed scenarios and the subissue's applicability record for every other scope. An epic-wide
   decision cannot cover individual subissues.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an
   issue-local retrospective for reusable lessons, material design changes, or
   meaningful deviations from the plan; otherwise record why one was unnecessary
   in the issue progress log.

### Phase 1

- Outcome
- Exit criteria

### Phase 2

- Outcome
- Exit criteria

## Progress Tracking

### Workflow Checkpoints

- [ ] Epic spec drafted in `docs/issues/drafts/`
- [ ] Epic spec reviewed and approved by user/maintainer
- [ ] GitHub epic issue created and issue number added to this spec
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: applicable manual verification scenarios executed and recorded in its `manual-verification-evidence.md`
- [ ] For each implemented subissue with a non-applicability record: record approved by the maintainer and confirmed by the independent reviewer
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update at the end of this list, not at the end of the document.
When an AI agent did the work, name its model after the agent, for example
`GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to the
model that produced them.

The log is append-only: never change or delete an entry. Correct a wrong entry with a new dated entry
that names the one it corrects.

Spec progress logs follow the rules in "Statements in Your Own Records" of
`.claude/skills/process-pr-review/SKILL.md`, including when to write an entry about a push, reply
or resolution and where its time comes from.

Take `last-updated-utc` and the time of an entry from the clock (`date -u`), read right before the
edit. An entry about an event whose time Git, the command output or GitHub gives takes that time
instead. A decision given in a session takes `date -u` when it is recorded, and the entry also names
the date of the decision when that is another day. No time is later than the commit that records it.

- YYYY-MM-DD HH:MM UTC - {Role/Agent (model)} - {Update summary} - {Links to evidence}

## Acceptance Criteria

- [ ] All required subissues are created and linked.
- [ ] Implementation order is explicit and justified.
- [ ] Dependencies and blockers are documented and current.
- [ ] Epic status reflects actual state of linked subissues.
- [ ] Every completed subissue includes automated verification evidence.
- [ ] MV: Each completed subissue shows passing scenarios or approved, independently reviewed non-applicability for each scope.
- [ ] Every completed subissue includes post-implementation acceptance criteria review.
- [ ] Every completed subissue includes an implementation completion review.
- [ ] Documentation and governance updates are included when required.

### Acceptance Verification

Record the manual verification (MV) outcome by subissue and scope in the evidence cell. Include both
outcomes for mixed work. Keep MV `TODO` while any scenario is blocked, failed or outstanding,
or any substitute results, explicit approval or independent confirmation are missing.
An infeasible bug reproduction or recheck still follows
`.claude/skills/fix-bug/SKILL.md`.

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                                             |
| ----- | ---------------------- | -------------------------------------------------------------------------------------------------------------------- |
| AC1   | TODO                   | {issue/spec/PR links}                                                                                                |
| AC2   | TODO                   | {issue/spec/PR links}                                                                                                |
| MV    | TODO                   | {subissue and scope}: `Executed` {scenario evidence} or `Approved non-applicability` {reviewed subissue record link} |

## Risks and Trade-offs

- Risk 1 and mitigation
- Risk 2 and mitigation

## References

- Related issues: #{number}
- Related PRs: #{number}
- Related ADRs: `docs/adrs/...`
