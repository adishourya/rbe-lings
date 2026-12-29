// GOAL
//   Practise a leaf future woken from another thread: shared state behind a mutex, storing the
//   waker from the latest poll, and `Waker::will_wake` to skip needless clones.
//
//   `Timer::new` starts a thread that sleeps, sets `done` and wakes the stored waker (if any).
//
// DO
//   1. Implement `Timer::poll`. Lock the shared state; if `done`, return `Ready`. Otherwise make
//      sure the stored waker is the one from THIS poll's context (replace it unless it `will_wake`
//      the same task) and return `Pending`. Do both under one lock.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS
//   "two timers took " and the time, which is a little over 10 ms and different on every run.
//
// `rbe` also runs the tests at the bottom of this file.

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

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
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

// What the timer thread and the future share. One mutex guards both fields, so "check `done`,
// then store the waker" can't interleave with "set `done`, then take the waker": a wake-up can
// never slip in between and get lost.
struct Shared {
    done: bool,
    waker: Option<Waker>,
}

struct Timer {
    shared: Arc<Mutex<Shared>>,
}

impl Timer {
    fn new(after: Duration) -> Timer {
        let shared = Arc::new(Mutex::new(Shared {
            done: false,
            waker: None,
        }));
        let for_thread = Arc::clone(&shared);
        thread::spawn(move || {
            thread::sleep(after);
            let mut state = for_thread.lock().unwrap();
            state.done = true;
            // Take the waker out and wake it. A real timer would drop the lock first, so the
            // woken task doesn't immediately block on it; here the critical section is tiny.
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        });
        Timer { shared }
    }
}

impl Future for Timer {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        todo!()
    }
}

fn main() {
    let start = Instant::now();
    block_on(async {
        Timer::new(Duration::from_millis(5)).await;
        Timer::new(Duration::from_millis(5)).await;
    });
    println!("two timers took {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CountingWaker(AtomicUsize);

    impl Wake for CountingWaker {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn completes_after_delay() {
        let start = Instant::now();
        block_on(Timer::new(Duration::from_millis(5)));
        assert!(start.elapsed() >= Duration::from_millis(5));
    }

    #[test]
    fn wakes_the_latest_waker() {
        let first = Arc::new(CountingWaker(AtomicUsize::new(0)));
        let second = Arc::new(CountingWaker(AtomicUsize::new(0)));
        let mut timer = Timer::new(Duration::from_millis(10));
        let w1 = Waker::from(Arc::clone(&first));
        let w2 = Waker::from(Arc::clone(&second));
        assert_eq!(
            Pin::new(&mut timer).poll(&mut Context::from_waker(&w1)),
            Poll::Pending
        );
        assert_eq!(
            Pin::new(&mut timer).poll(&mut Context::from_waker(&w2)),
            Poll::Pending
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        while second.0.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(first.0.load(Ordering::SeqCst), 0);
        assert_eq!(second.0.load(Ordering::SeqCst), 1);
        assert_eq!(
            Pin::new(&mut timer).poll(&mut Context::from_waker(&w2)),
            Poll::Ready(())
        );
    }
}
