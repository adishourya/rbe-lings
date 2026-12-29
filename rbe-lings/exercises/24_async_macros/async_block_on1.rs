// GOAL
//   Practise a real `block_on` executor: a waker built from the `Wake` trait that unparks the
//   blocked thread, and a poll loop that sleeps with `thread::park` while the future is pending.
//
//   `Delay` is a future that completes on a helper thread and wakes whoever polled it.
//
// DO
//   1. Implement `Wake` for `ThreadWaker`: count the wake-up in `wakes` and unpark `thread`.
//      (`wake` is required; overriding `wake_by_ref` too saves an `Arc` clone.)
//   2. Write `block_on`: pin the future, make a `ThreadWaker` for the current thread (keep an
//      `Arc` to it so you can read `wakes` at the end), and turn it into a `Waker` with
//      `Waker::from`. Then poll: on `Pending` park the thread, on `Ready` return the output and
//      the wake count.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   42 after 1 wake-up(s)
//
// `rbe` also runs the tests at the bottom of this file.

use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

// Waking means "unpark the thread that is running `block_on`".
struct ThreadWaker {
    thread: Thread,
    wakes: AtomicUsize,
}

// TODO (1): implement `Wake` for `ThreadWaker`: count the wake-up in `wakes` and unpark
// `thread`. (`wake` is required; overriding `wake_by_ref` too saves an `Arc` clone.)

// Runs a future to completion on the current thread, sleeping while it is pending. Returns the
// output and how many times the future woke us.
fn block_on<F: Future>(fut: F) -> (F::Output, usize) {
    todo!()
}

// A future that completes after `delay`, woken from a helper thread: the kind of future
// `block_on` has to sleep on rather than spin.
struct Delay {
    delay: Duration,
    state: Option<Arc<(AtomicBool, Mutex<Option<Waker>>)>>,
}

fn delay(delay: Duration) -> Delay {
    Delay { delay, state: None }
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let delay = self.delay;
        let state = self.state.get_or_insert_with(|| {
            let state = Arc::new((AtomicBool::new(false), Mutex::new(None::<Waker>)));
            let shared = Arc::clone(&state);
            thread::spawn(move || {
                thread::sleep(delay);
                shared.0.store(true, Ordering::Release);
                if let Some(waker) = shared.1.lock().unwrap().take() {
                    waker.wake();
                }
            });
            state
        });
        let mut slot = state.1.lock().unwrap();
        if state.0.load(Ordering::Acquire) {
            Poll::Ready(())
        } else {
            *slot = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

fn main() {
    let (answer, wakes) = block_on(async {
        delay(Duration::from_millis(5)).await;
        42
    });
    println!("{answer} after {wakes} wake-up(s)");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn ready_future() {
        assert_eq!(block_on(async { 1 + 1 }), (2, 0));
    }

    #[test]
    fn sleeps_until_woken() {
        let start = Instant::now();
        let (out, wakes) = block_on(async {
            delay(Duration::from_millis(5)).await;
            delay(Duration::from_millis(5)).await;
            "done"
        });
        assert_eq!(out, "done");
        assert_eq!(wakes, 2);
        assert!(start.elapsed() >= Duration::from_millis(10));
    }
}
