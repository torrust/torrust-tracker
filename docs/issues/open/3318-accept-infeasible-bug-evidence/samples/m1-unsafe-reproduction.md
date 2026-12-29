# Sample: the container image build exhausts the memory of the host (issue #2853)

Background of a bug report. The container image build is `docker build` with the repository's `Containerfile`.

Cargo starts one `rustc` job per CPU core unless told otherwise. Several `Containerfile` steps have no limit: `cargo chef cook --tests --workspace --all-features` (debug and release chains), `cargo chef cook` of the shipped binaries, `cargo nextest archive` and `cargo build`. BuildKit also runs independent stages at the same time: in the release chain, `dependencies` (test cook) and `dependencies_shipped_thirdparty` (shipped cook) both stack on `dependencies_thirdparty`, and `build` and `build_shipped` both follow. So the number of concurrent `rustc` processes is roughly the core count times the number of overlapping stages, and each holds about 1.2-2.2 GB (LTO and many generics).

Field evidence from a maintainer workstation (32 threads, 62 GB RAM, 8 GB swap): the kernel OOM killer fired twice (2026-11-11 11:32 and 2026-11-12 21:10). Each time the kernel log showed 31 `rustc` processes running as root (inside Docker/BuildKit) holding 33-38 GB of RSS, RAM exhausted and swap full. The kernel killed the desktop application (the largest unprotected process; Docker is protected) and every session in it. The same failure already happened on the self-hosted CI runner (8 vCPU, 16 GB): `docs/self-hosted-runner.md` records that eight parallel `rustc` processes exhausted 16 GB on the first run, and the fix there was swap (a machine-level workaround, not available to contributors).

The reporter's machine is the only one available to the author, and other work runs on it. A build with a limit of 4 jobs was measured at a peak of 14 GB. The planned fix makes a limit of 4 jobs the default.
