# `Pin`, `Unpin` and self-referential structs

Every value in Rust can be **moved**: assigned to another variable, passed by value, pushed into
a `Vec` that later reallocates, swapped with `mem::swap`. A move is a plain `memcpy` to a new
address, and the old bytes are forgotten. That's fine for almost every type, because almost no
type cares where it lives.

A **self-referential** type does care: it holds a pointer into itself.

```rust,ignore
struct Parser {
    buf: [u8; 64],
    cursor: *const u8,   // points somewhere inside `self.buf`
}
```

Move a `Parser` and `buf` goes to the new address while `cursor` still points at the old one:
a dangling pointer. Safe Rust can't even build this with references (`&'a [u8]` borrowing a
sibling field doesn't type-check), which is why you'll see raw pointers here. But the compiler
itself generates such types: an `async fn` that holds a reference across an `.await` becomes a
state machine storing both the data and a reference to it (chapter 20). So Rust needs a way to
say "this value will never move again". That's `Pin`.

## `Pin<P>`

`Pin<P>` wraps a *pointer* `P` (`&mut T`, `Box<T>`, ...) and promises: **the `T` it points to
will not be moved again until it is dropped**. It enforces this by not handing out `&mut T`:
with a `&mut T` you could `mem::swap` or `mem::replace` the value out of place.

- `Pin<&mut T>` gives you `&T` freely (`Deref`), but `&mut T` only through
  `Pin::get_mut`, which requires `T: Unpin`, or the `unsafe` `get_unchecked_mut`.
- Methods can take `self: Pin<&mut Self>`, which is exactly what `Future::poll` does.

## `Unpin`: most types don't care

`Unpin` is an **auto trait** (see the next lesson): a type is `Unpin` unless it contains
something that isn't. `i32`, `String`, `Vec<T>`, `Box<T>`: all `Unpin`. For an `Unpin` type,
pinning means nothing: `Pin::new(&mut x)` is safe, and `Pin<&mut T>` derefs mutably like a
plain `&mut T`.

To opt *out*, add a `std::marker::PhantomPinned` field. Futures produced by `async` blocks are
`!Unpin` automatically, because they might be self-referential.

## Ways to pin something

```rust
use std::marker::PhantomPinned;
use std::pin::{Pin, pin};

struct Unmovable {
    data: String,
    _pin: PhantomPinned,
}

fn peek(x: Pin<&mut Unmovable>) -> usize {
    x.data.len() // reading through Deref is always fine
}

fn main() {
    // On the heap: the Box owns the value, and the value never leaves that allocation.
    let mut a: Pin<Box<Unmovable>> = Box::pin(Unmovable { data: "heap".into(), _pin: PhantomPinned });
    println!("{}", peek(a.as_mut())); // `as_mut` reborrows Pin<Box<T>> as Pin<&mut T>

    // On the stack: `pin!` moves the value into a hidden local and shadows it, so there is no
    // name left through which you could move it.
    let b: Pin<&mut Unmovable> = pin!(Unmovable { data: "stack".into(), _pin: PhantomPinned });
    println!("{}", peek(b));

    // An Unpin type can be pinned and unpinned freely.
    let mut n = 5;
    let mut p = Pin::new(&mut n);
    *p.as_mut().get_mut() += 1;
    println!("{n}");
}
```

`Box::pin` costs an allocation but gives a `Pin` you can store and return. `pin!` (stable since
1.68) is free but the pin can't outlive the current function.

## Building a self-referential struct

Here's a buffer that remembers where its current "line" starts, as a raw pointer into its own
data. Being `!Unpin` and only reachable through `Pin` is what makes the pointer stay valid:

```rust
use std::marker::PhantomPinned;
use std::pin::Pin;

struct Cursor {
    text: [u8; 16],
    at: *const u8,   // invariant: points into `self.text`
    _pin: PhantomPinned,
}

impl Cursor {
    fn new(src: &[u8; 16]) -> Pin<Box<Cursor>> {
        let mut boxed = Box::pin(Cursor { text: *src, at: std::ptr::null(), _pin: PhantomPinned });
        // The value is now at its final address, so this pointer stays valid.
        let start = boxed.text.as_ptr();
        // SAFETY: we only write a field; nothing is moved out of the pinned value.
        unsafe { boxed.as_mut().get_unchecked_mut().at = start };
        boxed
    }

    fn current(self: Pin<&Self>) -> u8 {
        // SAFETY: `at` points into `text`, and pinning guarantees `text` hasn't moved.
        unsafe { *self.at }
    }
}

fn main() {
    let c = Cursor::new(b"hello, pinned!!!");
    println!("{}", c.as_ref().current() as char);
    // let moved = *c;   // error: cannot move out of a `Pin<Box<Cursor>>` (needs Unpin)
}
```

Note the order: allocate and pin *first*, then take the address. Taking it before `Box::pin`
would record a stack address that's gone a moment later.

## Traps

- **`Pin` only restricts safe code.** `get_unchecked_mut` and `Pin::new_unchecked` are
  `unsafe` precisely because you promise not to move the value with what they give you.
- **Pinning is about the pointee, not the pointer.** You can move a `Pin<Box<T>>` around as
  much as you like; the `T` inside the heap allocation stays put.
- **`Unpin` is not "can't be pinned".** It means "doesn't care whether it's pinned".
- **Drop.** A pinned value must be dropped in place. `Drop::drop` gets `&mut self` even for
  `!Unpin` types, so don't move fields out in `drop`.
- **Field projection.** Getting `Pin<&mut Field>` from `Pin<&mut Struct>` needs `unsafe` or a
  crate like `pin-project`; you'll meet this when writing futures by hand.

### See also

- [`std::pin`](https://doc.rust-lang.org/std/pin/index.html): the module docs are the best explanation there is
- [`pin!`](https://doc.rust-lang.org/std/pin/macro.pin.html), [`PhantomPinned`](https://doc.rust-lang.org/std/marker/struct.PhantomPinned.html)
- *Asynchronous Programming in Rust*: [Pinning](https://rust-lang.github.io/async-book/part-reference/pinning.html)
