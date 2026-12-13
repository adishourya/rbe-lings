# A typed arena

The bump arena hands out bytes. It never runs a destructor, and when it's full, it's full. A
**typed arena** stores values of one type `T` and fixes both problems:

- it **grows**: when the current chunk is full it adds another, so `alloc` never fails;
- it **never moves** a value once it's allocated, so references to it stay valid;
- it **drops** every value when the arena itself is dropped.

```rust,ignore
let arena = TypedArena::new();
let a: &mut String = arena.alloc(String::from("left"));
let b: &mut String = arena.alloc(String::from("right"));
a.push('!');           // both references are usable at once
b.push('?');
// at the end of scope, the arena drops "left!" and "right?"
```

Arenas like this are how compilers store syntax trees and types (rustc's `TypedArena` is where
the name comes from), and how you build graphs with cycles without `Rc`: every node lives as
long as the arena, so nodes can simply hold `&'a Node<'a>`.

## Why not one `Vec<T>`?

A `Vec` reallocates when it grows: it copies every element to a bigger buffer and frees the old
one. Any reference into the old buffer then dangles, which is exactly why the borrow checker
won't let you `push` while holding a reference into a `Vec`.

The trick is a list of chunks, each a `Vec<T>` that is **never pushed past its capacity**. A
`Vec` that doesn't grow never reallocates, so its elements never move. When the last chunk is full,
start a new one, twice as big, so the number of chunks stays logarithmic:

```rust
fn main() {
    let mut chunks: Vec<Vec<u32>> = vec![Vec::with_capacity(2)];
    for i in 0..10 {
        let last = chunks.last().unwrap();
        if last.len() == last.capacity() {
            let cap = last.capacity() * 2;
            chunks.push(Vec::with_capacity(cap));
        }
        chunks.last_mut().unwrap().push(i);
    }
    let sizes: Vec<_> = chunks.iter().map(|c| (c.len(), c.capacity())).collect();
    println!("{sizes:?}"); // [(2, 2), (4, 4), (4, 8)]
}
```

The outer `Vec<Vec<T>>` may reallocate freely: that moves the three-word `Vec` headers, not the
heap buffers they point to.

## Handing out `&mut T` from `&self`

`alloc(&self, value: T) -> &mut T` needs interior mutability for the chunk list, so it lives in a
`RefCell<Vec<Vec<T>>>`. But a reference obtained through `borrow_mut()` can't outlive the
`RefMut` guard, and the guard ends with `alloc`. So you step outside the borrow checker for one
line:

```rust,ignore
let slot: *mut T = chunk.last_mut().unwrap(); // a raw pointer has no lifetime
unsafe { &mut *slot }                          // a new reference, tied to `&self`
```

This is sound if you can argue three things, and your `// SAFETY:` comment should say them:

1. **The slot stays valid** as long as `&self` is borrowed: the chunk never reallocates, and the
   chunks are freed only when the arena is dropped, which needs every borrow to be over.
2. **Nobody else has a reference to it**: each slot is handed out exactly once.
3. **Later pushes don't disturb it**: `Vec::push` writes the *next* slot through its internal raw
   pointer; it never creates a reference to the existing elements. (Miri checks this claim for you.)

## Dropping, for free

You need every value dropped exactly once, in allocation order, when the arena drops. Look at what
you already have: dropping a `Vec<Vec<T>>` drops each inner `Vec` in order, which drops each
element in order. So you don't need a `Drop` impl at all.

Not writing one has a second benefit. If `TypedArena` had a `Drop` impl, the compiler would have to
assume that `drop` might look at the values, so values could no longer borrow each other (the
borrow would have to outlive the arena that is being dropped). `Vec`'s own `Drop` is marked with
the unstable `#[may_dangle]`, which promises it only drops the elements and doesn't use their
borrows; by staying out of the way, your arena inherits that promise. The test
`values_can_borrow_each_other` builds a two-node cycle to check it compiles. This is called the
**drop check**; the Rustonomicon has the full story.

## Traps

- **Zero-sized types.** `Vec::<()>::with_capacity(n)` has capacity `usize::MAX`: it needs no
  memory. Your doubling must not overflow; with ZSTs, the first chunk is simply never full.
- **`with_capacity(0)`** would make a chunk that is always full and doubles to 0 forever. Use at
  least 1.
- **Don't keep the `RefMut` across user code.** Nothing in `alloc` calls back into user code (the
  value has already been moved in), so a single `borrow_mut()` is fine. A method that ran user
  code while borrowed (say, a callback) could hit a `BorrowMutError` panic if the callback
  allocated.

## Your task

Implement `new`, `with_capacity`, `alloc`, `len`, `chunk_count` and `into_vec` in
`capstone/alloc/src/typed.rs`. The tests hold 2000 `&mut` references at once while the arena
grows, check the chunk sizes (8, 16, 32, ...), count drops with `Rc` and a drop log, and build a
cycle.

## See also

- [`RefCell`](https://doc.rust-lang.org/std/cell/struct.RefCell.html) and [`Vec` capacity and reallocation](https://doc.rust-lang.org/std/vec/struct.Vec.html#capacity-and-reallocation)
- [The Rustonomicon: Drop check](https://doc.rust-lang.org/nomicon/dropck.html)
- [The Book: Rc and RefCell](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- The [`typed-arena`](https://docs.rs/typed-arena) crate, which uses the same design
