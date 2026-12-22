# Split the work

The simplest parallel job does the same thing to every item, and no item depends on another:
brighten every pixel, resize every photo, check every password hash. People call these
*embarrassingly parallel*. The recipe is always the same: cut the data into one chunk per thread.

## Changing items in place

```rust
use std::thread;

fn main() {
    let mut pixels = vec![10u8, 60, 200, 250, 30, 90];
    let threads = 3;
    let len = pixels.len().div_ceil(threads); // round up, so nothing is left over

    thread::scope(|s| {
        for chunk in pixels.chunks_mut(len) {
            s.spawn(move || {
                for p in chunk {
                    *p = p.saturating_add(40); // stops at 255 instead of wrapping
                }
            });
        }
    }); // every thread has finished here

    println!("{pixels:?}"); // [50, 100, 240, 255, 70, 130]
}
```

`chunks_mut` hands out `&mut` slices that don't overlap. Each thread gets one, so no thread can
touch another's pixels and there is nothing to lock. In C you'd pass each thread a pointer and a
length, and check by eye that the ranges don't overlap. Here the type system knows it.

`thread::scope` promises that all its threads end before it returns. That is what lets them borrow
`pixels`, a local variable. Plain `thread::spawn` can't: its thread might outlive the function, just
as a C thread that got a pointer into a stack frame that has since returned.

## Making new values: map

When each item produces a result, let each thread build a `Vec` for its chunk and return it. `join`
waits for a thread and gives you what it returned:

```rust
use std::thread;

fn main() {
    let words = ["rust", "by", "example", "in", "parallel"];
    let lengths: Vec<usize> = thread::scope(|s| {
        let handles: Vec<_> = words
            .chunks(2)
            .map(|chunk| s.spawn(move || chunk.iter().map(|w| w.len()).collect::<Vec<_>>()))
            .collect(); // all the threads are running now
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    println!("{lengths:?}"); // [4, 2, 7, 2, 8]
}
```

The threads may finish in any order, but we join them in the order we started them, so the results
line up with the input.

## Sharing one closure between threads

Your functions take a closure `f` and every thread needs it. A `move` closure would move `f` into
the first thread. So make a reference first, and let `move` copy that:

```rust,ignore
let f = &f;                       // a `&F` is Copy
s.spawn(move || chunk.iter_mut().for_each(f));
```

This is why the signature says `f: impl Fn(&mut T) + Sync`: `Sync` means "a `&f` may be used from
several threads at once".

## Your task

In `parallel/src/map.rs`, write `par_update` and `par_map`. `chunk_len` in `lib.rs` works out the
chunk size.

## Traps

- **Joining too early.** `chunks(..).map(|c| s.spawn(..)).map(|h| h.join())` looks fine, but
  iterators are lazy: it starts one thread, waits for it, then starts the next. Collect the handles
  first. The tests check that all your threads really run at the same time.
- **`chunks(0)` panics.** `chunk_len` never returns 0, even for an empty slice.
- **Losing a panic.** `join()` returns `Err` if the thread panicked. `unwrap` it, so the panic
  carries on in the caller.

## See also

- [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)
- [`slice::chunks_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks_mut)
