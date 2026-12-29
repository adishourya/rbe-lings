// GOAL
//   Practise the `Future` trait by hand: `poll` returns `Poll::Pending` or `Poll::Ready`, a
//   pending future arranges a wake-up through `cx.waker()`, and something has to keep polling it.
//
// DO
//   1. Implement `poll` for `Countdown`. Every call counts as one poll. If `left` is 0 the future
//      is ready with the number of polls so far (this one included); otherwise decrease `left`,
//      wake the waker (so a real executor would poll again) and return `Pending`.
//   2. Write `busy_poll`: pin the future, build a `Context` from `Waker::noop()`, and poll in a
//      loop until it is ready.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Countdown(3) took 4 polls
//   async block gave 42
//
// `rbe` also runs the tests at the bottom of this file.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Countdown {
    left: u32,
    polls: u32,
}

impl Countdown {
    fn new(left: u32) -> Self {
        Countdown { left, polls: 0 }
    }
}

impl Future for Countdown {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        todo!()
    }
}

fn busy_poll<F: Future>(fut: F) -> F::Output {
    todo!()
}

fn main() {
    println!("Countdown(3) took {} polls", busy_poll(Countdown::new(3)));
    println!("async block gave {}", busy_poll(async { 40 + 2 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_by_hand() {
        let mut fut = Countdown::new(2);
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut fut).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut fut).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut fut).poll(&mut cx), Poll::Ready(3));
    }

    #[test]
    fn busy() {
        assert_eq!(busy_poll(Countdown::new(0)), 1);
        assert_eq!(busy_poll(Countdown::new(5)), 6);
        assert_eq!(busy_poll(async { 40 + 2 }), 42);
        let nested = async { busy_poll(Countdown::new(1)) + Countdown::new(2).await };
        assert_eq!(busy_poll(nested), 2 + 3);
    }
}
