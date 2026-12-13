# The Future trait by hand

Threads let you wait for many things at once, but each thread costs a stack and a kernel
schedule. *Async* Rust gets the same effect with far less: a computation that has to wait is
turned into a value, a *future*, that can be put aside and resumed later. One thread can
juggle thousands of them.

Before touching `async`/`await`, it pays to see what a future really is, because the syntax
hides it completely. Everything in this chapter is built on one small trait from `std::future`:

```rust,ignore
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

## Polling

A future does nothing by itself. Somebody (an *executor*) calls `poll`, and the future runs as
far as it can without waiting:

- If it finished, it returns `Poll::Ready(output)`. It must not be polled again after that.
- If it would have to wait (for a socket, a timer, a message), it returns `Poll::Pending`.

So far this is just a pull-based state machine. The interesting part is the `Context`.

## The waker contract

Polling a pending future again and again would work, but it would burn a CPU doing nothing
(the first exercise does exactly that, on purpose). Instead the executor stops polling a
pending future until the future asks to be polled again. The `Context` carries a `Waker` for
that: `cx.waker()`.

The contract is:

> A future that returns `Pending` must make sure that `wake()` is called on the waker it was
> given, once it can make progress.

Usually it hands a clone of the waker to whatever it is waiting on: the timer wheel, the OS
event loop, the other end of a channel. When the event happens, that code calls
`waker.wake()`, and the executor schedules the future to be polled again.

Get this wrong in one direction (wake too often) and you only waste time. Get it wrong in the
other (return `Pending` without arranging a wake-up) and the future is never polled again: it
hangs silently, with no error anywhere. This is the most common bug in hand-written futures.

## A hand-written future

Here is a future that needs a few polls before it is ready. Because it can make progress right
away, it wakes itself before returning `Pending`:

```rust
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.0 == 0 {
            return Poll::Ready("liftoff");
        }
        self.0 -= 1;
        cx.waker().wake_by_ref(); // "poll me again"
        Poll::Pending
    }
}

fn main() {
    let mut fut = pin!(Countdown(2));
    // A waker that does nothing: fine here, because we poll in a loop anyway.
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(msg) = fut.as_mut().poll(&mut cx) {
            println!("{msg} after {polls} polls");
            break;
        }
    }
}
```

A few details worth noticing:

- `poll` takes `self: Pin<&mut Self>`, not `&mut self`. A future may hold references into
  itself (the next lessons show why), so once polled it must not move. `Pin` promises that.
  For a future like `Countdown` that holds only plain data, `Pin` gets out of the way: the type
  is `Unpin`, so `Pin<&mut Self>` derefs to `&mut Self` and `self.0 -= 1` just works.
- `pin!(value)` pins a value on the stack, giving a `Pin<&mut T>`. `Box::pin(value)` pins it on
  the heap, giving `Pin<Box<T>>`. `fut.as_mut()` reborrows a `Pin<&mut T>` so it can be used
  more than once.
- `Waker::noop()` (stable since Rust 1.85) is a waker whose `wake` does nothing. It is handy in
  tests and busy loops; a real executor uses a real waker (next lesson).

## Futures made of futures

Bigger futures are built by holding smaller ones and polling them from their own `poll`. A
`join` combinator holds two futures and finishes when both have; a `select` holds two and
finishes when either has. Two rules make such combinators correct:

1. Pass the *same* `cx` down to the inner futures. They then register the waker of the task
   that is really running, so waking any of them wakes the whole combination.
2. Never poll an inner future again once it returned `Ready`: remember that it finished (for
   example by replacing it with `None`) and keep its output.

To poll an inner future you need a `Pin<&mut Inner>`. When the inner type is `Unpin` you can
make one from a plain `&mut` with `Pin::new(&mut inner)`. When it is not, you need *pin
projection* (the `pin-project` crate, or `unsafe`): one of the reasons people rarely write
combinators by hand, and why `async` blocks exist.

## Traps

- **Forgetting the wake-up.** Covered above, but worth saying twice: `Pending` with no
  arranged wake-up means "never".
- **Polling after `Ready`.** Most futures panic, some return garbage. Futures produced by
  `async` panic with "`async fn` resumed after completion".
- **Blocking inside `poll`.** `poll` should return quickly. Sleeping or doing blocking I/O in
  it stalls everything else the executor runs on that thread.

## See also

- [`std::future::Future`](https://doc.rust-lang.org/std/future/trait.Future.html) and
  [`std::task::Poll`](https://doc.rust-lang.org/std/task/enum.Poll.html)
- [`std::task::Context`](https://doc.rust-lang.org/std/task/struct.Context.html) and
  [`Waker`](https://doc.rust-lang.org/std/task/struct.Waker.html)
- [`std::pin`](https://doc.rust-lang.org/std/pin/index.html): the module docs explain pinning
  in depth
- [The Async Book](https://rust-lang.github.io/async-book/)
