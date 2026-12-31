//! Benchmarks for issuing and validating UDP connection IDs (cookies).
//!
//! `make` runs for every connect request and `check` for every announce and
//! scrape request, so these functions sit on the UDP tracker's hot path.

use std::hint::black_box;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use torrust_tracker_udp_core::connection_cookie;

fn bench_connection_cookie(c: &mut Criterion) {
    let endpoint = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 6881);
    let listener = connection_cookie::standalone(Duration::from_secs(3));

    let mut group = c.benchmark_group("udp_tracker/connection_cookie");
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));
    group.bench_function("issue", |b| {
        b.iter(|| connection_cookie::issue(&listener, black_box(endpoint)).expect("issue within budget"));
    });
    group.bench_function("verify", |b| {
        b.iter_batched(
            || connection_cookie::issue(&listener, endpoint).expect("issue benchmark ID"),
            |id| connection_cookie::verify(&listener, black_box(endpoint), black_box(id)).expect("verify within budget"),
            criterion::BatchSize::SmallInput,
        );
    });
    group.finish();
}

criterion_group!(benches, bench_connection_cookie);
criterion_main!(benches);
