use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// A future that needs `left` extra polls before it is ready. It is the smallest honest
// "not done yet" future: every `Pending` comes with a wake-up, so an executor knows to try again.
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

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        // `Countdown` is `Unpin` (it only holds integers), so `Pin<&mut Self>` derefs mutably.
        self.polls += 1;
        if self.left == 0 {
            Poll::Ready(self.polls)
        } else {
            self.left -= 1;
            // Returning `Pending` without arranging a wake-up would leave a real executor waiting
            // forever. We are ready to make progress right away, so we wake ourselves.
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

// The dumbest executor there is: poll in a loop until the future is ready. It ignores wake-ups
// (the waker does nothing), so it burns CPU, but it shows what `.await` boils down to.
fn busy_poll<F: Future>(fut: F) -> F::Output {
    // `poll` takes `Pin<&mut F>`; `pin!` pins the future on this stack frame.
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = fut.as_mut().poll(&mut cx) {
            return value;
        }
    }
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
