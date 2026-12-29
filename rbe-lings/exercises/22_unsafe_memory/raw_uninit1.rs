// GOAL
//   Practise initialising an array element by element with `MaybeUninit`, and staying correct when
//   producing an element fails (returns `Err`) or panics: drop exactly the elements that were
//   initialised, no more, no less.
//
//   `try_array(f)` calls `f(0)`, `f(1)`, ..., `f(N - 1)` and builds `[T; N]` from the results. If
//   some `f(i)` returns `Err(e)`, it returns `Err(e)` and must drop the `i` values it already
//   made. If `f(i)` panics, those `i` values must be dropped during unwinding too.
//
// DO
//   1. Fill in the loop and the final conversion in `try_array`.
//   2. Fill in `Drop for Guard`, which is what cleans up on `Err` AND on panic.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   Ok(["item0", "item1", "item2"])
//   Err("out of range integral type conversion attempted")
//
// `rbe` also runs the tests at the bottom of this file.

use std::mem::MaybeUninit;

// Owns the first `initialised` slots of `slots` until it's disarmed.
struct Guard<'a, T, const N: usize> {
    slots: &'a mut [MaybeUninit<T>; N],
    initialised: usize,
}

impl<T, const N: usize> Drop for Guard<'_, T, N> {
    fn drop(&mut self) {
        todo!()
    }
}

fn try_array<T, E, const N: usize>(mut f: impl FnMut(usize) -> Result<T, E>) -> Result<[T; N], E> {
    let mut slots: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];
    let mut guard = Guard {
        slots: &mut slots,
        initialised: 0,
    };
    for i in 0..N {
        todo!()
    }
    // Every slot is initialised: disarm the guard so it doesn't drop them.
    std::mem::forget(guard);
    todo!()
}

fn main() {
    let ok: Result<[String; 3], String> = try_array(|i| Ok(format!("item{i}")));
    let err: Result<[u8; 4], String> =
        try_array(|i| u8::try_from(i * 100).map_err(|e| e.to_string()));
    println!("{ok:?}\n{err:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::rc::Rc;

    #[test]
    fn builds() {
        let a: Result<[usize; 5], ()> = try_array(|i| Ok(i * i));
        assert_eq!(a, Ok([0, 1, 4, 9, 16]));
        let s: Result<[String; 2], ()> = try_array(|i| Ok(i.to_string()));
        assert_eq!(s.unwrap(), ["0", "1"]);
        let empty: Result<[String; 0], ()> = try_array(|_| unreachable!());
        assert!(empty.is_ok());
    }

    #[test]
    fn error_drops_the_made_ones() {
        let token = Rc::new(());
        let r: Result<[Rc<()>; 6], usize> = try_array(|i| {
            if i == 4 {
                Err(i)
            } else {
                Ok(Rc::clone(&token))
            }
        });
        assert_eq!(r.err(), Some(4));
        // 4 clones were made; all must be gone (a leak leaves the count above 1).
        assert_eq!(Rc::strong_count(&token), 1);
    }

    #[test]
    fn success_keeps_them_alive() {
        let token = Rc::new(());
        let r: Result<[Rc<()>; 3], ()> = try_array(|_| Ok(Rc::clone(&token)));
        assert_eq!(Rc::strong_count(&token), 4);
        drop(r);
        assert_eq!(Rc::strong_count(&token), 1);
    }

    #[test]
    fn panic_drops_the_made_ones() {
        let token = Rc::new(());
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _: Result<[Rc<()>; 5], ()> = try_array(|i| {
                if i == 2 {
                    panic!("expected panic: producing element 2 fails");
                }
                Ok(Rc::clone(&token))
            });
        }));
        assert!(result.is_err());
        assert_eq!(Rc::strong_count(&token), 1);
    }
}
