# rbe-parallel: parallel programming on any CPU

Part 4 of the capstone. Threads and atomics from the standard library: no GPU, no other crates.

| Milestone | Test | You edit |
|---|---|---|
| par_m1: a parallel map | `m1_map` | `src/map.rs` |
| par_m2: reduce, and two histograms | `m2_reduce` | `src/reduce.rs` |
| par_m3: uneven work, the Mandelbrot set | `m3_dynamic` | `src/dynamic.rs` |

Run a milestone from `capstone/` (the tutor does the same when you submit). Use `--release` when you
look at timings:

```sh
cargo test -p rbe-parallel --test m1_map
cargo test --release -p rbe-parallel --test m2_reduce -- --nocapture
```

Reference solutions are in `capstone/solutions/parallel/`.
