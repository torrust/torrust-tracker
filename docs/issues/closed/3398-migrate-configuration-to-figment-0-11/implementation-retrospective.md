---
semantic-links:
  skill-links:
    - handle-secrets
    - review-task
  related-artifacts:
    - docs/issues/closed/3398-migrate-configuration-to-figment-0-11/ISSUE.md
    - packages/configuration/src/secret_options.rs
---

# Implementation Retrospective — Migrate the configuration package to `figment` 0.11 (#3398)

## Purpose

Record what changed between the plan and the result. This is a blameless review of the approach.

## Outcome

The package uses `figment` 0.11 and an error does not show a secret for any of the shapes tried. The
[specification](ISSUE.md) has the two accepted limitations.

## What Went Well

1. The specification listed every kind of error and whether it can carry a value. The tests of T2
   follow that table, and exactly the kinds it named failed first.
2. The independent task review loaded many shapes of configuration instead of reading only the tests.
   It found two leaks that the acceptance criteria did not name.

## What Changed During Implementation

- **The rule of the paths was redesigned (T7).** T3 added a list of exceptions for one table, which
  was the shape already known. The same mistake was possible in `http_api`, and the exceptions also
  covered what is below them. The rule now looks at the relation between the path of the error and the
  path of the secret, so a new secret option needs one entry and no list.

## Lessons

1. A leak found in one shape is an example, not the defect. Before the fix, ask which other options and
   shapes have the same cause. Here: every table that contains a secret, written as a string, as an
   array or as another table.
2. An acceptance criterion that names one shape can pass while the goal fails. The review compared the
   work with the goal, and that is what found the two leaks.

## Follow-up

None. The lessons are about this module, and its documentation and tests hold the rule.
