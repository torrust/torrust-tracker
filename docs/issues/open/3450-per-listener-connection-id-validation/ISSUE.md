---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: null
github-issue: 3450
spec-path: docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md
branch: "3450-per-listener-connection-id-validation-spec"
related-pr: null
last-updated-utc: "2026-12-31 11:28"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-adr/SKILL.md
    - docs/issues/open/3295-2411-remove-udp-ip-ban/ISSUE.md
    - docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
    - docs/issues/closed/1136-1978-configurable-udp-connection-id-validation-policy/ISSUE.md
    - docs/issues/closed/2083-1978-move-max-connection-id-errors-per-ip-to-udp-tracker-server/ISSUE.md
    - docs/adrs/20260727180000_shared_services_across_tracker_instances.md
    - docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md
    - docs/adrs/20261027145429_place_process_wide_settings_in_the_application_configuration_section.md
    - docs/adrs/20261027145446_budget_shutdown_in_two_chained_stages_inside_one_process_deadline.md
    - docs/architecture/tracker-instance-architecture.md
    - packages/configuration/src/v3_0_0/udp_tracker.rs
    - packages/configuration/docs/migrate-v2-to-v3.md
---

<!-- skill-link: create-issue -->

# Issue #3450 - Move `connection_id_validation` to each UDP listener and prefer per-instance configuration

## Goal

Move the configuration option `connection_id_validation` from the global section
`[udp_tracker_server]` to each UDP listener (`[[udp_trackers]]`), and record in an ADR the rule
behind the move: a setting is configured per instance, unless its value must be the same for all
instances.

## Background

A UDP listener checks the connection ID of every announce and scrape. The option
`connection_id_validation` (`strict` or `disabled`, issue #1136) turns that check off for clients
that do not follow BEP 15. It is one key in the global section `[udp_tracker_server]`, so it has
the same value for every UDP listener of the process.

The option was first designed per listener. On 2026-07-27, issue #1136 moved it to the global
section for one reason: every UDP listener shared one IP-ban service, and the option decided
whether that service was enforced. The documentation of the field and the
[shared-services ADR](../../../adrs/20260727180000_shared_services_across_tracker_instances.md)
give no other reason. Issue #2083 then moved `max_connection_id_errors_per_ip` from each listener
to the same section, for the same reason.

Issue [#3295](../../open/3295-2411-remove-udp-ip-ban/ISSUE.md) removes the ban service and the
two other keys of the section (`max_connection_id_errors_per_ip`,
`ip_bans_reset_interval_in_secs`). After it, `connection_id_validation` is the only key left in
`[udp_tracker_server]`, and no service that it controls is shared between listeners. The swarm
stays shared: see [What a `disabled` listener still shares](#what-a-disabled-listener-still-shares).

The maintainer decided on 2026-12-30 to move the option to each listener and to record the rule.
His view is that the option should have been per listener even while the ban service existed: each
listener decides whether it uses a shared service, and the listeners that use it share the same
one.

A per-listener option is also what the documented use needs. The migration guide says that
`disabled` is for "isolated compatibility listeners". Today an operator cannot have a `strict`
public listener and a `disabled` compatibility listener in the same tracker.

### What the code does today

Read at `develop` commit `7b94e011a`, before the implementation of #3295 is merged:

- `packages/configuration/src/v3_0_0/udp_tracker_server.rs` defines the enum
  `ConnectionIdValidationPolicy` and the field `UdpTrackerServer::connection_id_validation`.
- `src/app.rs` is the only production reader of the global value. `start_the_udp_instances` calls
  `connection_id_validation_policy(config)` once and passes the same value to every
  `start_udp_instance`.
- From `src/bootstrap/jobs/udp_tracker.rs::start_job` down to the announce and scrape handlers of
  `packages/udp-server`, the value is already an argument of one listener (`server/states.rs`,
  `server/launcher.rs`, `server/processor.rs`, `handlers/mod.rs`, `handlers/announce.rs`,
  `handlers/scrape.rs`). The start-up warning already says "for this listener".
- `packages/udp-core/src/lib.rs` has its own copy of the enum, so the handlers do not depend on
  the configuration package. The copy stays. Its documentation links the configuration enum by the
  path `torrust_tracker_configuration::v3_0_0::udp_tracker_server::ConnectionIdValidationPolicy`,
  which T3 deletes.
- `packages/udp-server/src/testing/environment.rs` reads the policy from a `UdpTrackerServer`
  value.

### What a `disabled` listener still shares

Without the check, a UDP listener takes the source address of the datagram as the address of the
peer (`AnnounceService::handle_announce` in `packages/udp-core/src/services/announce.rs`), and
`src/container.rs` builds one tracker core for all listeners. A sender with a forged source address
can therefore put a third party into the swarm that the `strict` UDP listeners and the HTTP
listeners also serve. The check of a `strict` listener itself is not weakened.

This is true today for every UDP listener when the global option is `disabled`. After the move it
is true for a tracker that has one `disabled` listener, so the specification names it in four
places: the ADR (T2), the documentation of the field (T3), the operator guide (T7) and the risks
below.

The documentation of the field allows `disabled` today only "on deployments where all listeners
are isolated through external network controls". That sentence cannot move to `UdpTracker`
unchanged. After the move the documentation of the field says:

- nothing about a global setting or the ban service;
- that `disabled` is only for a listener that is isolated through external network controls;
- that the announces which such a listener accepts from forged addresses put those addresses into
  the swarm that every other listener of the tracker serves.

### Decisions

The maintainer gave these answers on 2026-12-30, in the Claude Code session that drafted this
specification.

| ID  | Question                                         | Decision                                                                                                                                                                                                                                     | Alternatives not chosen                                                                                                                                         |
| --- | ------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1  | Standalone issue or sub-issue                    | Standalone. It is a configuration design change, not an abuse case, and its former parent EPIC #1978 is closed. EPIC #2411 names it as a dependency of its sub-issue for case A10.                                                              | A sub-issue of EPIC #2411.                                                                                                                                      |
| D2  | The section `[udp_tracker_server]`               | Removed, with the struct `UdpTrackerServer`, because it has no key left.                                                                                                                                                                      | Keep an empty section for a later server-wide setting.                                                                                                          |
| D3  | A file that still has the global key             | Rejected by the standard unknown-field check. With D2 the error names the section `udp_tracker_server`. The migration guide says where the key goes. The v3 schema is not in any release, so only users of `develop` have this key.            | A custom error that names the key and its new place: more code for a schema nobody has in a release. Accept the old key for one release: against D4 of #3295. |
| D4  | Environment override of the option               | Lost, and recorded as a known cost in the ADR and the migration guide. An environment variable cannot set a key of a list item. An operator who needs `disabled` sets it in the TOML, which can come from `TORRUST_TRACKER_CONFIG_TOML`.       | A global default with a per-listener override: two places for one setting. Indexed overrides for list items: a separate, larger issue.                         |
| D5  | Scope of the ADR                                 | The rule, and a table with a verdict for each setting that is global today. The ADR moves none of the other settings; each move is its own issue.                                                                                             | The rule only.                                                                                                                                                  |
| D6  | Place of the ADR, and the shared-services ADR    | A root ADR in `docs/adrs/`. The shared-services ADR gets `Status: Partly superseded by`, which names its part "Consequences for per-listener configuration".                                                                                  | A package ADR in `packages/configuration/`: the rule also binds `src/` and the server packages.                                                                 |
| D7  | Default value, issue type and place of the enum  | The default stays `strict`. The issue type is `Task`. The enum `ConnectionIdValidationPolicy` moves to `udp_tracker.rs` with the field.                                                                                                       | None.                                                                                                                                                           |

It is a breaking configuration change. The maintainer wants it before the 4.0.0 release.

#### Additions after the answers

The table has the answers as the maintainer gave them on 2026-12-30. The points below were added
on 2026-12-31 by the author of this specification, from the reviews 6572511147, 6573195393 and
6573547266 of PR #3453 by `da2ce7`. They are not answers of the maintainer, and he has not
confirmed them in a session.

- **To D4, a fact.** Only the override of the option alone is lost. An environment variable can
  still replace the whole list (`TORRUST_TRACKER_CONFIG_OVERRIDE_UDP_TRACKERS` with an inline list
  of tables), which then replaces every key of every UDP listener. The decision is the same: the
  option loses its own override, and that is a known cost.
- **To D6, a consequence.** The status line names two replaced parts, not one: the part
  "Consequences for per-listener configuration", and the first "Negative" consequence of the
  shared-services ADR, which repeats the same rule (per-listener policies that interact with
  shared services must be global). A partly superseded ADR has to name what is replaced.
- **The condition for `disabled`, a relaxed security condition.** The documentation of the field
  allows `disabled` today only where all listeners are isolated through external network
  controls. This specification allows it where that one listener is isolated, in
  [What a `disabled` listener still shares](#what-a-disabled-listener-still-shares) and in AC3.
  The documentation of the enum already says it this way, but for the field it is a weaker
  condition, and it is the addition that most needs the maintainer's confirmation.
- **To D5, a part of the ADR.** D5 gives the scope of the ADR as the rule and a table. The rule
  now has a fourth part, the effect on shared data, which AC1 requires.
- **To D5, two proposals.** The verdict `Global` for the two drain budgets, as an exception that
  two older ADRs decided, and the relation of the new rule to the placement rule of the
  architecture document, both in [The rule for the ADR](#the-rule-for-the-adr). The relation as it
  stands (rule 1 first, rule 2 for the use of a shared service, the precedent and its row in the
  architecture section) comes from the reviews 6573195393 and 6573547266.

### Order with other work

- **After the implementation of #3295.** Both change `udp_tracker_server.rs`, the default files in
  `share/default/config/`, the migration guide and `packages/udp-server`. Implementation of this
  issue starts only when the implementation pull request of #3295 is merged. T1 then compares this
  specification with `develop` again.
- **Before the EPIC #2411 sub-issue for case A10** (error replies to UDP datagrams that do not
  parse). Its design depends on `strict`, so it must know that `strict` is a property of one
  listener.

### The rule for the ADR

The ADR (T2) records:

1. **The rule.** A setting is configured on the instance it applies to. It is global only when its
   value must be the same for all instances, for example because it configures something that
   exists once in the process.
2. **Shared services.** A service that instances share does not make the settings of its users
   global. Each instance decides whether it uses the service; the instances that use it share the
   same one. Only the settings of the service itself are global.
3. **The known cost (D4).** An environment variable cannot override a key of one list item, so a
   setting that moves to an instance loses the environment override of its own. An override can
   still replace the whole list of instances.
4. **The effect on shared data.** A setting of one instance can still change data that the
   instances share. The ADR names the case of this option: a `disabled` listener writes peers with
   unproven addresses into the shared swarm (see
   [What a `disabled` listener still shares](#what-a-disabled-listener-still-shares)).
5. **The verdicts (D5)**, in this table. The author of the ADR checks each row against the code.

| Setting                                                                  | Verdict                                                           |
| ------------------------------------------------------------------------ | ----------------------------------------------------------------- |
| `[metadata]`                                                             | Global: it describes the file                                     |
| `[logging]` `trace_filter`, `trace_style`                                | Global: one logging subscriber for the process                    |
| `[application.shutdown]` `deadline_in_secs`, `event_listener_drain_in_secs` | Global: they bound the shutdown of the process                    |
| `[application.shutdown]` `http_drain_in_secs`, `udp_request_drain_in_secs` | Global, as ADR `20261027145429` decided: it rejects a budget on each service, because the relation between the budgets is then not validated in one place. `http_drain_in_secs` is also one value for the HTTP trackers, the REST API and the health check API |
| `[core]`, every key                                                      | Global: every key configures the tracker core, which is built once for the process: its swarm, whitelist and keys, its database, its statistics and its cleanup job |
| `[udp_tracker_server]` `connection_id_validation`                        | Per instance: moved by this issue                                 |
| `[http_api]`, `[health_check_api]`                                       | Not applicable: each is one service, not a list of instances      |

The verdicts for `[application.shutdown]` follow
[the ADR that places process-wide settings in `[application]`](../../../adrs/20261027145429_place_process_wide_settings_in_the_application_configuration_section.md),
which rejects per-service drain budgets. They are an exception that the older ADRs decided, not
a case of rule 1. The budgets are related, not equal: the start-up check is `max(H, U) + L < P`
([the ADR on the two shutdown stages](../../../adrs/20261027145446_budget_shutdown_in_two_chained_stages_inside_one_process_deadline.md)),
and two UDP listeners with different drains could pass it with the longer one. Rule 1, applied as
written, would put `udp_request_drain_in_secs` on the listener. The new ADR names both ADRs, calls
the two rows an exception, gives the reasons of the older ADRs (the relation between the budgets
is checked in one place, and nobody has shown a need for budgets per instance), and does not
change their decision.

#### The placement rule that already exists

`docs/architecture/tracker-instance-architecture.md` has a section "Configuration Placement Rule":
a setting goes on a listener only when each listener can apply it "without changing shared state,
shared security behavior, or the logical tracker's meaning for another listener". ADR
`20261027145429` links to that section as the rule. No file in `docs/architecture/` names
`connection_id_validation`.

That rule is narrower than rules 1 and 2 above, and this option does not clearly pass it, because
the announces of a `disabled` listener reach the shared swarm. The repository must not have two
rules, so the ADR says how they relate:

- The ADR is the decision. The section of the architecture document describes it, and T7 rewrites
  the section so that it says the same as the ADR.
- What the section protects stays: a setting that governs shared data, authorization, security
  state or a service built once for the process is global.
- Rule 1 decides first. A setting that must have one value for the whole tracker is global, also
  when a listener is what applies it. Private mode and listed mode are the case: the HTTP listeners
  read `core.private` to decide whether a request needs a key, but the mode must have one meaning
  for the whole tracker, or one open listener would end it for the whole swarm. The section says
  so today ("must have one meaning"), and `src/app.rs` starts no UDP listener in private mode.
- Rule 2 then decides whether a listener uses a shared service. The settings of the service are
  global, and the use is a listener setting: with the shared ban service, its limit and its reset
  interval were settings of the service, and only the choice of one listener to validate was a
  listener setting.
- `connection_id_validation` needs no single value under rule 1. What a `disabled` listener admits
  changes the data of the swarm (item 4 of the rule above), not the check of the other listeners
  or the mode of the tracker.
- A listener setting can therefore change what reaches shared data. The precedent is
  `use_ip_from_query_string` of an HTTP tracker (`packages/configuration/src/v3_0_0/http_tracker.rs`):
  a listener setting whose documentation says that enabling it "allows clients to spoof peer
  addresses". The section does not list it today. Reverse-proxy trust, which the section lists, is
  not the same case: it says where the true address of the client is found, and accepts no
  unproven address by design.
- T7 adds a row for connection-ID validation and one for `use_ip_from_query_string` to the
  examples of the section, with the effect on the swarm, and removes the row for the invalid-connection-ID limit and the ban-reset policy if
  #3295 has left it.

The ADR has an `Alternatives Considered` section with at least: keep the option global; a global
default with a per-instance override; and a custom error for a moved key.

## Scope

### In Scope

- The root ADR, its index entry, and the `Status: Partly superseded by` line of the shared-services
  ADR, in the form that
  [Maintain ADRs by Amending in Place or Superseding](../../../adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md)
  requires.
- An amendment of the ADR that #3295 adds, if it says that the option stays global and that a
  follow-up moves it.
- The v3 configuration schema: the field `connection_id_validation` on `UdpTracker`, with the
  default `strict` and the field documentation of
  [What a `disabled` listener still shares](#what-a-disabled-listener-still-shares); the enum in
  `udp_tracker.rs`; no `UdpTrackerServer` struct, no
  `udp_tracker_server` field of `Configuration`, and no `udp_tracker_server.rs` file.
- `src/app.rs`: each UDP listener starts with the value of its own configuration.
- The code of `packages/udp-server` that builds a `UdpTrackerServer` value to pass a policy:
  `src/testing/environment.rs`, `tests/server/contract.rs` and the example
  `examples/udp_only_public_tracker_production_style.rs`. That example also passes a fixed `Strict`
  to the server; it passes the value of its `UdpTracker` instead.
- The `UdpTracker` literals that name every field without `..UdpTracker::default()`, because a new
  field breaks their build: the two examples in `packages/udp-server/examples/`
  (`udp_only_public_tracker.rs` and `udp_only_public_tracker_production_style.rs`). The other
  literals in the workspace use `..UdpTracker::default()`.
- Not the benchmark `packages/udp-server/benches/udp_tracker_server_benchmark.rs`: it builds no
  `UdpTrackerServer` and uses the `udp-core` enum, so it needs no change.
- Any other reader of the struct that is left after #3295. Today `src/container.rs`, `src/app.rs`
  (the ban cleanup job), `src/bootstrap/jobs/tracker_apis.rs`, `tests/num_want_parity.rs`,
  `packages/rest-api-runtime-adapter`, `packages/axum-rest-api-server` and tests in
  `packages/udp-server/src` read it only for the two keys that #3295 removes; T1 checks that
  none is left.
- The seven default files in `share/default/config/`. The section `[udp_tracker_server]` is removed
  from all of them. The four files with an active `[[udp_trackers]]` table get the key in each
  active table; `tracker.development.sqlite3.toml` has two. In `tracker.container.sqlite3.toml`,
  `tracker.container.mysql.toml` and `tracker.container.postgresql.toml` the table is commented out
  under "Uncomment to enable services": they get the key as a commented line inside the commented
  table, and no UDP listener is switched on. An active key below the commented table would belong
  to the table before it and be rejected at load.
- The migration guide `packages/configuration/docs/migrate-v2-to-v3.md`: the row of its table, its
  step for #1136, the full example and the checklist. It also names the lost environment override
  (D4).
- The documentation of the `udp-core` copy of the enum (`packages/udp-core/src/lib.rs`): its link
  names the enum in `udp_tracker`, in the commit of T3.
- Finding 09 of the open issue #3286
  (`docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md`):
  it cites `udp_tracker_server.rs:25-39` for the option; it cites the new place.
- The documentation and the skill that name the section or its file: the module documentation of
  `packages/configuration/src/v3_0_0/mod.rs`, `docs/security/operator-guide.md`
  (it links `udp_tracker_server.rs`, and its section 5 gets the isolation sentence below), the section "Configuration Placement Rule" of
  `docs/architecture/tracker-instance-architecture.md`, and `.claude/skills/manual-torrent-cleanup-e2e/SKILL.md`.
- The isolation sentence of the operator guide. Section 5 of `docs/security/operator-guide.md`,
  "Keep UDP Connection ID Validation On", says today only to leave `strict` on and that `disabled`
  removes the check. The start-up warning, the documentation of the enum and the migration guide
  say that such a listener must be isolated; the operator guide does not. T7 adds to section 5: the option belongs to one listener; a `disabled` listener must be isolated through
  external network controls; and the peers it accepts from forged addresses are served by every
  other listener of the tracker.
- Not `docs/logging.md`: it names the option, not the section or its file, and what it says stays
  true.
- EPIC #2411: its sub-issue row for case A10 names this issue as a dependency, and the
  `Configuration` cell of its control row "UDP connection-ID validation" names the per-listener
  key instead of `udp_tracker_server.connection_id_validation`.

### Out of Scope

- Any change to what `strict` and `disabled` do. #3295 owns that.
- The v2 configuration schema.
- Moving any other global setting. The verdict table of the ADR finds none to move.
- Environment overrides for list items.
- The copy of the enum in `packages/udp-core`, except the link in its documentation.
- Closed issue specifications, PR review records and evidence files that show the old layout: they
  are history.

## Architectural Decisions

- Related ADRs:
  - `docs/adrs/20260727180000_shared_services_across_tracker_instances.md` (partly superseded by
    the new ADR).
  - `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md` (the form of
    the supersession and of the amendment).
  - `docs/adrs/20260830124000_place_adrs_by_decision_scope.md` (why the new ADR is a root ADR).
  - `docs/adrs/20261027145429_place_process_wide_settings_in_the_application_configuration_section.md`
    (it rejects per-service drain budgets; the verdict table follows it).
  - `docs/adrs/20261027145446_budget_shutdown_in_two_chained_stages_inside_one_process_deadline.md`
    (the start-up check that relates the budgets).
  - The ADR that #3295 adds for the removal of the UDP IP ban.
- ADRs to create: one root ADR, "Prefer per-instance configuration over global configuration", in
  `docs/adrs/` (D6). It is a root ADR because the rule covers the shared configuration schema and
  binds the configuration package, the server packages and `src/`.

During implementation, stop and create an ADR when another decision affects project architecture,
as the `create-issue` skill says.

## Design and Ownership Review

Not applicable. The work adds no process, task, socket or fixture, and changes no lifetime: a value
that every listener already receives as an argument is read from another configuration struct.

## Bug-Fix Process

Not applicable. The work is a configuration design change, not a bug.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Strategy: progressive, in one implementation pull request. The change is small and its parts
depend on each other: the workspace does not compile between the schema change and its readers, and
the schema rejects every default file once the section is gone, so T3, T4 and T6 are one commit.
The tests of `src/bootstrap/config.rs` load the default files
(`it_should_load_every_shipped_configuration_template` and the template tests after it), and the
pre-commit script does not run them: run `cargo test --workspace` before that commit. The same
commit repairs the two links to the deleted file, because `linter all` checks local links before
every commit and the documentation build checks the other: the link `[code-udp-server]` of
`docs/security/operator-guide.md`, and the module documentation of
`packages/configuration/src/v3_0_0/mod.rs`, which links `udp_tracker_server::UdpTrackerServer` and
shows the section in its example.

| ID  | Status | Task                                              | Notes / Expected Output                                                                                                                                                                                                                              |
| --- | ------ | ------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Check the precondition and this specification     | The implementation pull request of #3295 is merged. The facts of "What the code does today" and the "In Scope" list are compared with `develop`; differences are recorded in the progress log, and a change of scope goes through a spec-only PR.     |
| T2  | TODO   | Write the ADR                                     | The root ADR with the rule, the effect on shared data (item 4 of the rule), its relation to the "Configuration Placement Rule" of the architecture document, the verdict table, the known cost and the alternatives; its index row; `Status: Partly superseded by` on the shared-services ADR, naming both replaced parts; the amendment of the #3295 ADR if it applies. Depends on T1.                          |
| T3  | TODO   | Move the option in the v3 schema                  | `UdpTracker::connection_id_validation` with a default function and the new field documentation; the enum in `udp_tracker.rs`; `UdpTrackerServer`, its file and the `Configuration` field removed; the documentation link of the `udp-core` copy of the enum; the module documentation of `v3_0_0/mod.rs` (its link to `UdpTrackerServer` and its example) and the link of the operator guide to the deleted file; the configuration tests of the verification plan. Depends on T1.                  |
| T4  | TODO   | Read the option per listener                      | `src/app.rs` maps the value of each `UdpTracker`; the UDP server test environment, the contract tests and the production-style example no longer use `UdpTrackerServer`; both examples of `packages/udp-server` build their `UdpTracker` literal with the new field, and the production-style example passes its value instead of a fixed `Strict`. Same commit as T3.                                                           |
| T5  | TODO   | Add the two-listener test                         | A main-application integration test in `tests/`: one tracker, one `strict` and one `disabled` UDP listener, each behaves by its own value. Depends on T4.                                                                                           |
| T6  | TODO   | Update the default files and the skill            | The seven files in `share/default/config/` (the key in each active `[[udp_trackers]]` table, a commented line in the three files whose table is commented out) and `manual-torrent-cleanup-e2e`; every default file still loads. Same commit as T3 and T4.                                                                                                                         |
| T7  | TODO   | Update the migration guide and the documentation  | The migration guide (table, step, example, checklist, lost environment override), the operator guide (the isolation sentence of its section 5; its link is repaired in the commit of T3), finding 09 of issue #3286, the "Configuration Placement Rule" of `docs/architecture/tracker-instance-architecture.md`; a search of the tree finds the old section only in history. Depends on T3. |
| T8  | TODO   | Update EPIC #2411                                 | The A10 sub-issue row names this issue as merged before it. The control row "UDP connection-ID validation" names the key of each `[[udp_trackers]]` item and the place of its default, not `udp_tracker_server.connection_id_validation`.             |
| T9  | TODO   | Manual verification and completion review         | M1 to M3 recorded in `manual-verification-evidence.md`; acceptance criteria reviewed; the completion review recorded.                                                                                                                                |

## Commit Points

| Task   | Coherent change set                                                        | Commit policy                                                          |
| ------ | -------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| T2     | The new ADR, its index row and the status and amendment of the older ADRs  | One commit, after `linter markdown` and `linter cspell`.               |
| T3, T4, T6 | The schema change with its tests, every reader of the old struct, the default files, the skill, and the two links to the deleted file (operator guide, module documentation) | One commit, after `cargo test --workspace` and `linter all`: the workspace does not compile with only one of T3 and T4, and the tests that load the default files fail without T6. |
| T5     | The two-listener integration test                                          | Commit after the test passes and its design review is recorded.        |
| T7, T8 | The migration guide, the documentation and the EPIC row                    | Commit after `linter all`.                                             |
| T9     | The evidence file and the final state of this specification                | Commit after the scenarios are recorded.                               |

T1 changes no file except the progress log of this specification.

For the tests of T3 and T5, use the `write-unit-test` skill. After each passing test increment,
and before the commit, make the design review with the prose-first Arrange-Act-Assert comparison:
write temporary prose for each section, refactor until the code says it, and remove the prose that
is then redundant. Confirm that each test shows the one difference in its initial state that
causes the result, that its fixture owns only incidental mechanics, and that the production call
and the expected result stay visible. Judge a helper by whether it names a meaningful action at
one level of abstraction, not by how many tests call it. Record the review in the task evidence.
Stop for the maintainer's review after the last increment, before final verification and the pull
request. The independent task reviewer makes the final review of the whole issue before the pull
request, not a review of each task.

Sign every commit with GPG and use a Conventional Commit message with the narrow scope.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/per-listener-connection-id-validation/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records the exception of `create-issue` that applies
- [ ] Implementation pull request of #3295 merged (precondition of T1)
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

The log is append-only: never change or delete an entry. Correct a wrong entry with a new dated
entry that names the one it corrects.

- 2026-12-30 17:04 UTC - Claude Code (Claude Fable 5.2) - Drafted this specification from a read of `develop` at `7b94e011a`. The maintainer decided the move and the ADR on 2026-12-30 in the Claude Code session that implements #3295, and gave the answers D1 to D7 on 2026-12-30 in the Claude Code session that drafted this specification. No GitHub issue exists yet.
- 2026-12-30 17:47 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft on 2026-12-30 in the Claude Code session that drafted it. Created issue #3450 with `gh-bot api --method POST repos/torrust/torrust-tracker/issues`; GitHub stored no issue type (the output was `type: none`), so a maintainer has to set the type `Task`. Moved the specification to `docs/issues/open/3450-per-listener-connection-id-validation/`. A spec-only pull request comes first, on the branch `3450-per-listener-connection-id-validation-spec`.
- 2026-12-30 18:06 UTC - Claude Code (Claude Fable 5.2) - PR #3453, review round 1 (`coderabbitai[bot]`, three Minor findings, all valid): the related artifacts no longer name `udp_tracker_server.rs`, which T3 deletes; T8 and AC9 also cover the control row "UDP connection-ID validation" of EPIC #2411; the two-listener test asserts that the `strict` listener sends no datagram, after it waits for the error counter.
- 2026-12-31 09:54 UTC - Claude Code (Claude Fable 5.2) - PR #3453, review round 2 (`da2ce7`, review 6572511147: eight Minor inline findings, and four nits and two suggestions in the body; all valid against `develop` at `2c5ee478e`). Changes: the swarm that a `disabled` listener still shares, with the field documentation after the move; the verdict for the two drain budgets follows ADR `20261027145429`, so the table finds no other setting to move; the examples of `packages/udp-server` replace the benchmark in the scope; the relation of the new rule to the "Configuration Placement Rule" of the architecture document; T3, T4 and T6 are one commit; the three container default files get a commented key; the `udp-core` documentation link and finding 09 of #3286 are in scope; the operator guide gets the isolation sentence; D6 names two replaced parts; `docs/logging.md` is out; the wording of one risk; the related PR; the reason of the `[core]` verdict; and the override of the whole list. A temporary local test, not committed, loaded `TORRUST_TRACKER_CONFIG_OVERRIDE_UDP_TRACKERS` with an inline list of one table over a file with two listeners and got one listener with the values of the override. Two of the changes answer a design question and are the author's proposal, which the maintainer has not confirmed in a session: the verdict `Global` for the drain budgets (it was "could be per instance" in the approved draft), and how the ADR relates its rule to the placement rule of the architecture document. The automatic check `cargo doc` of the commit "put the udp-core documentation link and finding 09 of 3286 in scope" named two packages; it is now the command of the `testing` workflow.
- 2026-12-31 10:00 UTC - Claude Code (Claude Fable 5.2) - Corrects the stamp of the entry of 2026-12-31 09:54 UTC: the commit that added it was made at 09:53:31 UTC, so the entry was written at 09:53. The round was pushed, the findings F4 to F11 were answered on their threads and F12 to F17 in a comment on PR #3453, and the eight threads were resolved. The push made the `ACK` comments on the head of round 1 stale.
- 2026-12-31 10:51 UTC - Claude Code (Claude Fable 5.2) - PR #3453, review round 3 (`da2ce7`, review 6573195393: four Minor inline findings, and four nits and one suggestion in the body; `greptile-apps[bot]`, one inline comment of review 6572830792; all valid). Changes: D4 and D6 have the wording of the maintainer's answers again, and a part "Additions after the answers" dates what the review of 2026-12-31 added; rule 2 decides between the bullets of the placement rule, and the precedent is `use_ip_from_query_string`; the commit of T3, T4 and T6 also repairs the links of the operator guide and of the module documentation; the quotation of rule 1; the three places that ask for isolation today; the list of the other readers of the struct; the exceptions of AC8; and T2, AC1, AC3 and the new AC10 cover the effect on shared data, the field documentation and the isolation sentence. The Greptile comment asked for the audit rows of round 2, which were pushed after it was written.
- 2026-12-31 11:28 UTC - Claude Code (Claude Fable 5.2) - PR #3453, review round 4 (`da2ce7`, review 6573547266: four Minor inline findings and two nits in the body; `coderabbitai[bot]`, one inline comment of review 6573356387; all valid). Changes: the list of additions has the relaxed condition for `disabled` and the fourth part of the rule, and names three reviews; the verdict for the drain budgets is an exception that two older ADRs decided, not a case of rule 1; rule 1 decides first for private and listed mode, and rule 2 decides the use of a shared service; AC8 excepts the test of AC5 and sets the job module of the same name apart. The two nits and the CodeRabbit comment concern the audit record and the description of the pull request, not this file.

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria
unticked.

- [ ] AC1: A root ADR states the rule, the rule for shared services, the effect that a setting of one instance can have on shared data (with the case of a `disabled` listener and the swarm), the verdict for each setting that is global today, the lost environment override and the alternatives, and says how it relates to the "Configuration Placement Rule" of `docs/architecture/tracker-instance-architecture.md`, which says the same as the ADR. It is registered in `docs/adrs/index.md`.
- [ ] AC2: The shared-services ADR has the line `Status: Partly superseded by` with a link to the new ADR and the names of the two replaced parts ("Consequences for per-listener configuration" and the first "Negative" consequence). If the ADR of #3295 says that the option stays global, it has an amendment that names this issue.
- [ ] AC3: `connection_id_validation` is a key of each `[[udp_trackers]]` item, with the values `strict` and `disabled`. A listener that omits it uses `strict`. The documentation of the field says nothing about a global setting or the ban service, says that `disabled` is only for a listener that is isolated through external network controls, and says that the peers such a listener accepts from forged addresses reach the swarm of every other listener.
- [ ] AC4: Two UDP listeners of one tracker can have different values, and each one behaves by its own value: with an invalid connection ID, the `disabled` listener answers the announce normally and the `strict` listener does what #3295 defines for `strict`.
- [ ] AC5: The v3 schema has no `[udp_tracker_server]` section. A configuration file that has it is rejected at load, and the error names `udp_tracker_server`.
- [ ] AC6: No file in `share/default/config/` has a `[udp_tracker_server]` section, and every file loads. Each active `[[udp_trackers]]` table has the key. The three container files whose table is commented out have the key as a commented line inside that table, and still start no UDP listener.
- [ ] AC7: The migration guide shows the key under `[[udp_trackers]]` in its table, its step, its full example and its checklist, says what to do with a file that has `[udp_tracker_server]`, says that the option has no environment override of its own, and says that an override of the whole list `udp_trackers` still works and replaces every listener.
- [ ] AC8: `git grep -n "udp_tracker_server\b"`, without the matches of longer names such as `udp_tracker_server_errors_total`, finds the section, the struct or its file only in ADRs, closed issue specifications, review records, evidence files, the dated records of other open issues that show a past state (today the workspace coupling reports of #1669 and the lifecycle-log baselines of #2387), the test of AC5 in `packages/configuration/src/v3_0_0/mod.rs`, and the text of the migration guide and of this issue that describes the removed section. The job module `src/bootstrap/jobs/udp_tracker_server.rs` has the same name and is something else: its matches, such as those in the specification of #3295 and in the lifecycle-log inventory of #2387, do not count.
- [ ] AC9: EPIC #2411 names this issue as a dependency of its sub-issue for case A10, and its control row "UDP connection-ID validation" names the per-listener key.
- [ ] AC10: Section 5 of `docs/security/operator-guide.md` says that the option belongs to one listener, that a `disabled` listener must be isolated through external network controls, and that the peers it accepts from forged addresses are served by every other listener of the tracker.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-configuration`
- `cargo test -p torrust-tracker-udp-server`
- `cargo test --workspace` (the main-application integration tests in `tests/` included)
- `cargo doc --no-deps --lib --workspace --all-features`, the command of the `testing` workflow,
  with no warning about an unresolved link
- `cargo machete`
- The pre-commit and pre-push checks of the repository

Tests to add or move:

- Configuration, in `udp_tracker.rs` (moved from `udp_tracker_server.rs`): the default is
  `strict`; an omitted key gives `strict`; `strict` and `disabled` deserialize; both round-trip
  through TOML; an unknown value is rejected.
- Configuration, in `v3_0_0/mod.rs`: a file with two `[[udp_trackers]]` items, one `strict` and
  one `disabled`, loads and each item keeps its value; a file with a `[udp_tracker_server]`
  section is rejected and the error text contains `udp_tracker_server` (AC5); the default
  configuration has no such section; an environment override of the whole list `udp_trackers`
  with an inline list of tables replaces the listeners of the file, and a listener in it can set
  `connection_id_validation`.
- `src/app.rs`: the function that maps the configuration value to the `udp-core` policy takes one
  `UdpTracker` and returns its value, for both values.
- Main application (`tests/`, T5): one tracker with two UDP listeners, one `strict` and one
  `disabled`. An announce with an invalid connection ID sent to the `disabled` listener gets an
  announce response; the same request sent to the `strict` listener gets what #3295 defines for
  `strict`. If that is "no reply", the test first waits for the error counter of the `strict`
  listener, so it knows that the request was handled, and then asserts that the socket receives no
  datagram within a bounded interval. The counter alone does not show that no reply was sent.
- The tests that only build a `UdpTrackerServer` value to pass a policy are rewritten to build a
  `UdpTracker` value, with the same assertions.

No disposable verification script is planned.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                         | Human-oriented command/steps                                                                                                                                                                                                                  | Expected Result                                                                                                                                                  | Status | Evidence                                     |
| --- | -------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Two listeners, two policies      | Start a local tracker with two `[[udp_trackers]]` items: port 6969 with the default and port 6970 with `connection_id_validation = "disabled"`. Read the start-up log. Send an announce with an invalid connection ID to each port.          | The warning "connection ID validation is DISABLED" appears once, for port 6970. Port 6970 answers the announce. Port 6969 does what #3295 defines for `strict`. | TODO   | `manual-verification-evidence.md` section M1 |
| M2  | An old configuration file        | Start the tracker with a file that has `[udp_tracker_server]` and `connection_id_validation = "strict"` in it.                                                                                                                                 | The tracker does not start, and the error names `udp_tracker_server`. After the edit that the migration guide describes, it starts.                             | TODO   | `manual-verification-evidence.md` section M2 |
| M3  | The default configuration        | Start the tracker with `share/default/config/tracker.development.sqlite3.toml` and send a `connect` and an announce with the `tracker-client` tools.                                                                                          | The tracker starts without the warning and answers both requests.                                                                                                | TODO   | `manual-verification-evidence.md` section M3 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Every recorded command result names the toolchain that produced it when it can affect the
  result.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`
  and record the real commands, output and tracker logs there.
- If a scenario fails, record the failure and its diagnosis in the progress log before continuing.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | TODO                   |          |
| AC8   | TODO                   |          |
| AC9   | TODO                   |          |
| AC10  | TODO                   |          |

## Risks and Trade-offs

- **This specification describes code that #3295 will change.** It was written before the
  implementation of #3295 was merged. T1 compares it with `develop` again; a change of scope, of an
  acceptance criterion or of a decision goes through a spec-only pull request first.
- **The environment override is lost (D4).** A deployment that sets
  `TORRUST_TRACKER_CONFIG_OVERRIDE_UDP_TRACKER_SERVER__CONNECTION_ID_VALIDATION` fails to load
  after this change, because the variable creates the removed section. The migration guide says
  so, and names the override of the whole list as what is left. Assumption: few deployments set it, because the default is `strict` and the v3 schema is not
  released.
- **The rejection error names the section, not the key (D3).** An operator reads
  `udp_tracker_server` in the error and finds the new place in the migration guide.
- **The section may come back (D2).** If a server-wide UDP setting appears later, the section is
  added again. That is an addition, not a breaking change.
- **A tracker can now have a `disabled` listener next to `strict` ones.** That is the purpose, but
  the `disabled` listener answers senders whose address nothing has proven, and it writes those
  addresses as peers into the swarm that the `strict` UDP listeners and the HTTP listeners serve
  (see [What a `disabled` listener still shares](#what-a-disabled-listener-still-shares)). The
  check of a `strict` listener is not weakened. The start-up warning, the documentation of the enum and the
  migration guide say today that such a listener must be isolated; the operator guide does not,
  and T7 adds it.
- **The A10 sub-issue of EPIC #2411 must start from the per-listener option.** T8 records the
  order in the EPIC.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions,
material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no
  material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a
  JSON reply file in the `agent-replies/` folder of the specification, named
  `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #3295 (removes the UDP IP ban; must be merged first), #2411 (EPIC, case A10),
  #1136 (added the option), #2083 (moved `max_connection_id_errors_per_ip` to the global section),
  #1978 (closed configuration EPIC)
- Related PRs: #3453 (this specification)
- Related ADRs: `docs/adrs/20260727180000_shared_services_across_tracker_instances.md`,
  `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`,
  `docs/adrs/20260830124000_place_adrs_by_decision_scope.md`,
  `docs/adrs/20261027145429_place_process_wide_settings_in_the_application_configuration_section.md`
