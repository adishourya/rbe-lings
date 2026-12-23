# `unsafe`: "I've checked this myself"

The compiler refuses everything it can't prove to be fine. Some things *are* fine, but it can't see
it. Someone has to talk to the hardware, call C, or build a `Vec`. For that there's `unsafe`:

```rust
fn main() {
    let numbers = [10, 20, 30];
    let p: *const i32 = numbers.as_ptr(); // a raw pointer, as in C

    // SAFETY: position 2 is inside the array, which is still there.
    let third = unsafe { *p.add(2) };
    println!("{third}"); // 30
}
```

Making a raw pointer (`*const T`, `*mut T`) is safe. *Reading* what's there isn't, since nobody
checks that it's valid.

`unsafe` doesn't switch Rust off. Borrowing and types are still checked. You may only do five more
things: read through raw pointers, call `unsafe` functions, change `static mut` variables,
implement `unsafe` traits, and read a `union`.

**The word means "I've checked it", not "this is dangerous".** Write down why it's right, as
`// SAFETY:`. And build a safe function around it, so that nobody who uses it can do anything
wrong:

```rust
/// Both halves of a list, to change them at the same time.
fn halves(list: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let (middle, len) = (list.len() / 2, list.len());
    let p = list.as_mut_ptr();
    // SAFETY: the two parts don't overlap, and both are inside the list.
    unsafe {
        (
            std::slice::from_raw_parts_mut(p, middle),
            std::slice::from_raw_parts_mut(p.add(middle), len - middle),
        )
    }
}

fn main() {
    let mut list = [1, 2, 3, 4];
    let (a, b) = halves(&mut list);
    a[0] = 10;
    b[0] = 30;
    println!("{list:?}"); // [10, 2, 30, 4]
}
```

(The standard library has this as `split_at_mut`, written the same way.)

That's the idea of Rust as a whole: a small part that people check with great care, and everything
else built safely on top. If something goes wrong with memory, you know where to look. In C, it
could be any line.

> **Footgun** If a promise in an `unsafe` block is false, anything may happen, as in C. It may even
> seem to work. The tool `cargo miri test` runs your program in slow motion and finds most of these
> mistakes.

You'll hardly ever need it yourself. The chapter on raw memory goes deep into it, if you're
curious.
