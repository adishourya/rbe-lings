# Interior mutability: Cell and RefCell

The borrow rules say: many `&T` *or* one `&mut T`. Usually that's what you want, but sometimes
a value has to change while only shared references to it exist: a cache filled in by a `&self`
method, a counter of how often something was called, a node in a graph that several owners
share through `Rc`. *Interior mutability* is how Rust allows that without giving up safety.

Everything in this area is built on one primitive, `UnsafeCell<T>`: the only legal way to get a
`*mut T` out of a `&UnsafeCell<T>`. Writing through a pointer derived from a plain `&T` is always
undefined behaviour. The safe wrappers below each add a rule that makes the mutation sound.

## `Cell<T>`: move values in and out, never borrow

`Cell<T>` never hands out a reference to its contents. You `get` a copy (for `T: Copy`),
`set` a new value, `replace` or `take` the old one. Since nobody can hold a `&T` into the cell,
overwriting it can never invalidate anything.

```rust
use std::cell::Cell;

struct Button {
    label: String,
    clicks: Cell<u32>,
}

impl Button {
    // `&self`, yet it can count.
    fn click(&self) {
        self.clicks.set(self.clicks.get() + 1);
    }
}

fn main() {
    let b = Button { label: "OK".into(), clicks: Cell::new(0) };
    b.click();
    b.click();
    println!("{} clicked {} times", b.label, b.clicks.get());
}
```

`Cell` costs nothing at runtime: it's the same size as `T` and `get`/`set` are plain loads and
stores. Use it for small `Copy` values (counters, flags, ids). For non-`Copy` types `take`
(needs `T: Default`) and `replace` still work.

## `RefCell<T>`: borrow checking at runtime

`RefCell<T>` *does* hand out references, so it has to enforce the borrow rules itself. It keeps a
counter: `borrow()` returns a `Ref<T>` guard and counts one more reader, `borrow_mut()` returns a
`RefMut<T>` guard and marks "one writer". The guards `Deref` to `T`, and dropping a guard gives
the borrow back. Break the rules and you get a **panic** instead of a compile error:

```rust
use std::cell::RefCell;

fn main() {
    let log = RefCell::new(vec![1, 2]);
    {
        let r1 = log.borrow();
        let r2 = log.borrow();          // fine: two readers
        println!("{} {}", r1.len(), r2.len());
        // log.borrow_mut();            // would panic: already borrowed
        println!("{}", log.try_borrow_mut().is_err()); // true, no panic
    }                                   // r1, r2 dropped here
    log.borrow_mut().push(3);           // fine now
    println!("{:?}", log.borrow());
}
```

`try_borrow` and `try_borrow_mut` return a `Result` instead of panicking, for the rare code that
can't know whether a borrow is active.

## Traps

- **Guards live until the end of the *statement* (or the block).** This panics:

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let v = RefCell::new(vec![1]);
    for x in v.borrow().iter() {      // `Ref` alive for the whole loop
        if *x == 1 {
            v.borrow_mut().push(2);  // BorrowMutError: panic
        }
    }
}
```

Copy out what you need, then drop the `Ref` (`let n = v.borrow().len();`) before mutating.

- **`if let` / `match` on a borrow** keeps the guard for the whole `if let` body: same trap.
- **Re-entrancy.** A method that holds `borrow_mut()` and calls a callback, which calls back into
  the same object, panics. Keep `RefMut`s short and never hold one across a call into unknown
  code.
- **Neither is `Sync`.** You can't share a `&Cell<T>` or `&RefCell<T>` across threads; the
  threaded equivalents are atomics and `Mutex`/`RwLock` (later in this chapter).
- **`Rc<RefCell<T>>` everywhere** is a design smell: it trades compile-time errors for runtime
  panics. Reach for it when ownership really is shared and dynamic (graphs, observers), not to
  silence the borrow checker.

## See also

- [`std::cell`](https://doc.rust-lang.org/std/cell/index.html): the module docs explain when to
  use which cell
- [`Cell`](https://doc.rust-lang.org/std/cell/struct.Cell.html),
  [`RefCell`](https://doc.rust-lang.org/std/cell/struct.RefCell.html),
  [`UnsafeCell`](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html)
- The Book: [`RefCell<T>` and the interior mutability pattern](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- The Reference: [Interior mutability](https://doc.rust-lang.org/reference/interior-mutability.html)
