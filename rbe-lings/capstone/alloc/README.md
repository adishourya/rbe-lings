# rbe-alloc: memory allocators

Part 1 of the capstone (chapter 21 in the `rbe` tutor). You build four allocators, each a bit
more general, and finish by running real programs on your own `#[global_allocator]`.

| Milestone | You edit | Test | What |
|-----------|----------|------|------|
| `alloc_m1` | `src/bump.rs` | `m1_bump` | Bump arena: alignment, `Cell`, `reset(&mut self)` |
| `alloc_m2` | `src/typed.rs` | `m2_typed` | Typed arena: chunks that never move, drops, `&mut T` from `&self` |
| `alloc_m3` | `src/freelist.rs` | `m3_size_classes` | Size classes with intrusive free lists |
| `alloc_m4` | `src/firstfit.rs` | `m4_first_fit` | First fit with splitting, coalescing and `realloc` |
| `alloc_m5` | `src/spin.rs`, `src/global.rs` | `m5_global` | Spinlock and `GlobalAlloc`, under `Vec`, `HashMap` and threads |

Lessons: `rbe-lings/lessons/25_alloc/`. Given and finished: `src/region.rs` (memory from
`System`), `src/counting.rs` (`CountingAlloc`, used by the tensor crate).

Run a milestone from `capstone/`:

```text
cargo test -p rbe-alloc --test m1_bump
cargo test -p rbe-alloc --test m5_global -- --nocapture   # also prints a benchmark
```

Check for undefined behaviour with Miri (nightly):

```text
cargo +nightly miri test -p rbe-alloc --test m3_size_classes
```

Reference solutions are in `capstone/solutions/alloc/src/`.
