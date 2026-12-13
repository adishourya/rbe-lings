# Tokio: runtimes, tasks and JoinHandles

The standard library defines `Future` but ships no executor, no async timers and no async I/O.
Those come from a *runtime* crate, and the de facto standard is [tokio](https://tokio.rs). It
is the executor of the last lesson, grown up: a multi-threaded work-stealing scheduler, an I/O
driver, timers, and async versions of channels, locks and the file system.

Tokio is split into features so you only compile what you use. This chapter uses
`tokio = { version = "1", features = ["rt", "rt-multi-thread", "macros", "sync", "time"] }`;
applications often just enable `"full"`.

## Getting a runtime

Async code needs a runtime to run on. There are two ways to start one.

The attribute way, for `main`:

```rust,ignore
#[tokio::main]
async fn main() {
    println!("inside the runtime");
}
```

The macro rewrites this into a plain `fn main` that builds a multi-threaded runtime and calls
`block_on` on your body. Written out by hand, which is also what you do when you need to
choose settings, or start async code from a normal function such as a `#[test]`:

```rust,ignore
fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all() // I/O and timer drivers; without it, `tokio::time::sleep` panics
        .build()
        .unwrap();
    rt.block_on(async {
        println!("inside the runtime");
    });
}
```

`Builder::new_current_thread()` gives a single-threaded runtime: every task runs on the thread
that calls `block_on`. Tests use it a lot because it is cheap and deterministic, and
`#[tokio::test]` (which builds one per test) does exactly that. Ask for more with
`#[tokio::test(flavor = "multi_thread", worker_threads = 2)]`.

## Spawning tasks

`tokio::spawn(future)` hands a future to the runtime as a new task and returns at once. The
task starts running in the background, possibly on another thread, and you get a `JoinHandle`:

```rust
#[tokio::main]
async fn main() {
    let handles: Vec<_> = (1..=3u64)
        .map(|i| tokio::spawn(async move { i * i }))
        .collect();
    let mut total = 0;
    for h in handles {
        total += h.await.unwrap(); // JoinHandle<u64> is a future of Result<u64, JoinError>
    }
    println!("{total}");
}
```

Things to know about `JoinHandle`:

- Awaiting it gives `Result<T, JoinError>`. If the task panicked, the panic is caught and you
  get an `Err` whose `is_panic()` is true: one task's panic does not bring the program down.
- Dropping a `JoinHandle` does **not** cancel the task; it *detaches* it, and it keeps running.
  Call `handle.abort()` to cancel it (the next `.await` gets a `JoinError` with
  `is_cancelled()`).
- Spawn everything first, then await. `spawn(a).await; spawn(b).await;` runs `a` and `b` one
  after the other.

## Why `spawn` wants `'static + Send`

```rust,ignore
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static;
```

- **`'static`**: the task may outlive the function that spawned it, so it cannot borrow that
  function's locals. Move owned data in with `async move`, and share with `Arc`. This is the
  same rule as `std::thread::spawn`. The error reads "async block may outlive the current
  function, but it borrows ...".
- **`Send`**: on a multi-threaded runtime a task can be suspended on one thread and resumed on
  another, so everything stored in its state machine must be `Send`. That includes every local
  that is alive across an `.await`. An `Rc`, a `RefCell` borrow or a `std::sync::MutexGuard`
  held across an `.await` makes the whole future non-`Send`, with the error "future cannot be
  sent between threads safely", and a note pointing at the `.await` in question.

The fix for a guard is to end its scope before awaiting:

```rust,ignore
{
    let mut n = counter.lock().unwrap();
    *n += 1;
} // guard dropped here
something.await;
```

When a lock really must be held across an `.await`, use `tokio::sync::Mutex`, whose `lock()`
is itself async and whose guard is `Send`. It is slower, so prefer the std mutex for short
critical sections.

## See also

- [The tokio tutorial: Spawning](https://tokio.rs/tokio/tutorial/spawning)
- [`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html) and
  [`JoinHandle`](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html)
- [`tokio::runtime::Builder`](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html)
- [`#[tokio::main]`](https://docs.rs/tokio/latest/tokio/attr.main.html), which shows its
  expansion
