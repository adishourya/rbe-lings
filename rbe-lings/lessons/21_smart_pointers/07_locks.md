# Mutex, RwLock and Condvar

`Arc` lets threads *share* a value, but only immutably. To change shared data from several
threads you need a lock: the thread-safe counterpart of `RefCell`. Where a `RefCell` panics on a
conflicting borrow, a lock *waits* until the other thread is done.

## `Mutex<T>`: one at a time

In Rust the mutex *contains* the data it protects. The only way to reach the data is `lock()`,
which blocks until the lock is free and returns a `MutexGuard<T>`. The guard derefs to `T`
(mutably) and unlocks when it's dropped. You can't forget to lock, and you can't forget to
unlock.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let hits = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<_> = (0..4)
        .map(|id| {
            let hits = Arc::clone(&hits);
            thread::spawn(move || {
                hits.lock().unwrap().push(id); // guard dropped at the `;`
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let mut v = hits.lock().unwrap();
    v.sort();
    println!("{v:?}");
}
```

## Poisoning

If a thread panics *while holding the guard*, the data may be half-updated. The mutex remembers
this: it becomes *poisoned*, and every later `lock()` returns `Err(PoisonError)`. That's why you
see `.lock().unwrap()` everywhere: "if someone panicked mid-update, panic too".

When you know the data is still usable (say, a counter or a log that is valid at every step),
you can recover: the `PoisonError` still carries the guard.

```rust,ignore
let guard = match m.lock() {
    Ok(g) => g,
    Err(poisoned) => poisoned.into_inner(), // take the guard anyway
};
```

`Mutex::clear_poison` resets the flag once you've repaired the data.

## `RwLock<T>`: many readers or one writer

`RwLock` is the threaded `RefCell`: `read()` gives a shared `RwLockReadGuard` and any number of
them can exist at once; `write()` waits until there are no readers and gives an exclusive guard.
It pays off for data that is read often and written rarely (a config, a routing table). For
short critical sections a `Mutex` is often faster, because an `RwLock` does more bookkeeping.

## `Condvar`: wait until something is true

A `Mutex` protects data; it can't tell you when the data *changes*. A thread waiting for "the
queue is not empty" shouldn't spin calling `lock()` in a loop. A `Condvar` lets it sleep:

- `cvar.wait(guard)` atomically unlocks the mutex and goes to sleep; when woken it re-locks and
  returns the guard.
- `cvar.notify_one()` / `notify_all()` wake waiting threads.

Waits can wake up *spuriously* (with nothing changed), and another thread may have taken the
item first. So always wait in a loop that re-checks the condition, or use `wait_while`, which
does the loop for you:

```rust
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let pair = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));

    let consumer = {
        let pair = Arc::clone(&pair);
        thread::spawn(move || {
            let (queue, ready) = &*pair;
            let mut sum = 0;
            for _ in 0..3 {
                let mut q = ready.wait_while(queue.lock().unwrap(), |q| q.is_empty()).unwrap();
                sum += q.pop_front().unwrap();
            }
            sum
        })
    };

    let (queue, ready) = &*pair;
    for x in [1, 2, 3] {
        queue.lock().unwrap().push_back(x);
        ready.notify_one();
    }
    println!("sum = {}", consumer.join().unwrap());
}
```

## Traps

- **Guard lifetime = lock lifetime.** `let x = m.lock().unwrap();` holds the lock until `x` goes
  out of scope. Do slow work (I/O, sleeping, joining threads) after dropping the guard.
- **Temporaries in `match`/`if let`.** `match m.lock().unwrap().pop() { ... }` keeps the lock for
  the whole `match`. Bind the result first: `let item = m.lock().unwrap().pop();`.
- **Deadlock.** Locking the same `Mutex` twice in one thread deadlocks (or panics); it is not
  re-entrant. Two threads taking two locks in opposite orders deadlock. Always take locks in one
  global order.
- **Never send a `MutexGuard` to another thread** (it isn't `Send`), and don't `wait` on a
  `Condvar` with guards from two different mutexes.

## See also

- [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html),
  [`RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html),
  [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html),
  [`PoisonError`](https://doc.rust-lang.org/std/sync/struct.PoisonError.html)
- The Book: [Shared-state concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- Mara Bos, *Rust Atomics and Locks*, [chapter 1](https://marabos.nl/atomics/basics.html)
