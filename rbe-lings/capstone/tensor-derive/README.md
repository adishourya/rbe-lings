# rbe-tensor-derive

The proc-macro crate behind `#[derive(Dims)]`, milestone `tensor_m6` of the tensor part. You edit
`src/lib.rs`; the test lives in the tensor crate (`../tensor/tests/m6_dims.rs`), because the
macro's output names `::rbe_tensor::Dims`:

```sh
cargo test -p rbe-tensor --test m6_dims
```
