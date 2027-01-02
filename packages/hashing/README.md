# Torrust Tracker Hashing

`torrust-tracker-hashing` provides BLAKE3 digests and message authentication for data whose
format the project controls. Keyed BLAKE3 uses the same primitive for authentication and
pseudorandom output. External formats keep the algorithms they specify.

## Where it fits

This utility library depends directly on external crates so any tracker layer can use it.
See the [package catalog](https://github.com/torrust/torrust-tracker/blob/develop/docs/packages.md#package-catalog).

## Main API

Call `hash` for a digest. For keyed hashing, generate 32 uniformly random bytes in a
`Zeroizing` buffer and pass it to `Key::new`. Generate an independent key for each purpose.
If you reuse one key for two purposes, this API gives you no separation between them.

Call `Key::start` and feed the message to `Mac::update`. Each update appends bytes directly.
Clone the state after a common prefix to avoid feeding those bytes again. BLAKE3 buffers
the first 64 bytes, so cloning saves compression work only for longer prefixes.
`Mac::finalize` and `hash` return the default 32 bytes so each consumer can apply its own
format's truncation and byte order. Compare authentication tags in constant time.

## Implementation choices

The `blake3` crate provides both modes. With `pure`, version 1.8.9 uses Rust hashing backends.
On x86, `blake3` uses the CPU features reported by `cpufeatures` to choose AVX2, SSE4.1 or
SSE2 at runtime when available. The build script still probes the C compiler on x86, but
`pure` excludes AVX-512 regardless of the result.
On AArch64 it skips the automatic NEON backend. Upstream marks `pure` as unstable.
Check these choices on each upgrade.

The files published with `blake3` 1.8.9 mention no audit. Under the BLAKE3 decision record,
if the crate has no audit, the maintainer decides whether to adopt it.

BLAKE3 uses the key directly, so we can store it in `SecretBox` and start a fresh hasher
for each message. `SecretBox` wipes the stored key on drop. The `zeroize` feature
lets `Zeroizing` wipe each keyed hasher on drop, including clones. `Key::new` drops its input
guard before returning. Wiping is best effort. Moves, hashing temporaries, the compiler and
the operating system can leave copies behind. Callers own the returned bytes.

## Stability

The package is versioned independently. During 0.x development the API can change in a minor release.

## Documentation

[API documentation](https://docs.rs/torrust-tracker-hashing)

## License

The project is licensed under the [GNU Affero General Public License](LICENSE) (`AGPL-3.0-only`).
