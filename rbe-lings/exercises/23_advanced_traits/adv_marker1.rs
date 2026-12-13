// Practises: auto traits (`Send`, `Sync`) and how a type gets or loses them through its
// fields; compile-time assertions with `fn assert_send_sync<T: Send + Sync>()`; opting out
// with `PhantomData<*const ()>`; and a marker trait of your own.
// Lesson: 23 · Advanced Traits & Types → Sealed traits, marker traits and auto traits
//
// `Stats` is shared by several worker threads through an `Arc`. That needs `Stats: Send + Sync`,
// and it's neither, because of the types of its fields.
//
// TODO (1): change the field types (not the struct's purpose) so `Stats` is `Send + Sync`:
//           `Rc<str>` → a thread-safe shared string; `Cell<u64>` → an atomic counter. Then
//           update the methods to match.
// TODO (2): `LocalToken` must stay on the thread that made it (think: a GUI handle). It holds
//           only a `u32`, so it's `Send` today. Add a zero-sized field that makes it `!Send` and
//           `!Sync` (and fix `LocalToken::new`).
// TODO (3): `Audited` is a marker trait: "every change to this type is logged". Implement it
//           for `Stats` (only), so `publish` accepts it.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

fn assert_send_sync<T: Send + Sync>() {}

trait Audited {}

struct Stats {
    name: Rc<str>,
    hits: Cell<u64>,
}

impl Stats {
    fn new(name: &str) -> Self {
        Stats {
            name: Rc::from(name),
            hits: Cell::new(0),
        }
    }

    fn hit(&self) {
        self.hits.set(self.hits.get() + 1);
    }

    fn hits(&self) -> u64 {
        self.hits.get()
    }
}

struct LocalToken {
    id: u32,
}

impl LocalToken {
    fn new(id: u32) -> Self {
        LocalToken { id }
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
