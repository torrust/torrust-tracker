---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - packages/configuration/src/validator.rs
    - packages/configuration/src/v3_0_0/mod.rs
    - packages/configuration/src/v3_0_0/core.rs
    - packages/configuration/docs/migrate-v2-to-v3.md
    - src/app.rs
    - docs/logging.md
    - docs/adrs/20260723184019_separate_configuration_value_invariants_from_consistency_validation.md
    - docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md
---

<!-- skill-link: create-adr -->

# Reject Private Mode With UDP Trackers Configured

## Scope

Repository-level. The rule belongs to the shared configuration contract, and it decides which
services the application starts. The check is in the `configuration` package, the services are in the
UDP packages, and the application composes both.

## Description

In private mode (`core.private = true`) a client must present an authentication key. The HTTP tracker
takes the key from the URL path and checks it. The UDP packages (`udp-core`, `udp-server`) check no
key: the announce and scrape requests of the UDP tracker protocol
([BEP 15](https://www.bittorrent.org/beps/bep_0015.html)) have no field for one. A UDP listener on a
private tracker would therefore serve every client, with or without a key.

The tracker never started those listeners. It logged one `WARN` and ran without them:

```text
Could not start UDP trackers while in private mode. UDP is not safe for private trackers!
```

The peers were safe, but the configuration was not honoured: the operator asked for a service, the
service was not running, and the only sign was one line in the startup log. The level of that line was
wrong too. The [lifecycle logging convention](20261214173840_define_the_lifecycle_logging_convention.md)
says that a configured service that is not running is an `ERROR`, and that a clean start logs no
`ERROR`. No level fits a tracker that works and ignores part of its configuration.

## Agreement

A configuration with `core.private = true` and at least one `[[udp_trackers]]` section is
inconsistent. The tracker rejects it before it starts any service, with a message that names both
settings and says what to change, and exits with `2` like every other configuration error.

- The rule depends on two options, so it is consistency validation and not a value invariant (see
  [Separate configuration value invariants from consistency validation](20260723184019_separate_configuration_value_invariants_from_consistency_validation.md)).
  `impl Validator for Configuration` checks it and returns
  `SemanticValidationError::UdpTrackersInPrivateMode`.
- An absent `udp_trackers` key and an empty list are both "no UDP trackers", and are accepted.
- `core.listed` does not change the rule.
- The application no longer reads `core.private` to decide whether to start the UDP services. It
  starts what the configuration lists, because a loaded configuration was validated first.

### Alternatives Considered

- **Keep the warning and skip the listeners.** It breaks no deployment. Rejected: a configured service
  silently does not run, and an operator who does not read the startup log learns it from the clients.
- **Log an `ERROR` and skip the listeners.** Rejected: a tracker that otherwise works would log an
  `ERROR` on every start, which makes the level useless for alerts.
- **Start the UDP listeners anyway.** Rejected: they would serve clients without a key, so the
  tracker would not be private.
- **Support authentication keys over UDP.** Rejected here: it needs a protocol extension that clients
  would have to implement, and it is a feature of its own. If it is ever added, this rule is removed
  with a new ADR.

### Consequences

- Positive: a tracker that starts runs every service its configuration lists. The operator learns
  about the conflict at the first start, with the fix in the message.
- Positive: the startup log has one allowed warning less, and the application one branch less.
- Negative: a private deployment that relied on the silent skip does not start after the upgrade
  until its `[[udp_trackers]]` sections are removed. This is accepted in 4.0.0, a major release, and
  announced in `docs/logging.md` and in the migration guide of the configuration.
- Code that composes the application containers without validating the configuration, such as some
  tests, does not get the check.

### Affected Code

- [`packages/configuration/src/validator.rs`](../../packages/configuration/src/validator.rs): the error.
- [`packages/configuration/src/v3_0_0/mod.rs`](../../packages/configuration/src/v3_0_0/mod.rs): the check.
- [`src/app.rs`](../../src/app.rs): the start of the UDP services.

## Date

2026-12-29

## References

- Issue [#3405](https://github.com/torrust/torrust-tracker/issues/3405), sub-issue of EPIC
  [#2387](https://github.com/torrust/torrust-tracker/issues/2387) (decision D9).
- [Separate configuration value invariants from consistency validation](20260723184019_separate_configuration_value_invariants_from_consistency_validation.md)
- [Define the lifecycle logging convention](20261214173840_define_the_lifecycle_logging_convention.md)
- [BEP 15: UDP Tracker Protocol](https://www.bittorrent.org/beps/bep_0015.html)
