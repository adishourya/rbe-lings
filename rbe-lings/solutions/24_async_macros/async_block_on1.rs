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

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    // Overriding `wake_by_ref` saves an `Arc` clone each time a future calls
    // `cx.waker().wake_by_ref()`.
    fn wake_by_ref(self: &Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::Relaxed);
        self.thread.unpark();
    }
}

// Runs a future to completion on the current thread, sleeping while it is pending. Returns the
// output and how many times the future woke us.
fn block_on<F: Future>(fut: F) -> (F::Output, usize) {
    let mut fut = pin!(fut);
    let thread_waker = Arc::new(ThreadWaker {
        thread: thread::current(),
        wakes: AtomicUsize::new(0),
    });
    // `Waker: From<Arc<W>>` for every `W: Wake + Send + Sync`: std builds the vtable for us.
    let waker = Waker::from(Arc::clone(&thread_waker));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return (value, thread_waker.wakes.load(Ordering::Relaxed)),
            // `park` returns at once if `unpark` was already called since the last `park` (the
            // thread keeps a "token"), so a wake-up that races ahead of us is never lost. It may
            // also return spuriously; that's fine, we just poll again.
            Poll::Pending => thread::park(),
        }
    }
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
