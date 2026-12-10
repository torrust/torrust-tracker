# Finding 07 - The REST API token recipe gives 80 bits, and tokens are accepted in the URL

| Field           | Value                          |
| --------------- | ------------------------------ |
| Priority        | Low (author's proposal)        |
| Type of fix     | Documentation only             |
| Quantum-related | No                             |
| Status          | Not started. No issue          |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The README tells operators to create the admin token with a command that gives 10 random bytes
(80 bits). That is above the OWASP minimum for session identifiers, so it is not broken, but it
is below the 128 bits recommended for long-lived server-side tokens.

Two related observations, with no proposal yet:

- The token is also accepted in the `token` query parameter, where it can end up in access
  logs and proxies.
- The development and end-to-end configurations ship `admin = "MyAccessToken"`.

## Where

- `README.md:168-176`: `gpg --armor --gen-random 1 10`.
- `packages/axum-rest-api-server/src/v1/middlewares/auth.rs:160-168`: the comparison, which is
  already constant-time (see the [inventory](../cryptography-inventory.md)).

## Risk

Low. An 80-bit random token cannot be guessed over the network in practice.

## Ideas for the fix

- Change the recipe to 16 bytes or more (128 bits).
- Say in the documentation that the header is preferred over the query parameter.
- Possible later change, outside documentation: refuse to start with the example token outside
  development. Not proposed here.

## Evidence

- S18: at least 64 bits of entropy for session identifiers, and 128 bits or more for
  server-side tokens.
- S1 section 4.1.3: 112-bit strength is disallowed in 2030.

## Not verified

- Nothing. The recipe and the comparison were read in the code.
