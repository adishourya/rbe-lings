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
        // One indivisible read-modify-write. `load` then `store(id + 1)` would let two threads
        // read the same id and both hand it out. `Relaxed` is enough: the id is all we care
        // about, no other memory is published through this counter.
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    fn record(&self, latency: u64) {
        self.requests.fetch_add(1, Ordering::Relaxed);
        // `fetch_max` is itself a compare-and-swap loop, done for us.
        self.max_latency.fetch_max(latency, Ordering::Relaxed);
    }

    // Returns how much was actually added.
    fn saturating_add(&self, amount: u64, limit: u64) -> u64 {
        let mut current = self.budget.load(Ordering::Relaxed);
        loop {
            let new = (current + amount).min(limit);
            // Only store `new` if nobody changed the budget since we read it; otherwise we get
            // the fresh value back in `Err` and recompute from that.
            match self.budget.compare_exchange_weak(
                current,
                new,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return new - current,
                Err(actual) => current = actual,
            }
        }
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
