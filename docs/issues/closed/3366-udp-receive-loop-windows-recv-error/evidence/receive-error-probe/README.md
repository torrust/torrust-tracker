# UDP receive-error probe

A standalone, dependency-free probe used as manual-verification evidence for issue #3366
(see [`manual-verification-evidence.md`](../../manual-verification-evidence.md) V3). It checks, on
the operating system that runs it, which Winsock UDP receive errors reach `recv_from` on a
server-style (unconnected) socket like the tracker's, and prints the verdict the tracker's
classifier (`is_per_datagram_receive_error`, commit `536ec0337`) would reach for each: drop the
datagram and keep serving, or stop the loop.

It is a throwaway reproduction tool, not a workspace member: its `Cargo.toml` has an empty
`[workspace]` table so the tracker's lints and release tooling ignore it. The classifier logic in
`src/main.rs` is a hand-kept mirror of the real `is_per_datagram_receive_error`; if that function
changes, update this copy.

## Run

From this directory
(`docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/`):

```sh
cargo run
```

Run it from here, not the repository root: at the root, `cargo run` builds the workspace's default
package (the tracker), not this probe.

It is meaningful only on Windows: Linux and macOS report none of these errors on a local send, so
every row is `Ok` or a timeout.

## Provenance of the recorded run

The recorded run was on `windows-latest` with the stable toolchain, in the private repository
`josecelano-bot/windows-udp-probe`:
<https://github.com/josecelano-bot/windows-udp-probe/actions/runs/52269594046/job/161642984144>
(the URL needs access to that private repository). Its output is kept in
[`../windows-run-receive-errors-probe.txt`](../windows-run-receive-errors-probe.txt). Because the
source lives here, the check can be repeated from this repository alone.
