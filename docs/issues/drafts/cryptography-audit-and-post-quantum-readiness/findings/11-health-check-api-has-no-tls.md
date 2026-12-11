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

Low while it stays on localhost. The health check returns status information, and for each
service it includes the configured `public_url`
(`packages/axum-health-check-api-server/src/handlers.rs:46`, `resources.rs:18`). If an operator
puts a tracker key in that URL, for example an `/announce/{key}` address, the response
discloses the key. So the response is not free of secrets in every configuration, and an
operator who exposes the endpoint on another interface exposes that too.

## Ideas for the fix

- Option A: leave it, and document that it is meant for localhost or the container network.
- Option B: add the same `tls_config` for consistency.
- In both cases, consider masking a key in `public_url` in the response, as the request logs
  already do for keys.

The author leans to option A. This is a question for the maintainer more than a defect.

## Evidence

- S26, section 2.1, tenet 2, is the general argument for option B: all communication is
  secured regardless of network location.

## Not verified

- Whether `public_url` is validated or masked anywhere before it reaches the response.
