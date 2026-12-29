`Arc` is `Rc` for several threads. The A stands for *atomic*: the counting can't go wrong when two
threads do it at the same time.

<!-- page -->

### When to use which

- `Rc` within one thread.
- `Arc` when threads share it. To change it as well: `Arc<Mutex<T>>`.
- Neither, if the threads finish before your function does. `thread::scope` lets them simply borrow
  (chapter 17).

### Why are there two?

Atomic counting is slower. A program with one thread shouldn't have to pay for it. In C++,
`shared_ptr` counts atomically in practically every program with threads, whether you need it or
not.

Normally, a "fast but unsafe" version would be a trap: one day somebody uses it with threads after
all. In Rust that isn't possible. `Rc` isn't `Send`, so `thread::spawn` with an `Rc` doesn't
compile. Because the compiler watches, the fast version can safely exist.
