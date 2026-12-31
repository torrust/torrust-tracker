# Finding 07 - The REST API token recipe gives 80 bits, and tokens are accepted in the URL

| Field           | Value                           |
| --------------- | ------------------------------- |
| Priority        | Low (author's proposal)         |
| Type of fix     | Documentation; an API change    |
| Quantum-related | No                              |
| Status          | Token recipe and API change implemented: [issue #3388](https://github.com/torrust/torrust-tracker/issues/3388), [specification](../../3388-2993-si-d-rest-api-token-only-in-header/ISSUE.md). Required before the release. The example token is not changed |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The README tells operators to create the admin token with a command that gives 10 random bytes
(80 bits). That is above the OWASP minimum for session identifiers, so it is not broken, but it
is below the 128 bits recommended for long-lived server-side tokens.

Two related observations:

- The token is also accepted in the `token` query parameter, where it can end up in access
  logs and proxies. The maintainer wants to remove this form and accept only the
  `Authorization` header (2026-12-10). See [Related work](#related-work).
- The development and end-to-end configurations ship `admin = "MyAccessToken"`.

## Where

- `README.md:168-176`: `gpg --armor --gen-random 1 10`.
- `packages/axum-rest-api-server/src/v1/middlewares/auth.rs:160-168`: the comparison, which is
  already constant-time (see the [inventory](../cryptography-inventory.md)).

## Risk

Low. An 80-bit random token cannot be guessed over the network in practice.

## Related work

The EPIC [#2993](../../../open/2993-secrets-and-client-error-text/EPIC.md) (keep secrets out
of errors, logs and client replies) already dealt with part of this:

- The REST client sends the token only in the `Authorization` header.
- Request logs show `***` in place of the `token` query parameter.
- It states that the server still accepts both forms. The author found no issue or spec that
  removes the query parameter from the server.

The module documentation of the middleware already says the header is the form that keeps the
token out of the URL (`packages/axum-rest-api-server/src/v1/middlewares/auth.rs:17-22`).

## Decided

- **The server stops accepting the token in the `token` query parameter, before the next
  tracker release** (maintainer, 2026-12-10). Only the `Authorization` header is accepted. It
  is a breaking change of the REST API, and a major version is where it belongs.
- **It becomes a subissue of EPIC #2993** (maintainer, 2026-12-10), not a new issue of this
  audit. The coordinator of that EPIC searched the GitHub issues and the specs on 2026-12-10
  and found no existing issue for it.
- **Implemented in [issue #3388](https://github.com/torrust/torrust-tracker/issues/3388)**
  (2026-12-30): the server refuses a request that sends the token only in the `token` query
  parameter, and the README recipe creates 32 random bytes. The sections Problem, Where and Related
  work describe the tree at the time of the audit; the example token `MyAccessToken` of the
  development configurations is unchanged.

## Ideas for the fix

- Remove the fallback to the query parameter in the `auth` middleware function: the read of
  `params.token` at `auth.rs:88` and the `(None, Some(token_from_get_param))` arm at
  `auth.rs:95`. A request with `?token=` and no header is then answered like any request
  without credentials.
- Update what still uses the query form: documents, skills, tests and scripts. On 2026-12-10
  about 40 lines outside `docs/issues/` and `docs/pr-reviews/` still contained `token=`.
- Upgrade notes: say that `?token=` stops working and show the header form.
- In the same change or apart: change the token recipe in the README to 16 bytes or more (128
  bits).
- Possible later change: refuse to start with the example token outside development. Not
  proposed here.

## Evidence

- S18: at least 64 bits of entropy for session identifiers, and 128 bits or more for
  server-side tokens.
- S1 section 4.1.3: the symmetric standards at the 112-bit security level are disallowed in
  2030. This is about symmetric strength; the dates for RSA and elliptic curves are in tables
  2 and 4 of S1.

## Not verified

- How many documents, skills and tests still use `?token=` after EPIC #2993.
