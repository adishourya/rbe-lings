# What async/await desugars to

Writing `poll` by hand is tedious and error-prone, so Rust writes it for you. An `async fn` or
an `async { ... }` block is compiled into an anonymous type that implements `Future`, and each
`.await` inside it becomes a point where that future can return `Pending` and later resume.

## `async fn` is a function that returns a future

```rust,ignore
async fn fetch_sum(x: u32, y: u32) -> u32 {
    let a = get(x).await;
    let b = get(y).await;
    a + b
}

// means, roughly:
fn fetch_sum(x: u32, y: u32) -> impl Future<Output = u32> {
    async move {
        let a = get(x).await;
        let b = get(y).await;
        a + b
    }
}
```

So **calling an async fn runs none of its body**. It captures the arguments into a future and
returns it. The body only runs when something polls that future, and a future that is dropped
unpolled never runs at all. Futures are *lazy*; that is the biggest difference from promises
in JavaScript or tasks in C#, which start running when created.

(If an async fn borrows its arguments, the returned future borrows them too: its type is
`impl Future + 'a`. That is why you cannot spawn a future that borrows a local; more on that
with tokio.)

## The state machine

The compiler turns the body into an enum with one variant per suspension point. Each variant
stores exactly the variables that are still alive at that point, plus the inner future being
awaited. For `fetch_sum` that is roughly:

```rust,ignore
enum FetchSum {
    Start { x: u32, y: u32 },
    WaitA { fut: Get, y: u32 },      // `x` is gone, `y` still needed
    WaitB { a: u32, fut: Get },      // `a` is now a local that lives across an await
    Done,
}
```

and `poll` is a loop over a `match`. Each arm runs the code between two `.await`s:

```rust,ignore
loop {
    match self {
        Start { x, y } => *self = WaitA { fut: get(x), y },
        WaitA { fut, y } => match fut.poll(cx) {
            Poll::Ready(a) => *self = WaitB { a, fut: get(y) },
            Poll::Pending => return Poll::Pending,
        },
        WaitB { a, fut } => match fut.poll(cx) {
            Poll::Ready(b) => { *self = Done; return Poll::Ready(a + b); }
            Poll::Pending => return Poll::Pending,
        },
        Done => panic!("`async fn` resumed after completion"),
    }
}
```

That is really all `.await` is: "poll this inner future with my context; if it is pending,
save my state and return `Pending` myself; if it is ready, continue with its value". Notice:

- A `Pending` deep inside propagates all the way up. The outermost future (the *task*)
  returns `Pending` to the executor, and the whole chain resumes from where it stopped on the
  next poll. There is no stack to save: the enum *is* the saved stack.
- An inner future that is ready immediately costs no extra poll; execution falls through to
  the next state.
- The size of the future is the size of its biggest variant. Big local arrays held across an
  `.await` make the future big.
- Because a variant can hold both a local and a reference to that local (for example
  `let v = vec![..]; let r = &v; something.await; use(r);`), the generated future can be
  *self-referential*. That is why `poll` takes `Pin<&mut Self>`: moving the future would leave
  `r` pointing at the old location. Compiler-generated futures are `!Unpin` for this reason.

## Async blocks and closures

`async { ... }` makes a future in place. Like a closure, it borrows the variables it uses
unless you write `async move { ... }`, which moves them in. `async move` is what you need
whenever the future must outlive the current scope (spawning, returning it).

`?` and `return` inside an async block leave the *block*, not the enclosing function: the
block's output type is whatever its returns produce.

## Seeing the order

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn greet(name: &str) -> usize {
    println!("hello, {name}");
    name.len()
}

fn main() {
    let fut = async {
        println!("block starts");
        greet("ferris").await + greet("crab").await
    };
    println!("built, nothing printed yet");
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    if let Poll::Ready(n) = fut.as_mut().poll(&mut cx) {
        println!("ready on the first poll: {n}");
    }
}
```

`greet` never waits, so the whole block completes in one poll. Insert a future that returns
`Pending` once and you need one more poll per such `.await`, which is what the first exercise
asks you to predict.

## Traps

- **Forgetting `.await`.** `do_something();` on an async fn builds a future and drops it;
  nothing happens. The compiler warns ("unused implementer of `Future` that must be used"):
  take that warning seriously.
- **Locks across `.await`.** A `MutexGuard` held across an `.await` is stored in the state
  machine and stays locked while the task is suspended, maybe for a long time.

## See also

- [The Reference: `async` blocks](https://doc.rust-lang.org/reference/expressions/block-expr.html#async-blocks)
  and [`await` expressions](https://doc.rust-lang.org/reference/expressions/await-expr.html)
- [The Book: Futures and the async syntax](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html)
- [The Async Book](https://rust-lang.github.io/async-book/)
- [`std::pin`](https://doc.rust-lang.org/std/pin/index.html), on why self-referential futures
  must not move
