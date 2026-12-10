# Finding 08 - HTTP tracker authentication keys are stored in plain text

| Field           | Value                                        |
| --------------- | -------------------------------------------- |
| Priority        | Medium (author's proposal)                   |
| Type of fix     | Our change, with a database migration        |
| Quantum-related | No                                           |
| Status          | Not started. No issue                        |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The keys that give access to a private tracker are stored as they are in the database and in
memory. Anyone who can read the database, a backup or a dump can use every key. The keys are
also looked up by plain equality, and they travel in the URL path.

## Where

- `packages/tracker-core/src/authentication/key/peer_key.rs:153-160`, `Key::random`: 32
  characters from `[A-Za-z0-9]` with `rand::rng()`, about 190 bits. The generation is fine.
- `Key::new` (`peer_key.rs:131-142`) accepts a key supplied by the operator through
  `POST /keys`. It checks only the length and the characters, so a supplied key can have low
  entropy, for example 32 repeated letters.
- The three `auth_key_store.rs` drivers store the key in the `keys` table. An in-memory
  `HashMap` holds them too.
- The key is sent as `/announce/{key}`.

## Risk

A database leak becomes an access leak. The key in the URL path is part of the BitTorrent
tracker convention and cannot change without breaking clients.

## Ideas for the fix

- Store only a hash of the key and look up by the hash. For a key the tracker generated,
  SHA-256 is enough, because the key is random and long; a slow password hash is not needed.
- That reasoning does not hold for a key the operator supplied, or for existing keys of
  unknown origin: after a database leak an attacker can test guesses against a fast hash. The
  issue for this finding must decide what to do with them: reject supplied keys that are not
  random enough, stop accepting supplied keys, or document that a supplied key must be random.
- Looking up by hash also removes the timing question of the equality lookup.
- Cost: a one-way database migration for existing keys. Anything that reads keys directly from
  the `keys` table stops working.
- The REST API does not need a breaking change. Its key endpoints
  (`packages/axum-rest-api-server/src/v1/context/auth_key/routes.rs`) generate a key, add a
  given key, delete a key and reload keys. None of them lists stored keys, and a generated key
  is already returned only once.

## Evidence

- **No high-reputation source verified yet.** S23 recommends storing only the hash of an API
  key, but it is one author's article. Before this becomes an issue it must cite a standard
  (for example NIST SP 800-63-4 or OWASP), or be dropped.

## Not verified

- Whether any external tool (for example the Torrust Index) reads keys from the tracker's
  database directly.
