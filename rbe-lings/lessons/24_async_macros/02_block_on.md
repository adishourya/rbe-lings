# Writing block_on

The smallest useful executor is `block_on`: run one future to completion on the current
thread, and *sleep* while it is pending instead of spinning. Every async runtime has one at its
heart (`tokio::runtime::Runtime::block_on`, `futures::executor::block_on`, `pollster`), and it
fits in a dozen lines.

## What a waker is made of

A `Waker` is a type-erased handle: a data pointer plus a table of four functions (clone, wake,
wake-by-ref, drop). You can build that table by hand with `RawWaker` and `unsafe`, but std has
a safe shortcut: implement the `Wake` trait for your type, put it in an `Arc`, and convert.

```rust,ignore
pub trait Wake {
    fn wake(self: Arc<Self>);
    fn wake_by_ref(self: &Arc<Self>) { self.clone().wake(); }
}

impl<W: Wake + Send + Sync + 'static> From<Arc<W>> for Waker { /* ... */ }
```

The `Send + Sync` bound is there because a waker can be cloned and called from any thread: a
timer thread, an I/O driver, another task.

## Parking

What should waking do for `block_on`? The thread running `block_on` has nothing else to do
while the future is pending, so it should sleep, and `wake` should wake it up. std has exactly
that pair:

- `thread::park()` blocks the current thread until its *token* is available, then consumes it.
- `thread.unpark()` (on a `Thread` handle, from `thread::current()`) makes the token
  available, waking the thread if it is parked.

The token is what makes this race-free. If the future's helper calls `unpark` *before*
`block_on` gets to `park`, the token is already there and `park` returns immediately. A
wake-up can never be lost between "poll returned `Pending`" and "go to sleep". (`park` may
also return spuriously, for no reason. That is harmless: we poll again, and the future says
`Pending` again if nothing happened.)

## The whole executor

```rust
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(out) => return out,
            Poll::Pending => thread::park(),
        }
    }
}

fn main() {
    let answer = block_on(async { 6 * 7 });
    println!("{answer}");
}
```

## The other side: a future woken from elsewhere

Leaf futures (the ones that actually wait for something, as opposed to combinators) all follow
the same pattern: some *shared state* between the future and whoever completes it, with room
for a result and a waker.

```rust,ignore
struct Shared {
    done: bool,
    waker: Option<Waker>,
}

// In poll:
let mut state = shared.lock().unwrap();
if state.done {
    return Poll::Ready(());
}
state.waker = Some(cx.waker().clone());
Poll::Pending

// In the completing thread:
let mut state = shared.lock().unwrap();
state.done = true;
if let Some(w) = state.waker.take() {
    w.wake();
}
```

Two subtleties:

- **Check and store under the same lock.** If `poll` checked `done`, released the lock, and
  *then* stored the waker, the other thread could set `done` in between, find no waker, and
  nobody would ever wake the task.
- **Store the latest waker.** A future can be polled with a different waker each time: tasks
  move between executors, combinators wrap the context. Only the waker from the most recent
  poll is guaranteed to wake the right task. `Waker::will_wake(&other)` tells you cheaply
  whether two wakers wake the same task, so you can skip the clone when nothing changed.

## Traps

- **Calling `block_on` inside async code.** It parks the thread, and if that thread was the
  one that should run the future you are waiting for, nothing ever completes: a deadlock.
  Tokio detects this and panics with "Cannot start a runtime from within a runtime".
- **Waking while holding a lock the woken task needs.** Fine for tiny critical sections, but
  in general take the waker out, drop the lock, then wake.

## See also

- [`std::task::Wake`](https://doc.rust-lang.org/std/task/trait.Wake.html) (its docs contain a
  `block_on` very much like this one)
- [`std::thread::park`](https://doc.rust-lang.org/std/thread/fn.park.html) and the notes on the
  park token
- [`Waker::will_wake`](https://doc.rust-lang.org/std/task/struct.Waker.html#method.will_wake)
- [The Async Book](https://rust-lang.github.io/async-book/), which builds a timer future like
  this one
