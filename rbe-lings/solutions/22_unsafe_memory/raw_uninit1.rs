use std::mem::MaybeUninit;

// Owns the first `initialised` slots of `slots` until it's disarmed.
struct Guard<'a, T, const N: usize> {
    slots: &'a mut [MaybeUninit<T>; N],
    initialised: usize,
}

impl<T, const N: usize> Drop for Guard<'_, T, N> {
    fn drop(&mut self) {
        for slot in &mut self.slots[..self.initialised] {
            // SAFETY: `try_array` bumps `initialised` only after writing a slot, so the first
            // `initialised` slots hold valid `T`s, and the guard is their only owner.
            unsafe { slot.assume_init_drop() };
        }
    }
}

fn try_array<T, E, const N: usize>(mut f: impl FnMut(usize) -> Result<T, E>) -> Result<[T; N], E> {
    let mut slots: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];
    let mut guard = Guard {
        slots: &mut slots,
        initialised: 0,
    };
    for i in 0..N {
        // If `f` panics or we return `Err` here, `guard` is dropped and cleans up slots
        // `..i`. `?` is fine: an early return drops the guard like any other local.
        let value = f(i)?;
        guard.slots[i].write(value);
        guard.initialised += 1;
    }
    // Every slot is initialised: disarm the guard so it doesn't drop them.
    std::mem::forget(guard);
    // SAFETY: all N slots were written. `MaybeUninit<T>` has the same layout as `T`, so the
    // whole array can be read out as `[T; N]`; `slots` itself is never dropped (MaybeUninit
    // doesn't drop), so ownership moves to the returned array exactly once.
    Ok(slots.map(|slot| unsafe { slot.assume_init() }))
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
