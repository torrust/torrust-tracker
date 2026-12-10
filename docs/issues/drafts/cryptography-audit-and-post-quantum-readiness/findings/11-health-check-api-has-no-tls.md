# Finding 11 - The health check API has no TLS option

| Field           | Value                                  |
| --------------- | -------------------------------------- |
| Priority        | Low (author's proposal)                |
| Type of fix     | A decision; maybe no change            |
| Quantum-related | No                                     |
| Status          | Not started. No issue                  |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The HTTP tracker and the REST API have a `tls_config`. The health check API has none. It binds
to localhost by default.

## Where

- `packages/configuration/src/v3_0_0/tls.rs`: `tls_config` with `ssl_cert_path` and
  `ssl_key_path`, used by the other two services.

## Risk

Low. The health check returns status information and carries no secrets. It matters only if an
operator exposes it on another interface.

## Ideas for the fix

- Option A: leave it, and document that it is meant for localhost or the container network.
- Option B: add the same `tls_config` for consistency.

The author leans to option A. This is a question for the maintainer more than a defect.

## Evidence

- S26, section 2.1, tenet 2, is the general argument for option B: all communication is
  secured regardless of network location.

## Not verified

- What the health check response contains in every configuration.
