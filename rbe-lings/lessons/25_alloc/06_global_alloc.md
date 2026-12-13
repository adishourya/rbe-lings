# GlobalAlloc: your allocator under every Box

Everything that allocates in Rust (`Box`, `Vec`, `String`, `HashMap`, thread spawning, even the
test harness) goes through one *global allocator*. By default that's the system's `malloc`. One
attribute replaces it:

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static CALLS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn main() {
    let before = CALLS.load(Ordering::Relaxed);
    let v: Vec<u32> = (0..100).collect();
    println!("{} allocation(s) for a Vec of {}", CALLS.load(Ordering::Relaxed) - before, v.len());
}
```

(The crate's own `CountingAlloc` is this idea, done properly.) In this milestone you write
`RbeAlloc`: small requests go to your `SizeClasses`, bigger ones to `FirstFit`, and anything that
doesn't fit falls back to `System`.

## The contract

[`GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html) is an `unsafe trait`:
the compiler trusts you completely. Your `unsafe impl` promises that `alloc` returns null or a
block of at least `layout.size()` bytes aligned to `layout.align()`, not overlapping any other
live block; that `dealloc` accepts exactly what `alloc` returned, with the same layout; and that
nothing **unwinds**: a panic inside the allocator is undefined behaviour. Callers never pass a
zero size.

`realloc` has a default implementation (alloc, copy, dealloc); you override it to resize in place
when you can.

## Thread safety without a Mutex

The allocator is a `static`, shared by every thread, so it must be `Sync`, and the regions need a
lock. But:

- a `static` must be built by a `const fn`, at compile time;
- the lock must never allocate, since allocating would call... the allocator.

The simplest lock that fits is a **spinlock**: one `AtomicBool`. To lock, atomically flip it
from `false` to `true` (`compare_exchange`); if that fails, someone holds it, so wait and retry.
To unlock, store `false`.

```rust,ignore
// lock:
while self.locked.compare_exchange(false, true, Acquire, Relaxed).is_err() {
    while self.locked.load(Relaxed) { std::hint::spin_loop(); }
}
// unlock:
self.locked.store(false, Release);
```

The **orderings** are the heart of it. `Release` on unlock and `Acquire` on lock pair up: every
write the previous holder made inside the critical section *happens before* everything the next
holder does. With `Relaxed` everywhere, the lock would still exclude, but the next thread could see
stale data (on ARM, it really does). The inner `load` loop waits with reads only; hammering
`compare_exchange` would keep stealing the cache line from the thread holding the lock.

Wrap it the way `Mutex` does: `SpinLock<T>` holds the data in an `UnsafeCell`, `lock()` returns a
`SpinGuard` that derefs to `T` and unlocks in its `Drop`. Then you cannot forget to unlock, even
on an early `return`.

Two `Sync` details the given code already handles, worth understanding:

- `unsafe impl<T: Send> Sync for SpinLock<T>`: the lock hands `T` to one thread at a time, so `T`
  only needs to be movable between threads (`Send`), exactly like `Mutex`.
- `SpinGuard` carries a `PhantomData<&'a mut T>`. Sharing `&SpinGuard` across threads shares `&T`,
  so the guard must be `Sync` only when `T: Sync`. Without the marker, a guard around a `Cell`
  could be shared between threads.

## Reentrancy: the deadlock trap

A spinlock is not reentrant: if a thread that holds it tries to lock it again, it spins forever.
So, with the lock held, never do anything that allocates. In particular:

- the regions are created lazily, on the first call, inside the lock. That is safe only because
  `Region` asks `System` directly, never the global allocator;
- no `Vec`, `String`, `format!` or `println!` inside `alloc`/`dealloc`;
- `realloc`'s fallback calls `self.alloc` and `self.dealloc`, which take the lock themselves:
  release it first.

`with_heap(|heap| ...)` keeps this tidy: it locks, creates the heap if needed, runs your closure,
unlocks.

## Routing

`alloc` tries `small`, then `large`, then `System`, and bumps the matching `Stats` counter.
`dealloc` decides by **address**, not by size: `small.contains(ptr)`, `large.contains(ptr)`, or
else it came from `System`. (A small request served by `large` because `small` was full must go
back to `large`.)

## Running it

The test file declares

```rust,ignore
#[global_allocator]
static GLOBAL: RbeAlloc = RbeAlloc::new(4 << 20, 16 << 20);
```

so the whole test binary runs on your allocator: the harness, `Vec`, `String`, `HashMap`,
boxed closures, 8 threads allocating at once, boxes freed on a different thread than the one that
allocated them. Each test file is its own binary, so this doesn't affect the other milestones.

If something's wrong here, the symptom is rarely a clean assertion: expect a hang (a reentrant
lock), a segfault, or an abort with `memory allocation failed`. Run the earlier milestones' tests
again first, and use Miri. A benchmark test prints your allocator's speed next to the system's;
see it with `cargo test -p rbe-alloc --test m5_global -- --nocapture`. Don't be surprised to lose:
`System` is decades of tuning, and ours takes a global lock and walks lists.

## See also

- [`GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html) and [`#[global_allocator]`](https://doc.rust-lang.org/std/alloc/index.html#the-global_allocator-attribute)
- [`AtomicBool::compare_exchange`](https://doc.rust-lang.org/std/sync/atomic/struct.AtomicBool.html#method.compare_exchange) and [`std::hint::spin_loop`](https://doc.rust-lang.org/std/hint/fn.spin_loop.html)
- [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)
- Mara Bos, [Rust Atomics and Locks, chapter 4: Building our own spin lock](https://marabos.nl/atomics/building-spinlock.html)
