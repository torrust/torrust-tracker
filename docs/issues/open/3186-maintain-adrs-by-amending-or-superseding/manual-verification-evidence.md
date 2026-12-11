---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3186-maintain-adrs-by-amending-or-superseding/ISSUE.md
last-updated-utc: "2026-12-11 16:21"
---

# Manual Verification Evidence

## Purpose

Record the manual verification of issue #3186: the maintenance rule is enough, by itself, to
patch or supersede an ADR. Both scenarios are paper walk-throughs against existing ADRs; no ADR
was modified.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11 16:21
- Artifact under test: the ADR `docs(adrs): [3186] add ADR to maintain ADRs by amending in place or
  superseding` and the skill section `docs(skills): [3186] add Maintaining an ADR to create-adr`
  of this PR.
- Operating system / environment: Linux, repository worktree on the implementation branch.
- Prerequisites and setup performed: none beyond the checkout.

## Verification Processes

### V1 - Apply the rule to a real minimal patch

- Goal: the skill alone yields a valid banner and entry.
- Initial state: ADR `20260716000000` (announce `ip` parameter) has no `## Amendments` section and no
  `## References` (checked with `grep -n '^## ' docs/adrs/20260716000000*.md`); the sibling issue
  #3175 will patch it.
- Status: `DONE`

#### Steps Performed

1. Read only the "Maintaining an ADR" section of the `create-adr` skill.
2. Apply the criterion to the #3175 change (the ADR's text about an empty `ip=` no longer matches the code
   that rejects it): the core decision (accept only IP addresses) stands, only a clause changes,
   so patch in place.
3. Draft the banner and the entry by the skill's format.

#### Observed Result

```markdown
> Amended: see [Amendments](#amendments).

## Amendments

- 2026-12-11, [issue #3175](https://github.com/torrust/torrust-tracker/issues/3175): the
  Agreement's statement about an empty `ip=` now matches the code that rejects it. The decision to
  accept only IP addresses is unchanged.
```

Placement: the ADR has no `## References`, so the section goes last (skill step 2).

#### Conclusion

Met. The skill was enough to choose "patch", place the section and write the entry without other
guidance. The entry is a draft for this check; this PR does not patch `20260716000000`.

### V2 - Apply the rule to a replacement

- Goal: the criterion gives "supersede" and the `Status` line goes directly under the title.
- Initial state: ADR `20260902074438` (supervised cancellation tree for shutdown), replaced by
  `20261021184946`.
- Status: `DONE`

#### Steps Performed

1. Apply the criterion: the shutdown order was replaced by a different design (event flow and
   draining listeners) with its own alternatives, so the decision was replaced: supersede.
2. Check where the `Status` line sits: `grep -n -B3 'Status: Superseded' docs/adrs/20260902074438*.md`.

#### Observed Result

```text
14-
15-# Adopt a Supervised Cancellation Tree for Shutdown
16-
17:- Status: Superseded by [Order shutdown by event flow and drain event listeners](20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md)
```

#### Conclusion

Met. The criterion gives "supersede", and the `Status` line follows the title with no text between
them, as decision 4 requires.

## Failures and Follow-up

None.
