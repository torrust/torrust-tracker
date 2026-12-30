---
semantic-links:
  skill-links:
    - write-markdown-docs
  related-artifacts:
    - docs/AGENTS.md
    - docs/analysis/AGENTS.md
    - docs/research/AGENTS.md
    - docs/discussions/AGENTS.md
    - docs/architecture/README.md
    - docs/architecture/glossary.md
    - docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md
    - docs/benchmarking.md
    - docs/architecture/application-jobs.md
    - docs/containers.md
    - docs/database-tls.md
    - docs/github-rulesets.md
    - docs/packages.md
    - docs/profiling.md
    - docs/release_process.md
    - docs/release-process/tracker.md
    - docs/release-process/workspace-packages.md
    - docs/security/operator-guide.md
    - docs/self-hosted-runner.md
    - docs/self-hosted-runner-reports/README.md
    - docs/testing/README.md
    - docs/adrs/README.md
    - docs/adrs/index.md
    - docs/issues/README.md
    - docs/pr-reviews/README.md
    - docs/refactor-plans/closed/README.md
    - docs/refactor-plans/drafts/README.md
    - docs/refactor-plans/open/README.md
---

# Torrust Tracker — Documentation Index

This is the entry point for all project documentation. For API documentation generated from
source code, see the [crate docs on docs.rs][docs].

## Guides

Operational and development guides for working with the tracker.

| Document                                                                                                                                                                           | Description                                                                |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| [architecture/application-jobs.md](architecture/application-jobs.md)                                                                                                                                         | Current background-job ownership, lifecycle, and shutdown behavior         |
| [benchmarking.md](benchmarking.md)                                                                                                                                                 | How to run and interpret the torrent-repository benchmarks                 |
| [containers.md](containers.md)                                                                                                                                                     | Building and running the tracker with Docker / Podman                      |
| [database-tls.md](database-tls.md)                                                                                                                                                 | TLS modes for MySQL and PostgreSQL connections                             |
| [git-hooks.md](git-hooks.md)                                                                                                                                                       | Hook behavior and SSH idle-timeout troubleshooting                         |
| [github-rulesets.md](github-rulesets.md) | Active GitHub rulesets, why each exists, and how to check for drift |
| [logging.md](logging.md) | Where the logs go, the JSON record shape, how to read them, the text styles, the lifecycle logging convention with its catalogue of lines, and the 4.0.0 changes |
| [packages.md](packages.md)                                                                                                                                                         | Workspace package catalog, architecture layers, and dependency rules       |
| [Configuration v2-to-v3 migration guide](../packages/configuration/docs/migrate-v2-to-v3.md)                                                                                       | Upgrade tracker configuration files to active schema v3                    |
| [profiling.md](profiling.md)                                                                                                                                                       | CPU and memory profiling with Valgrind / kcachegrind                       |
| [release_process.md](release_process.md)                                                                                                                                           | Release index: versioning policy and which release process to use          |
| [release-process/tracker.md](release-process/tracker.md)                                                                                                                           | Tracker binary release: staging branches, tag, and deployment              |
| [release-process/workspace-packages.md](release-process/workspace-packages.md)                                                                                                     | Workspace package and standalone crate release                             |
| [schemas/README.md](schemas/README.md)                                                                                                                                             | Generated JSON Schemas (frontmatter, agent replies): regeneration and drift checks |
| [security/README.md](security/README.md)                                                                                                                                           | Security processes, analysis catalogs, scanning, and disclosure routing    |
| [security/operator-guide.md](security/operator-guide.md) | What the tracker protects, what it does not, how to set it up securely, and the known gaps |
| [self-hosted-runner.md](self-hosted-runner.md)                                                                                                                                     | Set up and operate the self-hosted CI runner for the container test jobs   |
| [self-hosted-runner-reports/README.md](self-hosted-runner-reports/README.md) | Periodic health reports for the self-hosted CI runner: CPU, disk space, and cleanup |
| [testing.md](testing.md)                                                                                                                                                           | Test-layer selection strategy, evidence boundaries, and validation owners  |
| [testing/README.md](testing/README.md)                                                                                                                                             | Testing guidance and a catalog of durable test-design refactoring patterns |
| [adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md](adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md) | Governance for portable AI-agent workflows and retained context            |

## Runtime Architecture

Guides describing the running application's composition and behavior. They
complement ADRs, which record accepted architectural decisions.

| Document                                         | Description                                                                         |
| ------------------------------------------------ | ----------------------------------------------------------------------------------- |
| [architecture/README.md](architecture/README.md) | Runtime architecture index: tracker instances, shared services, and event topology. |
| [architecture/glossary.md](architecture/glossary.md) | Runtime and shutdown terms, one definition per term |

## AI Agents

Repository-owned documentation of the current workflows between custom AI agents. It does
not replace agent definitions or technically enforce agent transitions.

| Document                                           | Description                                                                         |
| -------------------------------------------------- | ----------------------------------------------------------------------------------- |
| [agents/README.md](agents/README.md)               | AI-agent documentation index and workflow references.                               |
| [agents/orchestration.md](agents/orchestration.md) | Agent handoffs, prerequisites, feedback loops, artifacts, and enforcement boundary. |

## Architecture Decisions (ADRs)

Records of significant architectural decisions, including context and consequences.

| Document                         | Description                                              |
| -------------------------------- | -------------------------------------------------------- |
| [adrs/README.md](adrs/README.md) | Root ADR guidance, including placement by decision scope |
| [adrs/index.md](adrs/index.md)   | Quick-reference table of repository-level ADRs           |

## Analysis Documents

In-depth studies of concrete features, components, or aspects of the application,
typically produced before defining a refactoring plan, introducing a new feature,
or making architectural decisions.

| Location                                                                                               | Description                                            |
| ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------ |
| [analysis/AGENTS.md](analysis/AGENTS.md)                                                               | Overview of the analysis folder and its conventions    |
| [analysis/20260716-shutdown-process/](analysis/20260716-shutdown-process/)                             | Analysis of the tracker shutdown process               |
| [analysis/20260909-cli-config-path-test-isolation/](analysis/20260909-cli-config-path-test-isolation/) | Analysis of configuration injection and test isolation |

## Research Documents

Investigations of external topics, technologies, or patterns relevant to the
project. Research looks outward — at how other projects solve similar problems.

| Location                                                                                     | Description                                                    |
| -------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| [research/AGENTS.md](research/AGENTS.md)                                                     | Overview of the research folder and its conventions            |
| [research/20260716-console-shutdown-patterns/](research/20260716-console-shutdown-patterns/) | How console apps handle SIGINT, SIGTERM, and graceful shutdown |
| [research/20261202-agent-bash-command-usage/](research/20261202-agent-bash-command-usage/)   | What agents run in the shell and where waiting time goes       |
| [research/20261228-database-tls-ca-certificates/](research/20261228-database-tls-ca-certificates/) | How Rust applications handle CA files for database TLS |

## Discussions

Design discussions held in attributed rounds, with the Outcome recorded by the owner of the affected
work.
A discussion is input, not a decision.

| Location                                                                                                                                                                                         | Description                                                                            |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| [discussions/AGENTS.md](discussions/AGENTS.md)                                                                                                                                                   | Overview of the discussions folder and its conventions                                 |
| [discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/](discussions/2003-overhaul-guardrails-and-automation/20261003-goals-and-boundaries/)                         | Goals and boundaries: knowledge, workflows, and agents (EPIC #2003)                    |
| [discussions/2003-overhaul-guardrails-and-automation/20261003-semantic-linking-knowledge-graph/](discussions/2003-overhaul-guardrails-and-automation/20261003-semantic-linking-knowledge-graph/) | Semantic linking and a repository knowledge graph (EPIC #2264)                         |
| [discussions/2003-overhaul-guardrails-and-automation/20261003-specifications-and-rationale/](discussions/2003-overhaul-guardrails-and-automation/20261003-specifications-and-rationale/)         | Specifications and rationale: tests as specification, where the why lives (EPIC #2003) |
| [discussions/2003-overhaul-guardrails-and-automation/20261007-ai-model-provenance-in-commits/](discussions/2003-overhaul-guardrails-and-automation/20261007-ai-model-provenance-in-commits/)     | AI model provenance in commits: which models a commit records, and how (EPIC #2003)    |
| [discussions/2429-templated-documentation/20261009-templated-documentation-design/](discussions/2429-templated-documentation/20261009-templated-documentation-design/) | Templated documentation: rendering restated facts from committed data, combined with typed frontmatter (issue #2429, PR #2430) |
| [discussions/2491-i2p-peer-support/20261008-i2p-peer-support-design/](discussions/2491-i2p-peer-support/20261008-i2p-peer-support-design/) | I2P peer support design: PRs #2050 and #2059, their review, and open questions (EPIC #2491) |
| [discussions/2877-webtorrent-support/20261116-webtorrent-tracker-service/](discussions/2877-webtorrent-support/20261116-webtorrent-tracker-service/) | WebTorrent tracker service: hybrid desktop clients, WebSocket signalling, and open questions (issue #2877) |

## External Source Snapshots

Immutable, licensed copies of selected internet sources used for reproducible research and offline
agent/human review. These snapshots are evidence, not Torrust policy.

| Location | Description |
| -------- | ----------- |
| [external-snapshots/README.md](external-snapshots/README.md) | Admission, provenance, integrity, trust, and update policy |
| [Open Knowledge Format 0.2](external-snapshots/open-knowledge-format/0.2/PROVENANCE.md) | Pinned OKF specification, Apache-2.0 license, and source metadata |

## Issue Specifications

Structured specification documents linked to GitHub issues. Used for planning and tracking
implementation work before and during development.

| Location                             | Description                                               |
| ------------------------------------ | --------------------------------------------------------- |
| [issues/README.md](issues/README.md) | Overview, folder structure, and workflow skill references |
| [issues/drafts/](issues/drafts/)     | Specs not yet linked to a GitHub issue                    |
| [issues/open/](issues/open/)         | Active specs for open GitHub issues                       |
| [issues/closed/](issues/closed/)     | Recently closed specs kept temporarily for reference      |

## Refactor Plans

Specification documents for larger refactoring efforts, following the same lifecycle as issue
specs (drafts → open → closed).

| Location                                         | Description                                         |
| ------------------------------------------------ | --------------------------------------------------- |
| [refactor-plans/drafts/](refactor-plans/drafts/) | Draft refactor plans not yet tied to a GitHub issue |
| [refactor-plans/open/](refactor-plans/open/)     | Active refactor plan specs                          |
| [refactor-plans/closed/](refactor-plans/closed/) | Completed refactor plans kept for reference         |

## Pull-Request Reviews

Records of all PR review findings, their independently tracked resolutions, and consolidated
responses.

| Document                                     | Description                                      |
| -------------------------------------------- | ------------------------------------------------ |
| [pr-reviews/README.md](pr-reviews/README.md) | Overview of the unified PR review audit archive |

## Skills and Conventions

Internal documentation on project-specific conventions used by both humans and AI agents.

| Document                                                                             | Description                                                                                |
| ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| [skills/semantic-skill-link-convention.md](skills/semantic-skill-link-convention.md) | Frontmatter schema, `skill-link` marker catalog, and machine-readable metadata conventions |

## Templates

Canonical document templates. Copy the appropriate template when creating a new artifact of
that type.

| Template                                                                               | Description                                                       |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| [templates/README.md](templates/README.md)                                             | Template catalog, purpose, destinations, and usage policy         |
| [templates/ADR.md](templates/ADR.md)                                                   | Template for Architectural Decision Records                       |
| [templates/AGENT-REVIEW-REPORTS.md](templates/AGENT-REVIEW-REPORTS.md)                 | Template for chronological issue-local independent-review reports |
| [templates/CARGO-DEPENDENCY-UPDATE-PR.md](templates/CARGO-DEPENDENCY-UPDATE-PR.md)     | Template for Cargo dependency-update PR descriptions              |
| [templates/DISCUSSION.md](templates/DISCUSSION.md)                                     | Template for design discussions held in attributed rounds         |
| [templates/GITHUB-WORKFLOW-ACTIONS-UPDATE-PR.md](templates/GITHUB-WORKFLOW-ACTIONS-UPDATE-PR.md) | Template for GitHub workflow-action update PR descriptions |
| [templates/EPIC.md](templates/EPIC.md)                                                 | Template for EPIC issue specifications                            |
| [templates/IMPLEMENTATION-RETROSPECTIVE.md](templates/IMPLEMENTATION-RETROSPECTIVE.md) | Template for issue-local implementation retrospectives            |
| [templates/ISSUE.md](templates/ISSUE.md)                                               | Template for task / bug / feature issue specifications            |
| [templates/MANUAL-VERIFICATION-EVIDENCE.md](templates/MANUAL-VERIFICATION-EVIDENCE.md) | Template for issue-local manual verification evidence             |
| [templates/REFACTOR-PLAN.md](templates/REFACTOR-PLAN.md)                               | Template for refactor plan specifications                         |
| [templates/SECURITY-ANALYSIS.md](templates/SECURITY-ANALYSIS.md)                       | Template for public scanner-finding and vulnerability analysis    |
| [templates/SECURITY-REPORT.md](templates/SECURITY-REPORT.md)                           | Template for handled coordinated-disclosure records               |
| [templates/PACKAGE-README.md](templates/PACKAGE-README.md)                             | Template for the README of a workspace package (crates.io, docs.rs) |
| [templates/PR-REVIEW-RETROSPECTIVE.md](templates/PR-REVIEW-RETROSPECTIVE.md)           | Template for PR review retrospectives, when warranted             |
| [templates/PR-REVIEW-TEMPLATE.md](templates/PR-REVIEW-TEMPLATE.md)                     | Template for tracking all PR review findings and responses        |
| [templates/REVIEW-FINDINGS.md](templates/REVIEW-FINDINGS.md)                           | Advisory reviewer finding format for inline review threads        |
| [templates/RUNNER-HEALTH-REPORT.md](templates/RUNNER-HEALTH-REPORT.md) | Template for periodic self-hosted runner health reports |

## Media

Images, diagrams, flamegraphs, benchmark reports, and sample torrent files used in
documentation.

| Location                           | Description                                                                  |
| ---------------------------------- | ---------------------------------------------------------------------------- |
| [media/](media/)                   | Top-level media assets (flamegraphs, benchmark screenshots, sample torrents) |
| [media/demo/](media/demo/)         | Screenshots and assets used in demo documentation                            |
| [media/packages/](media/packages/) | Package architecture diagrams                                                |

## Licenses

Full license texts referenced by the project.

| Location               | Description                      |
| ---------------------- | -------------------------------- |
| [licenses/](licenses/) | AGPL-3.0 and MIT-0 license files |

[docs]: https://docs.rs/torrust-tracker/latest/torrust_tracker/
