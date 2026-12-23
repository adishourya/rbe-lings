# Sharing between threads: `Arc` and `Mutex`

Sometimes several threads must work on the same value. In chapter 14 that was `Rc<RefCell<T>>`.
Between threads it's `Arc<Mutex<T>>`:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let count = Arc::new(Mutex::new(0));
    let mut workers = Vec::new();
    for _ in 0..4 {
        let count = Arc::clone(&count);
        workers.push(thread::spawn(move || {
            for _ in 0..1000 {
                *count.lock().unwrap() += 1;
            }
        }));
    }
    for w in workers {
        w.join().unwrap();
    }
    println!("{}", count.lock().unwrap()); // 4000, always
}
```

- `Arc` is an `Rc` whose count is safe between threads (*atomic*).
- `Mutex` (*mutual exclusion*) lets only one in at a time. `lock()` waits for its turn, and gives
  access.
- What `lock` gives you is a *guard*. When it ends, the lock opens again. That's `Drop`.

**The value is inside the lock.** You can't get to it without locking, so you can't forget. And if
you try `Rc` here, it doesn't compile: `Rc<...> cannot be sent between threads safely`. Rust notes
for each type whether it can go to another thread (the traits `Send` and `Sync`). That's what
people mean by "fearless concurrency", and why the strict rule from chapter 4 is worth it.

For a simple counter there's something quicker: `AtomicU64`, with `fetch_add`. If many read and few
write, use an `RwLock`.

> **Footgun** What Rust doesn't prevent: a *deadlock*. One thread has lock A and waits for B,
> another has B and waits for A. Always take locks in the same order, and keep them only briefly.

## The usual mistake in C

```c,wrong,quiet
int count = 0;

void *work(void *unused) {
    for (int i = 0; i < 1000000; i++)
        count++; // read, add one, write back: another thread can get in between
    return NULL;
}

int main(void) {
    pthread_t a, b;
    pthread_create(&a, NULL, work, NULL);
    pthread_create(&b, NULL, work, NULL);
    pthread_join(a, NULL); pthread_join(b, NULL);
    printf("%d\n", count); // should be 2000000, and usually isn't
}
# #include <pthread.h>
# #include <stdio.h>
```

Two threads read 5, both add one, both write 6: one step is lost. It's called a *data race*, and
it's among the hardest bugs to find, because it's different every time and disappears when you look
closely. C has mutexes too, but it's only a comment that says which one belongs to which variable.
Safe Rust has no data races.
