//! Probe: which Windows UDP receive errors reach `recv_from` on a server-style
//! (unconnected) socket, and would the tracker's receive loop drop or stop on each?
//!
//! The tracker's `Receiver` (packages/udp-server/src/server/receiver.rs) owns an
//! unconnected `UdpSocket`, binds it, and reads with `recv_from` into a
//! `MAX_PACKET_SIZE` (1496-byte) buffer. The fix in commit 536ec0337 drops a
//! datagram only when `is_per_datagram_receive_error` returns true, and stops the
//! listener on every other error. This probe asks, on the running OS:
//!
//!   - `WSAEMSGSIZE` (10040): an oversized datagram. The known, fixed case. Control.
//!   - `WSAECONNRESET` (10054): an earlier reply met a closed port (ICMP port
//!     unreachable). In the drop set.
//!   - `WSAENETRESET` (10052): an earlier reply's TTL expired in transit (ICMP
//!     time exceeded). NOT in the drop set, so the loop would stop on it.
//!
//! For each error it prints the kind, the raw OS error, and the verdict the
//! tracker's classifier would reach. Linux and macOS report none of these on a
//! local send, so there every row is Ok or a timeout: the probe is meaningful
//! only on Windows.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

/// The tracker's receive buffer (`MAX_PACKET_SIZE`).
const RECV_BUFFER: usize = 1496;

/// Winsock `WSAEMSGSIZE`: the datagram is larger than the receive buffer.
const WSAEMSGSIZE: i32 = 10040;

/// A mirror of `is_per_datagram_receive_error`
/// (packages/udp-server/src/server/launcher.rs) at commit 536ec0337. Kept in step
/// by hand: this is a throwaway probe, not part of the workspace.
fn is_per_datagram_receive_error(error: &io::Error) -> bool {
    error.raw_os_error() == Some(WSAEMSGSIZE)
        || matches!(
            error.kind(),
            io::ErrorKind::ConnectionReset | io::ErrorKind::Interrupted
        )
}

fn verdict(error: &io::Error) -> &'static str {
    if is_per_datagram_receive_error(error) {
        "DROP (loop keeps serving)"
    } else {
        "STOP (listener dies)"
    }
}

fn report(name: &str, result: io::Result<usize>) -> Option<i32> {
    match result {
        Ok(n) => {
            println!("{name:38} => Ok({n} bytes)   [no error]");
            None
        }
        Err(ref e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
            println!("{name:38} => timed out (no error was delivered to recv)");
            None
        }
        Err(e) => {
            println!(
                "{name:38} => Err(kind={:?}, os_error={:?})  => {}",
                e.kind(),
                e.raw_os_error(),
                verdict(&e),
            );
            e.raw_os_error()
        }
    }
}

/// Keep reading until an error arrives, a real datagram arrives, or the budget
/// runs out. An error derived from an ICMP message (connection reset, TTL
/// expiry) may surface a few reads after the send that caused it.
fn recv_until_error(socket: &UdpSocket) -> io::Result<usize> {
    let mut buf = vec![0u8; RECV_BUFFER];
    socket.set_read_timeout(Some(Duration::from_millis(300)))?;
    for _ in 0..10 {
        match socket.recv_from(&mut buf) {
            Ok((n, _from)) => return Ok(n),
            Err(ref e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                continue;
            }
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(io::ErrorKind::TimedOut, "no error within the read budget"))
}

/// Control: an oversized datagram from a client. Windows -> WSAEMSGSIZE.
fn probe_oversized() -> Option<i32> {
    let server = UdpSocket::bind("127.0.0.1:0").expect("bind server");
    let server_addr = server.local_addr().expect("server addr");
    let client = UdpSocket::bind("127.0.0.1:0").expect("bind client");
    client
        .send_to(&vec![0u8; RECV_BUFFER + 200], server_addr)
        .expect("client send oversized");
    let mut buf = vec![0u8; RECV_BUFFER];
    server
        .set_read_timeout(Some(Duration::from_millis(500)))
        .expect("set timeout");
    report("WSAEMSGSIZE  (oversized datagram)", server.recv_from(&mut buf).map(|(n, _)| n))
}

/// An earlier reply to a closed port. Windows -> WSAECONNRESET on a later recv.
fn probe_connection_reset() -> Option<i32> {
    let server = UdpSocket::bind("127.0.0.1:0").expect("bind server");
    // A local port with nothing bound: the send draws an ICMP port-unreachable.
    let dead: SocketAddr = "127.0.0.1:9".parse().unwrap();
    let _ = server.send_to(b"reply-to-a-dead-port", dead);
    report("WSAECONNRESET (reply to closed port)", recv_until_error(&server))
}

/// An earlier reply whose TTL expired in transit. Windows -> WSAENETRESET.
/// `connected` matches a socket that called `connect`; the tracker's does not,
/// so the unconnected row is the one that bears on the tracker.
fn probe_net_reset(connected: bool) -> Option<i32> {
    let server = UdpSocket::bind("0.0.0.0:0").expect("bind server");
    // A routable public address; with TTL 1 the first-hop router returns ICMP
    // time-exceeded. Port 9 (discard) is never answered, which is fine: the probe
    // wants the ICMP error, not a reply. No payload content is meaningful.
    let far: SocketAddr = "8.8.8.8:9".parse().unwrap();
    server.set_ttl(1).expect("set ttl 1");
    let label = if connected {
        server.connect(far).expect("connect far");
        let _ = server.send(b"ttl-limited reply");
        "WSAENETRESET (connected, ttl=1)"
    } else {
        let _ = server.send_to(b"ttl-limited reply", far);
        "WSAENETRESET (unconnected, ttl=1)"
    };
    let _ = server.set_ttl(64);
    report(label, recv_until_error(&server))
}

fn main() {
    println!("Windows UDP receive-error probe (receive buffer = {RECV_BUFFER} bytes)\n");
    println!("Each row shows the error reaching recv_from and the verdict the tracker's");
    println!("classifier (is_per_datagram_receive_error, commit 536ec0337) would reach.");
    println!("On Linux/macOS no local send produces these errors, so rows are Ok or time out.\n");

    let mut seen = Vec::new();
    seen.extend(probe_oversized());
    seen.extend(probe_connection_reset());
    // Only the unconnected socket models the tracker, so the tracker verdict rests
    // on the unconnected probe alone; the connected probe is reported separately.
    let unconnected = probe_net_reset(false);
    let connected = probe_net_reset(true);
    seen.extend(unconnected);
    seen.extend(connected);

    println!("\nSummary:");
    if unconnected == Some(10052) {
        println!("  WSAENETRESET (10052) reached recv_from on the unconnected socket (the one the");
        println!("  tracker uses) and is NOT in the drop set: the listener would STOP. The fix");
        println!("  does not cover it.");
    } else {
        println!("  WSAENETRESET (10052) did NOT reach recv_from on the unconnected socket (the one");
        println!("  the tracker uses) in this environment. This does not prove it cannot: CI may");
        println!("  drop the ICMP time-exceeded, or the OS may not associate it with an unconnected");
        println!("  socket. Result: inconclusive for the tracker; the other rows stand as observed.");
    }
    match connected {
        Some(code) => println!(
            "  Connected socket (does not model the tracker): recv delivered OS error {code}."
        ),
        None => println!("  Connected socket (does not model the tracker): no error was delivered."),
    }
    println!("  Observed OS errors: {seen:?}");
}
