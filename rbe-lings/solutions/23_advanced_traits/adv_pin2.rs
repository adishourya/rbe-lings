use std::marker::PhantomPinned;
use std::pin::{Pin, pin};

trait Step {
    fn step(self: Pin<&mut Self>) -> Option<u32>;
}

struct Counter {
    left: u32,
    steps: u32,
}

impl Step for Counter {
    fn step(self: Pin<&mut Self>) -> Option<u32> {
        // `Counter: Unpin`, so pinning promises nothing and `get_mut` is safe.
        let this = self.get_mut();
        this.left = this.left.saturating_sub(1);
        this.steps += 1;
        (this.left == 0).then_some(this.steps)
    }
}

// Not Unpin: imagine it held a pointer into itself, like an async block's state machine.
struct Sticky {
    ticks: u32,
    _pin: PhantomPinned,
}

impl Step for Sticky {
    fn step(self: Pin<&mut Self>) -> Option<u32> {
        // SAFETY: we only bump a counter field; the value is never moved out.
        let this = unsafe { self.get_unchecked_mut() };
        this.ticks += 1;
        (this.ticks == 3).then_some(this.ticks * 100)
    }
}

fn drive<T: Step + ?Sized>(mut p: Pin<&mut T>) -> u32 {
    loop {
        // `as_mut` reborrows `Pin<&mut T>` for one call, like `&mut *r` does for `&mut T`.
        if let Some(v) = p.as_mut().step() {
            return v;
        }
    }
}

fn sticky() -> Sticky {
    Sticky {
        ticks: 0,
        _pin: PhantomPinned,
    }
}

fn run_both() -> (u32, u32) {
    let mut c = Counter { left: 4, steps: 0 };
    let a = drive(Pin::new(&mut c));
    // `pin!` moves the value into a place we can no longer name, so it can't be moved again.
    let b = drive(pin!(sticky()));
    (a, b)
}

fn run_boxed() -> u32 {
    let mut boxed: Pin<Box<Sticky>> = Box::pin(sticky());
    drive(boxed.as_mut())
}

fn main() {
    println!("{:?} {}", run_both(), run_boxed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both() {
        assert_eq!(run_both(), (4, 300));
        assert_eq!(run_boxed(), 300);
    }

    #[test]
    fn counter_via_dyn() {
        let mut c = Counter { left: 2, steps: 0 };
        // Pin the concrete (Unpin) type first, then coerce the pin to a trait object.
        let pinned: Pin<&mut Counter> = Pin::new(&mut c);
        let p: Pin<&mut dyn Step> = pinned;
        assert_eq!(drive(p), 2);
        assert_eq!(c.left, 0);
    }
}
