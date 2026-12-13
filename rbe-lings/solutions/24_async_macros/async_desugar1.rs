use std::cell::RefCell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(msg: impl Into<String>) {
    LOG.with(|l| l.borrow_mut().push(msg.into()));
}

fn take_log() -> Vec<String> {
    LOG.with(|l| l.take())
}

// Pending once, then ready: one suspension point.
struct YieldNow(bool);

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

async fn step(name: &str) -> usize {
    log(format!("{name}: start"));
    YieldNow(false).await;
    log(format!("{name}: end"));
    name.len()
}

// Polls once at a time, logging each poll, so the log shows where the future suspended.
fn run<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut n = 0;
    loop {
        n += 1;
        log(format!("poll {n}"));
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn scenario() -> usize {
    // Calling an async fn runs none of its body: it only builds the state machine.
    let unused = step("ghost");
    drop(unused);
    let fut = async {
        log("outer: start");
        let a = step("a").await;
        let b = step("bb").await;
        a + b
    };
    log("built");
    run(fut)
}

fn main() {
    let total = scenario();
    for line in take_log() {
        println!("{line}");
    }
    println!("total = {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predict_the_log() {
        assert_eq!(scenario(), 3);
        // "ghost" never appears: its future was dropped without ever being polled. Each
        // `YieldNow` suspends the whole chain of awaits, so every suspension costs one poll.
        let expected = [
            "built",
            "poll 1",
            "outer: start",
            "a: start",
            "poll 2",
            "a: end",
            "bb: start",
            "poll 3",
            "bb: end",
        ];
        assert_eq!(take_log(), expected);
    }
}
