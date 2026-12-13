# Scoped threads

`thread::spawn` demands `F: Send + 'static`: the closure may not borrow anything from the
caller's stack, because the new thread could outlive the function that spawned it. That is why
the book's threading examples `move` everything in, and why `Arc` shows up even for data that
is only read. Often, though, you *know* the threads end before the function returns: you split
a slice into chunks, process them in parallel, and join. `std::thread::scope` lets the compiler
know it too.

## How it works

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let mut total = 0;

    thread::scope(|s| {
        let (left, right) = data.split_at(data.len() / 2);
        let a = s.spawn(|| left.iter().sum::<i32>());   // borrows `data`
        let b = s.spawn(|| right.iter().sum::<i32>());
        total = a.join().unwrap() + b.join().unwrap();  // borrows `total` mutably
    }); // every thread spawned on `s` is joined here, automatically

    println!("{total} (and data is still ours: {:?})", data);
}
```

`thread::scope` calls your closure with a `Scope` handle `s`. Threads spawned with `s.spawn`
may borrow anything that outlives the scope, because `scope` does not return until all of them
have finished (it joins any you didn't join yourself). The borrows are checked as usual: many
threads may share `&data`, and a `&mut` can go to exactly one thread.

## Splitting mutable work

The borrow checker's rules carry over to threads unchanged: to let each thread *write* its own
part of a buffer, hand out disjoint `&mut` slices. `chunks_mut`, `split_at_mut` and
`iter_mut` produce exactly that:

```rust
use std::thread;

fn main() {
    let mut pixels = vec![0u8; 12];
    thread::scope(|s| {
        for (i, chunk) in pixels.chunks_mut(4).enumerate() {
            s.spawn(move || chunk.fill(i as u8 * 10)); // each thread owns one `&mut [u8]`
        }
    });
    println!("{pixels:?}");
}
```

The `move` moves the `&mut` chunk (and `i`) into the closure; without it the closure would
borrow the loop variable `chunk`, which dies at the end of the iteration.

## Panics

If a scoped thread panics and you `join` it, you get the `Err` as usual. If you don't join it,
`scope` itself panics after all threads have finished, so a panic is never silently lost.

## Traps

- **`move` and shared data.** `move` in a scoped closure moves the *captured variables*. If one
  of them is the `Vec` itself, it's moved into the first thread. Bind a reference first
  (`let data = &data;`) and `move` that, which copies the reference.
- **Too many threads.** Spawning one OS thread per element is slow. Split the work into about
  as many chunks as `thread::available_parallelism()` reports.
- **Don't block forever inside the scope** on something only code *after* the scope would
  provide: the scope waits for its threads, so that's a deadlock.
- **Scoped threads are still real threads.** Everything they touch must be `Sync` (for shared
  borrows) or `Send` (for things moved in), so `&RefCell<T>` still can't be shared.

## See also

- [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html) and
  [`Scope::spawn`](https://doc.rust-lang.org/std/thread/struct.Scope.html#method.spawn)
- [`slice::chunks_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks_mut),
  [`split_at_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut)
- [`thread::available_parallelism`](https://doc.rust-lang.org/std/thread/fn.available_parallelism.html)
- Mara Bos, *Rust Atomics and Locks*: [Scoped threads](https://marabos.nl/atomics/basics.html#scoped-threads)
