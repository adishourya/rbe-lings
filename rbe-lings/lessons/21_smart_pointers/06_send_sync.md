# Send and Sync

Rust's promise of "no data races" rests on two marker traits. They have no methods; they're
facts about a type that the compiler checks wherever values cross threads.

- **`T: Send`**: it's safe to *move* a `T` to another thread (ownership changes hands).
- **`T: Sync`**: it's safe to *share* a `&T` between threads. Formally: `T: Sync` exactly when
  `&T: Send`.

`thread::spawn` requires its closure (and so everything the closure captures) to be `Send +
'static`. `Arc<T>` is `Send` and `Sync` only if `T: Send + Sync`. `Mutex<T>` is `Sync` if
`T: Send`. Those few bounds in std are what turn "you can't share this" into a compile error.

## Auto traits: inferred from the fields

You almost never implement `Send` or `Sync`. They are *auto traits*: a struct is `Send` if all
its fields are `Send`, and `Sync` if all its fields are `Sync`. So `struct Point { x: f64, y:
f64 }` is both, `Vec<String>` is both, and a struct holding an `Rc` is neither, automatically.

The exceptions are spelled out in std with `impl !Send` (a negative impl, std-only):

- **`Rc<T>` is neither `Send` nor `Sync`.** Its count is a plain integer. If two threads each
  held a clone and cloned at the same time, both could read count 1 and write 2: the count
  ends up wrong, and later the value is freed while still in use. `Arc` uses atomic increments
  instead, which is why it is `Send + Sync` (for `T: Send + Sync`).
- **`Cell<T>` and `RefCell<T>` are `Send` (if `T: Send`) but not `Sync`.** Moving a whole
  `RefCell` to another thread is fine: only that thread can touch it. *Sharing* one is not:
  its borrow flag is updated without synchronisation, so two threads could both see "not
  borrowed" and both get a `&mut`. `Mutex` and `RwLock` are the thread-safe versions.
- **Raw pointers `*const T` / `*mut T` are neither.** Not because they are dangerous in
  themselves, but as a lint: a type built on raw pointers has to opt in on purpose.
- **`MutexGuard<T>` is not `Send`.** Some OS lock APIs require the thread that locked to be the
  thread that unlocks.

## Checking at compile time

A helper with a bound turns "is this `Send`?" into a compile error you can read:

```rust
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    assert_send::<Vec<String>>();
    assert_sync::<Arc<Mutex<i32>>>();
    assert_send::<RefCell<i32>>();   // ok: moving it is fine
    // assert_sync::<RefCell<i32>>(); // error: `RefCell<i32>` cannot be shared between threads
    // assert_send::<std::rc::Rc<i32>>(); // error: `Rc<i32>` cannot be sent between threads
    println!("all good");
}
```

## Implementing them yourself: `unsafe impl`

When you build a type on raw pointers or `UnsafeCell`, the compiler conservatively decides it is
not `Send`/`Sync`. If you know better, you say so with an `unsafe impl`, and the `unsafe` means
*you* now guarantee the property:

```rust
// A handle to a buffer that this handle exclusively owns.
struct Buffer {
    ptr: *mut u8,
    len: usize,
}

// SAFETY: `Buffer` owns its allocation and nothing else points into it, so moving the
// handle to another thread moves sole access with it, just like `Vec<u8>`.
unsafe impl Send for Buffer {}

fn main() {
    let b = Buffer { ptr: std::ptr::null_mut(), len: 0 };
    // Compiles only because `Buffer: Send`: the whole struct moves into the thread.
    let h = std::thread::spawn(move || {
        let b = b;
        (b.ptr.is_null(), b.len)
    });
    println!("{:?}", h.join().unwrap());
}
```

`Sync` is the stronger claim: every `&self` method must be safe to call from several threads
*at once*. For a type with interior mutability that means the mutation must be synchronised
(atomics, a lock). If in doubt, implement only `Send`.

## Traps

- **"Doesn't implement `Send`" errors point at the spawn**, but the culprit is often deep inside
  a captured struct. Read the "required because it appears within the type ..." notes from the
  bottom up.
- **`Arc<RefCell<T>>` compiles but is useless across threads**: it isn't `Send`, because
  `RefCell` isn't `Sync`. The fix is `Arc<Mutex<T>>`, not an `unsafe impl`.
- **`PhantomData` affects the auto traits too**: `PhantomData<*const ()>` is a common way to make a
  type `!Send + !Sync` on purpose (chapter 18 has more on `PhantomData`).

## See also

- [`Send`](https://doc.rust-lang.org/std/marker/trait.Send.html) and
  [`Sync`](https://doc.rust-lang.org/std/marker/trait.Sync.html)
- The Rustonomicon: [Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
- The Book: [Extensible concurrency with `Send` and `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
- The Reference: [Auto traits](https://doc.rust-lang.org/reference/special-types-and-traits.html#auto-traits)
