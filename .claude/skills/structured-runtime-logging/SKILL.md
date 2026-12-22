---
name: structured-runtime-logging
description: Write lifecycle logs with structured fields, named targets and the right level. Use when adding or changing logs for service startup or shutdown, listener bindings, jobs or tracing spans.
metadata:
  author: torrust
  version: "2.0"
  semantic-links:
    related-artifacts:
      - docs/logging.md
      - docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md
      - docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md
      - docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md
---

# Structured Runtime Logging

The rules for the lines the tracker logs while it starts and stops are written once, and this skill
does not repeat them:

- The decisions and their reasons: the ADR
  [Define the lifecycle logging convention](../../../docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md).
- The reference (the four addresses, targets, canonical fields, value formats, spans, levels, the
  allowed warnings and the catalogue of lifecycle lines): [`docs/logging.md`](../../../docs/logging.md).
- The level of a line caused by a **request** (a refusal, an internal failure, an access line) is not
  a lifecycle level: see "Levels of request lines" in the same page and its ADR,
  [Choose the Log Level of a Request by Who Has to Act](../../../docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md).
- Tests that match log text use explicit identifiers:
  [the ADR](../../../docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md).

## Workflow for a new or changed lifecycle line

1. Read the section "The lifecycle logging convention" of `docs/logging.md` and find the nearest
   line in the catalogue.
2. Choose, from that page and not from memory: the **target** (a named one, `target:` on the call),
   the **level** (the level table: what does the operator have to do?), and the **fields** (the
   canonical names; a value a tool may read is a field, never only words in the message).
3. Write the line. When it concerns a bound listener, log `service_binding` with `service_role` and
   `instance_index` as event fields. Write durations as numbers with the unit in the name.
4. Update every reader of the old text in the same pull request: tests, the end-to-end runner,
   skills and documents that show the line.
5. **Update `docs/logging.md` in the same pull request**: the catalogue row for the line, and an
   entry in the section "Changes in 4.0.0" when the change is visible to an operator (a target, a
   field, a message or a level changed, or a line was added or removed).
6. If the change contradicts a rule of the ADR, stop and ask the maintainer: the ADR is amended or
   superseded (see the `create-adr` skill), not bypassed.

## Identity in code

Exclude metadata from automatic `#[instrument]` capture and add only the canonical identity fields:

```rust
#[instrument(
    skip_all,
    fields(
        service_role = metadata.service_role().as_str(),
        instance_index = metadata.configuration_instance_id().instance_index(),
    )
)]
```

Log the identity on the event too, because the JSON record carries no span fields:

```rust
tracing::info!(
    target: HTTP_TRACKER_LOG_TARGET,
    service_role = metadata.service_role().as_str(),
    instance_index = metadata.configuration_instance_id().instance_index(),
    service_binding = %service_binding,
    "Started HTTP tracker"
);
```

Never record `RuntimeServiceMetadata`, `ConfigurationInstanceId` or a `Duration` with `?`: the output
would depend on the `Debug` representation of a Rust struct, which is not a contract.
