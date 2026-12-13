use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

fn assert_send_sync<T: Send + Sync>() {}

trait Audited {}

// `Arc<str>` and `AtomicU64` are both `Send + Sync`, so `Stats` is too: auto traits are
// worked out from the fields, nobody writes `impl Send for Stats`.
struct Stats {
    name: Arc<str>,
    hits: AtomicU64,
}

impl Stats {
    fn new(name: &str) -> Self {
        Stats {
            name: Arc::from(name),
            hits: AtomicU64::new(0),
        }
    }

    fn hit(&self) {
        // A plain counter: no other memory is published through it, so `Relaxed` is enough.
        self.hits.fetch_add(1, Ordering::Relaxed);
    }

    fn hits(&self) -> u64 {
        self.hits.load(Ordering::Relaxed)
    }
}

impl Audited for Stats {}

// Raw pointers are neither `Send` nor `Sync`, and `PhantomData<T>` has T's auto traits
// without storing a T: zero bytes, and the token can no longer cross threads.
struct LocalToken {
    id: u32,
    _local: PhantomData<*const ()>,
}

impl LocalToken {
    fn new(id: u32) -> Self {
        LocalToken {
            id,
            _local: PhantomData,
        }
    }
}

fn publish<T: Audited>(_: &T) -> &'static str {
    "published"
}

// Four threads, each hitting the shared stats `per_thread` times.
fn count_in_parallel(per_thread: u64) -> u64 {
    let stats = Arc::new(Stats::new("requests"));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let stats = Arc::clone(&stats);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    stats.hit();
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("{}: {}", stats.name, stats.hits());
    stats.hits()
}

fn main() {
    assert_send_sync::<Stats>();
    let token = LocalToken::new(7);
    println!("token {} {}", token.id, publish(&Stats::new("x")));
    count_in_parallel(1000);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_counter() {
        assert_eq!(count_in_parallel(2500), 10_000);
    }

    #[test]
    fn token_is_zero_cost() {
        assert_eq!(std::mem::size_of::<LocalToken>(), 4);
        assert_eq!(LocalToken::new(3).id, 3);
    }
}
