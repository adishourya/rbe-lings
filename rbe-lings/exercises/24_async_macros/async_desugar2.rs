// GOAL
//   Practise desugaring an `async fn` into the state machine the compiler builds: an enum with one
//   variant per suspension point, holding the locals live across that `.await`.
//
//   Tip: `loop { match &mut *self { ... } }`, replacing `*self` with the next state.
//
// DO
//   1. Implement `FetchSum::poll` so it behaves exactly like `fetch_sum`: same result, same number
//      of polls (a ready inner future moves on to the next state within the same poll; a pending
//      one returns `Pending`), and polling after `Done` panics with "`async fn` resumed after
//      completion", like the compiler's version.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   compiler: (5, 3)
//   by hand:  (5, 3)
//
// `rbe` also runs the tests at the bottom of this file.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// Pending once, then ready with its value.
struct YieldOnce {
    value: u32,
    yielded: bool,
}

fn yield_once(value: u32) -> YieldOnce {
    YieldOnce {
        value,
        yielded: false,
    }
}

impl Future for YieldOnce {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.yielded {
            return Poll::Ready(self.value);
        }
        self.yielded = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

// The async fn we desugar by hand.
async fn fetch_sum(x: u32, y: u32) -> u32 {
    let a = yield_once(x).await;
    let b = yield_once(y).await;
    a + b
}

// One variant per place the function can be suspended, holding exactly the locals that are
// still alive at that point. This is what the compiler generates for `fetch_sum`.
enum FetchSum {
    Start { x: u32, y: u32 },
    WaitA { fut: YieldOnce, y: u32 },
    WaitB { a: u32, fut: YieldOnce },
    Done,
}

impl Future for FetchSum {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        todo!()
    }
}

fn fetch_sum_by_hand(x: u32, y: u32) -> FetchSum {
    FetchSum::Start { x, y }
}

fn count_polls<F: Future>(fut: F) -> (F::Output, usize) {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return (v, polls);
        }
    }
}

fn main() {
    println!("compiler: {:?}", count_polls(fetch_sum(2, 3)));
    println!("by hand:  {:?}", count_polls(fetch_sum_by_hand(2, 3)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_as_the_compiler() {
        assert_eq!(count_polls(fetch_sum(2, 3)), (5, 3));
        assert_eq!(count_polls(fetch_sum_by_hand(2, 3)), (5, 3));
        assert_eq!(count_polls(fetch_sum_by_hand(40, 2)), (42, 3));
    }

    #[test]
    #[should_panic(expected = "resumed after completion")]
    fn polled_after_done() {
        let mut fut = fetch_sum_by_hand(1, 1);
        let mut cx = Context::from_waker(Waker::noop());
        while Pin::new(&mut fut).poll(&mut cx).is_pending() {}
        let _ = Pin::new(&mut fut).poll(&mut cx);
    }
}
