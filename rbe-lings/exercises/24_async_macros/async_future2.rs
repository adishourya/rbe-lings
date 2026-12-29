// GOAL
//   Practise writing a future by hand as a state machine: a `Join2` combinator that polls two
//   futures, remembers which have finished and their outputs, and is ready once both are.
//
// DO
//   1. Implement `Join2::poll`. Start with `let this = self.get_mut();` (allowed because `Join2`
//      is `Unpin`). Poll each half that is still `Some` (wrap `&mut A` with `Pin::new`); when one
//      is ready, store its output and set the half to `None` so it is never polled again. Return
//      `Ready` with both outputs once both halves are done, otherwise `Pending`. Both halves
//      should make progress on the same poll: don't wait for `a` before polling `b`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   left and right after 2 polls
//
// `rbe` also runs the tests at the bottom of this file.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// Ready on the second poll; panics if polled again after that, like many real futures do.
struct YieldOnce<T> {
    value: Option<T>,
    yielded: bool,
}

fn yield_once<T>(value: T) -> YieldOnce<T> {
    YieldOnce {
        value: Some(value),
        yielded: false,
    }
}

impl<T: Unpin> Future for YieldOnce<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        if !self.yielded {
            self.yielded = true;
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        Poll::Ready(self.value.take().expect("YieldOnce polled after completion"))
    }
}

// Runs two futures concurrently and finishes when both have. A hand-written state machine: the
// state is "which halves are still running, and the outputs of those that have finished".
struct Join2<A: Future, B: Future> {
    a: Option<A>,
    b: Option<B>,
    a_out: Option<A::Output>,
    b_out: Option<B::Output>,
}

// We never hand out a pinned reference to the outputs, and `A`/`B` are themselves `Unpin` (see
// the `Future` impl), so moving a `Join2` around is fine. This lets `poll` use `get_mut`.
impl<A: Future, B: Future> Unpin for Join2<A, B> {}

fn join2<A: Future, B: Future>(a: A, b: B) -> Join2<A, B> {
    Join2 {
        a: Some(a),
        b: Some(b),
        a_out: None,
        b_out: None,
    }
}

impl<A: Future + Unpin, B: Future + Unpin> Future for Join2<A, B> {
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        todo!()
    }
}

fn busy_poll<F: Future>(fut: F) -> (F::Output, usize) {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = fut.as_mut().poll(&mut cx) {
            return (value, polls);
        }
    }
}

fn main() {
    let ((a, b), polls) = busy_poll(join2(yield_once("left"), yield_once("right")));
    println!("{a} and {b} after {polls} polls");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_outputs() {
        let ((a, b), polls) = busy_poll(join2(yield_once(1), yield_once('x')));
        assert_eq!((a, b), (1, 'x'));
        // Both halves make progress on the same poll, so this takes 2 polls, not 4.
        assert_eq!(polls, 2);
    }

    #[test]
    fn finished_half_is_not_polled_again() {
        // `std::future::ready` is done on its first poll; the other half needs two polls. If
        // `Join2` polled the ready half twice, it would panic.
        let inner = join2(yield_once(2), yield_once(3));
        let ((x, (y, z)), polls) = busy_poll(join2(std::future::ready(1), inner));
        assert_eq!((x, y, z), (1, 2, 3));
        assert_eq!(polls, 2);
        let ((p, q), _) = busy_poll(join2(yield_once(5), std::future::ready(6)));
        assert_eq!((p, q), (5, 6));
    }
}
