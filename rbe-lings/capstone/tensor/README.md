# rbe-tensor

Part 2 of the capstone (chapter 22 in the tutor): an n-dimensional strided tensor library.
`rbe-tensor-derive` (in `../tensor-derive`) holds its `#[derive(Dims)]` proc macro.

| milestone | you edit | test |
|-----------|----------|------|
| `tensor_m1` storage, shape, strides | `src/tensor.rs` | `tests/m1_storage.rs` |
| `tensor_m2` zero-copy views | `src/view.rs` | `tests/m2_views.rs` |
| `tensor_m3` ops and broadcasting | `src/ops.rs` | `tests/m3_broadcast.rs` |
| `tensor_m4` reductions | `src/reduce.rs` | `tests/m4_reduce.rs` |
| `tensor_m5` matmul (naive, ikj, rayon) | `src/matmul.rs` | `tests/m5_matmul.rs` |
| `tensor_m6` `#[derive(Dims)]` | `../tensor-derive/src/lib.rs` | `tests/m6_dims.rs` |

`src/num.rs` (the `Num` trait) and `src/dims.rs` (the `Dims` trait) are given.

Submit a milestone in `rbe`, or run its test yourself from `capstone/`:

```sh
cargo test -p rbe-tensor --test m1_storage
cargo test --release -p rbe-tensor --test m5_matmul -- --nocapture timings   # real timings
```

The m2 test installs `rbe_alloc::CountingAlloc` as its global allocator to check that views
allocate nothing. Reference solutions are in `../solutions/tensor` and `../solutions/tensor-derive`.
The API other parts rely on: `Tensor::from_vec`, `shape`, `to_vec`, `matmul`.
