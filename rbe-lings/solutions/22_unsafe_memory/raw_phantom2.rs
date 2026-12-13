use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyBox<T> {
    // `NonNull<T>` is covariant in `T` (`*mut T` is invariant), so `MyBox<&'static str>` can
    // be used as a `MyBox<&'a str>`, as with `Box`. That's sound here because `MyBox` never
    // lets anyone write a shorter-lived `T` into a place typed with the longer one: it
    // hands out `&T`, and owning a value can't be abused the way `&mut` could.
    ptr: NonNull<T>,
    // "Dropping a `MyBox<T>` may drop a `T`": what drop check needs to know, and what makes
    // `MyBox<T>` `Send`/`Sync` only if `T` is (`NonNull` alone would make it neither).
    _owns: PhantomData<T>,
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox {
            ptr: NonNull::from(Box::leak(Box::new(value))),
            _owns: PhantomData,
        }
    }

    fn get(&self) -> &T {
        // SAFETY: `ptr` came from a leaked `Box` and is owned by `self` until drop.
        unsafe { self.ptr.as_ref() }
    }

    fn into_inner(self) -> T {
        // Don't run our `Drop` (it would drop the value we're about to return).
        let this = std::mem::ManuallyDrop::new(self);
        // SAFETY: `ptr` came from a leaked `Box<T>` that we own and never use again, since
        // `Drop` won't run. Rebuilding the `Box` and moving out of it frees the allocation and
        // hands the value to the caller, without dropping it.
        let boxed = unsafe { Box::from_raw(this.ptr.as_ptr()) };
        *boxed
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // SAFETY: `ptr` came from a leaked `Box` and is freed only here.
        drop(unsafe { Box::from_raw(self.ptr.as_ptr()) });
    }
}

// Both boxes must have the same type, so a `MyBox<&'static str>` must shrink to the shorter
// lifetime: that's covariance.
fn pick<'a>(a: MyBox<&'a str>, b: MyBox<&'a str>, first: bool) -> &'a str {
    if first { a.get() } else { b.get() }
}

fn main() {
    let local = String::from("local");
    let s = MyBox::new("static");
    println!("{}", pick(s, MyBox::new(&local), true));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn covariant() {
        let local = String::from("short-lived");
        let forever: MyBox<&'static str> = MyBox::new("forever");
        let short = MyBox::new(local.as_str());
        assert_eq!(pick(forever, short, false), "short-lived");
    }

    #[test]
    fn drops_once() {
        let token = Rc::new(());
        let b = MyBox::new(Rc::clone(&token));
        assert_eq!(Rc::strong_count(b.get()), 2);
        drop(b);
        assert_eq!(Rc::strong_count(&token), 1);
    }

    #[test]
    fn into_inner_moves_out() {
        let token = Rc::new(());
        let b = MyBox::new(Rc::clone(&token));
        let inner = b.into_inner();
        // Not dropped by `into_inner`, and not dropped twice later.
        assert_eq!(Rc::strong_count(&token), 2);
        drop(inner);
        assert_eq!(Rc::strong_count(&token), 1);
        assert_eq!(MyBox::new(String::from("x")).into_inner(), "x");
    }
}
