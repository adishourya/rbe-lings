// GOAL
//   Practise atomic read-modify-write operations (`fetch_add`, `fetch_max`), a `compare_exchange`
//   retry loop, and `Relaxed` ordering for values nobody synchronises on.
//
//   `Stats` is shared by many threads through `&Stats` (no lock).
//
// DO
//   1. Fill in `next_id`: unique ids 0, 1, 2, ... even when called from many threads.
//   2. Fill in `record`: count the request and keep the largest latency seen.
//   3. Fill in `saturating_add`: add to `budget` but never go above `limit`, using a
//      `compare_exchange` loop (`fetch_add` can't do this: it would overshoot first).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   ids=4 requests=4 max=30
//
// `rbe` also runs the tests at the bottom of this file.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

#[derive(Default)]
struct Stats {
    next: AtomicU64,
    requests: AtomicU64,
    max_latency: AtomicU64,
    budget: AtomicU64,
}

impl Stats {
    fn next_id(&self) -> u64 {
        todo!()
    }

    fn record(&self, latency: u64) {
        todo!()
    }

    // Returns how much was actually added.
    fn saturating_add(&self, amount: u64, limit: u64) -> u64 {
        todo!()
    }
}

fn main() {
    let stats = Stats::default();
    thread::scope(|s| {
        for t in 0..4 {
            let stats = &stats;
            s.spawn(move || {
                stats.next_id();
                stats.record(10 * t);
            });
        }
    });
    println!(
        "ids={} requests={} max={}",
        stats.next.load(Ordering::Relaxed),
        stats.requests.load(Ordering::Relaxed),
        stats.max_latency.load(Ordering::Relaxed)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_ids() {
        let stats = Stats::default();
        let mut ids: Vec<u64> = thread::scope(|s| {
            let hs: Vec<_> = (0..8)
                .map(|_| s.spawn(|| (0..1000).map(|_| stats.next_id()).collect::<Vec<_>>()))
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        ids.sort();
        assert_eq!(ids, (0..8000).collect::<Vec<_>>());
    }

    #[test]
    fn records() {
        let stats = Stats::default();
        thread::scope(|s| {
            for t in 0..8u64 {
                let stats = &stats;
                s.spawn(move || {
                    for i in 0..1000 {
                        stats.record((i * 7 + t * 13) % 997);
                    }
                });
            }
        });
        assert_eq!(stats.requests.load(Ordering::Relaxed), 8000);
        assert_eq!(stats.max_latency.load(Ordering::Relaxed), 996);
    }

    #[test]
    fn saturating() {
        let stats = Stats::default();
        assert_eq!(stats.saturating_add(7, 10), 7);
        assert_eq!(stats.saturating_add(7, 10), 3);
        assert_eq!(stats.saturating_add(7, 10), 0);
        let stats = Stats::default();
        let added: u64 = thread::scope(|s| {
            let hs: Vec<_> = (0..8)
                .map(|_| {
                    s.spawn(|| {
                        (0..500)
                            .map(|_| stats.saturating_add(3, 10_000))
                            .sum::<u64>()
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).sum()
        });
        assert_eq!(added, 10_000);
        assert_eq!(stats.budget.load(Ordering::Relaxed), 10_000);
    }
}
