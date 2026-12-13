# Tokio: join!, select!, channels and blocking

Spawning is one way to do several things at once. Often you don't need a new task at all: you
just want one task to wait on several futures. This lesson covers the tools for that, the
channels tasks use to talk to each other, and the one rule that holds it all together: don't
block.

## `join!`: wait for all

```rust,ignore
let (user, posts) = tokio::join!(fetch_user(id), fetch_posts(id));
```

`join!` polls all its futures inside the current task, each time the task is woken, until all
are done, and returns their outputs as a tuple. Because nothing is spawned, the futures don't
need to be `'static` or `Send`: they may borrow locals. This is *concurrency without
parallelism*: everything runs on whichever thread runs the task.

Compare `let a = f().await; let b = g().await;`, which only starts `g` after `f` finished. If
`f` waits on something only `g` provides, that version deadlocks and the `join!` version works.

`tokio::try_join!` is the same for futures returning `Result`: it stops at the first `Err`.

## `select!`: wait for the first

```rust,ignore
tokio::select! {
    msg = rx.recv() => println!("got {msg:?}"),
    _ = tokio::time::sleep(Duration::from_secs(1)) => println!("timed out"),
}
```

`select!` polls all branches and runs the handler of the first one that completes. The other
futures are **dropped**. Dropping a future is how async Rust cancels work: it simply never gets
polled again, and its destructors run. Two consequences:

- Cancellation can happen at any `.await`. A future that, say, read half a message from a
  socket and is then dropped loses that half. Futures that are safe to drop at any `.await`
  are called *cancel safe*; tokio's docs say for each method whether it is.
- RAII still works: guards held by the dropped future are released, which is what lets you
  clean up after a timeout.

`tokio::time::timeout(dur, fut)` is the common case packaged: `Ok(output)` or `Err(Elapsed)`.

## Channels

Tasks share data the way threads do: through `Arc<Mutex<..>>`, or by sending messages.
`tokio::sync` has async channels that suspend the task instead of blocking the thread:

- `mpsc::channel(capacity)`: many senders, one receiver, **bounded**. `tx.send(v).await` waits
  when the buffer is full. That back-pressure stops a fast producer from eating all memory.
  `rx.recv().await` returns `None` once every `Sender` is dropped, so remember to drop your own
  copy after handing clones to the producers.
- `oneshot::channel()`: exactly one value, typically a reply.
- `broadcast` (every receiver sees every value) and `watch` (receivers see the latest value).

A common pattern built from them is the **actor**: one task owns some state and loops over an
`mpsc::Receiver` of commands; requests that need an answer carry a `oneshot::Sender`:

```rust,ignore
enum Command {
    Add(u64),
    Get(oneshot::Sender<u64>),
}

tokio::spawn(async move {
    let mut total = 0;
    while let Some(cmd) = rx.recv().await {
        match cmd {
            Command::Add(n) => total += n,
            Command::Get(reply) => { let _ = reply.send(total); }
        }
    }
});
```

No locks anywhere: only the actor touches `total`.

## Don't block the runtime

A runtime has a few worker threads, each running many tasks cooperatively. A task that blocks
the thread (a `std::thread::sleep`, a blocking file read, a long computation, `std::sync`
channel `recv`) stops every other task on that worker until it returns. On a current-thread
runtime it stops *everything*: timers don't fire, other tasks don't run.

So, inside async code:

- Wait with async APIs: `tokio::time::sleep`, `tokio::sync` channels, `tokio::fs`.
- Move blocking or CPU-heavy work to the blocking pool with
  `tokio::task::spawn_blocking(move || work())`, which runs the closure on a separate pool of
  threads meant for blocking, and returns a `JoinHandle` you can `.await`.
- Short, non-blocking computations are fine inline. A rule of thumb from the tokio docs: no
  more than 10 to 100 microseconds between `.await`s.

```rust,ignore
let digest = tokio::task::spawn_blocking(move || sha256(&big_buffer)).await?;
```

## See also

- [The tokio tutorial: Select](https://tokio.rs/tokio/tutorial/select) and
  [Channels](https://tokio.rs/tokio/tutorial/channels)
- [`tokio::join!`](https://docs.rs/tokio/latest/tokio/macro.join.html) and
  [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) (with notes on
  cancel safety)
- [`tokio::task::spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html)
- [Async: What is blocking?](https://ryhl.io/blog/async-what-is-blocking/), by a tokio
  maintainer
