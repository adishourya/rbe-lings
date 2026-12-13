# Testing unsafe code with Miri

Undefined behaviour often *looks* like working code. An out-of-bounds read returns whatever
was in memory, a double free might not crash until much later, a use-after-free reads the old
value because nothing has overwritten it yet. Tests that check results can't see any of that.
You need a tool that checks the *rules*, not the results. For Rust, that tool is **Miri**.

## What Miri is

Miri is an interpreter for Rust's mid-level IR (MIR). Instead of compiling your program to
machine code, it runs it step by step on an abstract machine that tracks, for every byte, whether
it is initialised, which allocation it belongs to, and which pointers may access it. When your
code breaks a rule, Miri stops and tells you exactly where. It detects:

- out-of-bounds accesses and use-after-free, including through raw pointers;
- reading uninitialised memory, and invalid values (a `bool` that is 3, a null reference);
- memory leaks (reported at the end of the run);
- misaligned accesses, and overlapping `copy_nonoverlapping`;
- violations of the aliasing rules (Stacked Borrows by default, Tree Borrows with a flag);
- data races between threads.

## Running it

Miri needs a nightly toolchain:

```text
rustup +nightly component add miri
cargo +nightly miri test            # run the test suite under Miri
cargo +nightly miri run             # run main
cargo +nightly miri test my_test    # one test, like plain cargo test
```

The first run builds a Miri-compatible standard library, which takes a minute. After that,
expect your tests to run something like 100 to 1000 times slower than normal, so keep the
test inputs small under Miri. A common pattern:

```rust,ignore
// Big inputs normally, small ones under Miri.
const N: usize = if cfg!(miri) { 20 } else { 100_000 };
```

Useful flags go in `MIRIFLAGS`:

```text
MIRIFLAGS="-Zmiri-tree-borrows" cargo +nightly miri test      # the newer aliasing model
MIRIFLAGS="-Zmiri-many-seeds=0..16" cargo +nightly miri test  # vary thread scheduling
```

## What an error looks like

Given `ptr::copy_nonoverlapping(p, p, 1)` (source and destination overlap: UB, even though
"copying an element onto itself" can't hurt on any real CPU), Miri reports something like:

```text
error: Undefined Behavior: `copy_nonoverlapping` called on overlapping ranges
  --> src/main.rs:12:13
   |
12 |             ptr::copy_nonoverlapping(cur, p.add(kept), 1);
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Undefined Behavior occurred here
```

It points at the exact operation, with a backtrace through your tests.

## Write tests that help Miri

Miri only checks the code paths your tests run. Good tests for unsafe code:

- **Use types with destructors and heap data** (`String`, `Box`, a `Drop` type that counts),
  not just `u32`. Bugs in ownership only show up when dropping does something.
- **Count drops.** A `Drop` impl that records which values were dropped turns "leaked" and
  "dropped twice" into ordinary assertion failures, even without Miri.
- **Cover the edges:** empty, one element, exactly at capacity, zero-sized types, and panics in
  the middle (a user closure or `Clone` that panics; use `std::panic::catch_unwind`).
- **Exercise growth and reallocation**, since that's where stale pointers come from.

## Limits

Miri finds UB in the executions it runs, not in all possible ones. It can't run code that calls
into C libraries or does most system calls (there are shims for files, time and threads),
and it doesn't see compiled `asm!`. It's a tester, not a prover. The aliasing models are
stricter than the final rules may turn out to be; a Stacked Borrows error is still worth
fixing, as code that passes it is very likely fine.

## Other tools

- **Sanitizers** (`RUSTFLAGS=-Zsanitizer=address`, nightly): fast, work with C code too, but
  only catch what actually corrupts memory at runtime.
- **Debug-build precondition checks.** In debug builds, the standard library already checks the
  cheap preconditions of many `unsafe` functions (`copy_nonoverlapping` on overlapping ranges,
  `from_raw_parts` with a misaligned pointer, ...) and *aborts* the process with "unsafe
  precondition(s) violated" if one fails. Release builds skip these checks.
- **`cargo careful`**: runs your tests against a standard library built with all of its debug
  assertions on, which catches more of the same kind.
- **Loom** (crate): exhaustively explores thread interleavings for lock-free code.

## See also

- [Miri on GitHub](https://github.com/rust-lang/miri): README, flags, and limitations
- The Rustonomicon: [Implementing Vec: Testing](https://doc.rust-lang.org/nomicon/vec/vec-final.html)
- [The Rust unstable book: sanitizers](https://doc.rust-lang.org/beta/unstable-book/compiler-flags/sanitizer.html)
- [`std::panic::catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)
