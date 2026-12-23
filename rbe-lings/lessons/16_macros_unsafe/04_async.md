# Waiting for many things: `async`

A chat server with ten thousand people connected spends nearly all its time waiting. A thread for
each would work, but costs memory and switching. With `async`, a few threads look after all of
them: whoever has to wait steps aside.

```rust,ignore
use std::time::Duration;
use tokio::time::sleep;

async fn make_tea(name: &str) -> String {
    sleep(Duration::from_millis(100)).await; // others may go on meanwhile
    format!("tea for {name}")
}

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(make_tea("Ann"), make_tea("Ben"));
    println!("{a}, {b}"); // after 100 ms, not 200
}
```

- An `async fn` does **nothing** when you call it. It gives you a *future*: a plan of what to do.
- `.await` carries the plan out, and lets others go on while it waits.
- `tokio::join!` carries out several at the same time. `tokio::spawn(future)` starts one on its
  own, much like a thread.
- Something has to run it all. In Rust that isn't built in, it's a crate, and nearly everybody
  takes `tokio`. `#[tokio::main]` starts it.

**Threads or async?** For computing: threads. For waiting for very many things, such as network
connections: async. For a program that reads three files: neither.

> **Curious?** Why isn't the runner part of Rust? Because a server with 64 cores and a chip in a
> light switch need very different ones. The language only has `async` and `.await`, and the crates
> do the rest.

> **Footgun** Don't do anything slow between two `.await`s, and don't call `std::thread::sleep`:
> the whole thread stands still then, with everybody on it. And if you forget the `.await`, nothing
> happens at all. The compiler warns: `futures do nothing unless you .await`.

> **In Python** it looks nearly the same, with `asyncio.run(main())`. There it's always one thread.
> Tokio uses all cores.

> **In C** you'd write a loop around `epoll` and take every task apart into steps by hand, keeping
> its state in a struct. That's just what Rust's compiler makes out of an `async fn`.
