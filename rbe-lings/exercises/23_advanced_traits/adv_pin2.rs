// GOAL
//   Practise using `Pin<&mut T>` APIs: `Pin::new` (only for `Unpin` types), `pin!` and `Box::pin`
//   for `!Unpin` ones, `get_mut` on an `Unpin` pin, and reborrowing a pin with `as_mut()` so it
//   can be used more than once.
//
//   `Step` is shaped like `Future::poll`: its method takes `self: Pin<&mut Self>`. `drive` keeps
//   calling `step` until it returns `Some`. None of this compiles yet.
//
// DO
//   1. `Counter` is `Unpin`, so its `step` can get a plain `&mut Counter` out of the pin. Write
//      it: count `left` down and return `Some(total_steps)` when it reaches 0.
//   2. `drive` uses `p` in a loop, but each call to `step` consumes the `Pin<&mut T>`. Reborrow it
//      on each iteration instead.
//   3. In `run_both`, `Pin::new` is rejected for `Sticky` (it's `!Unpin`). Pin it on the stack
//      with `pin!` instead; for the counter, keep `Pin::new`.
//   4. `run_boxed` must return `drive`'s result for a heap-pinned `Sticky`. Use `Box::pin`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   (4, 300) 300
//
// `rbe` also runs the tests at the bottom of this file.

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
        todo!()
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
        if let Some(v) = p.step() {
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
    let mut s = sticky();
    let b = drive(Pin::new(&mut s));
    (a, b)
}

fn run_boxed() -> u32 {
    todo!()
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
