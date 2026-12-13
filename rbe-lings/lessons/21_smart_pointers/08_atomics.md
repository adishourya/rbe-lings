# Atomics and memory ordering

A `Mutex<u64>` to count events works, but it's heavy: every increment may involve the OS. For a
single integer or flag, the CPU can do it directly. `std::sync::atomic` has `AtomicBool`,
`AtomicUsize`, `AtomicI32`, `AtomicU64`, `AtomicPtr<T>` and friends: integers that many threads
may read and write through a *shared* reference (`&self`), without a lock and without a data
race.

## Operations

All of them take `&self`, so an atomic can live in a `static` or an `Arc`:

- `load(order)`, `store(v, order)`
- `swap(v, order)`: store, returning the old value
- `fetch_add`, `fetch_sub`, `fetch_and`, `fetch_or`, `fetch_max`, ...: read-modify-write in one
  indivisible step, returning the *old* value
- `compare_exchange(expected, new, success_order, failure_order)`: "if the value is still
  `expected`, set it to `new`". Returns `Ok(old)` on success and `Err(actual)` otherwise. It's
  the building block for everything else; it is usually used in a retry loop.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

static REQUESTS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    // `thread::scope` (next lesson) joins all spawned threads before it returns.
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    REQUESTS.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("{}", REQUESTS.load(Ordering::Relaxed)); // always 4000
}
```

Note what would go wrong with `let n = X.load(..); X.store(n + 1, ..);`: each step is atomic,
but the pair is not. Two threads can both load 7 and both store 8. Use one `fetch_add` (or a
`compare_exchange` loop) for read-modify-write.

## Memory ordering

Atomicity says one *variable* is never torn. The `Ordering` argument is about *other* memory:
what a thread may assume about writes to other variables that happened before. Compilers and
CPUs reorder independent memory operations freely, so without ordering, "I saw the flag" does
not imply "I see the data written before the flag".

- **`Relaxed`**: only atomicity, no ordering with anything else. Right for counters and
  statistics where nobody draws conclusions about other data from the value.
- **`Release`** (on a store) and **`Acquire`** (on a load) work as a pair. If thread B's
  `Acquire` load reads the value written by thread A's `Release` store, then *everything* A did
  before the store is visible to B after the load. This is how you publish data.
- **`AcqRel`**: both, for read-modify-write operations (`swap`, `compare_exchange`, ...).
- **`SeqCst`**: Acquire/Release plus one global order of all `SeqCst` operations that every
  thread agrees on. The safe default when you're unsure; rarely actually needed.

## A spinlock: why Acquire/Release matters

A lock is the classic Acquire/Release pair. Locking *acquires* (we must see everything the
previous holder wrote); unlocking *releases* (the next holder must see what we wrote):

```rust
use std::sync::atomic::{AtomicBool, Ordering};

pub struct RawSpinLock {
    locked: AtomicBool,
}

impl RawSpinLock {
    pub const fn new() -> Self {
        RawSpinLock { locked: AtomicBool::new(false) }
    }

    pub fn lock(&self) {
        // Try to flip false -> true; if someone else holds it, spin and retry.
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
    }

    pub fn unlock(&self) {
        self.locked.store(false, Ordering::Release);
    }
}

fn main() {
    let l = RawSpinLock::new();
    l.lock();
    l.unlock();
    println!("locked and unlocked");
}
```

With `Relaxed` instead, the flag itself would still flip correctly: two threads would never both
"hold" the lock. But the *data the lock protects* would not be ordered with the flag. The next
holder could read stale values written before the unlock, or the compiler could move the
protected writes to after `unlock`. Such bugs often don't show up on x86 (whose loads and stores
are already strongly ordered) and then appear on ARM. The Rust memory model calls it a data race
on the protected data, which is undefined behaviour.

`compare_exchange_weak` may fail spuriously even when the value matches; that's fine in a loop
and can be cheaper on some CPUs. Use the strong `compare_exchange` outside loops.

## Traps

- **Atomics aren't a free lunch.** Contended atomics bounce a cache line between cores. Many
  threads hammering one counter can be slower than per-thread counters summed at the end.
- **Spinlocks are rarely the right lock** in user space: a thread spinning while the holder is
  descheduled wastes its whole time slice. `Mutex` spins briefly and then sleeps. Write one to
  learn; use `Mutex` in real code.
- **Two atomics are not one transaction.** Checking `a` then updating `b` can interleave with
  other threads in between. If two values must change together, use a lock (or pack them into
  one atomic).
- **`SeqCst` everywhere isn't wrong, just slower.** But don't mix orderings at random: think in
  Release/Acquire pairs.

## See also

- [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html) and
  [`Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)
- The Rustonomicon: [Atomics](https://doc.rust-lang.org/nomicon/atomics.html)
- Mara Bos, *Rust Atomics and Locks*: [Memory ordering](https://marabos.nl/atomics/memory-ordering.html)
  and [Building our own spin lock](https://marabos.nl/atomics/building-spinlock.html)
