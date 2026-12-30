---
spec-path: docs/issues/closed/3125-2758-entry-script-shell-trace-on-stderr/implementation-retrospective.md
last-updated-utc: "2026-12-30 12:16"
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/issues/closed/3125-2758-entry-script-shell-trace-on-stderr/ISSUE.md
    - share/container/entry_script_sh
---

# Implementation Retrospective - Issue #3125

## What differed from the plan

The specification looked only at the first start of a container. A second start of the same
container runs the entry script again on the same file system, where `adduser` fails and says so in
plain text. A restart policy does this in normal operation. The task review found it.

## Change

- The entry script adds the `torrust` user only when it does not exist.
- The e2e tests runner restarts the tracker container and checks the stream again.

## Lesson

A check of what a container writes, or of what its entry script does, should cover a restart as
well as a first start.
