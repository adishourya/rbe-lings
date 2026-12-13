//! rbe-tensor: an n-dimensional strided tensor library, built milestone by milestone.
//!
//! | file         | milestone | what you build                                  |
//! |--------------|-----------|-------------------------------------------------|
//! | `tensor.rs`  | m1        | storage, shape, strides, indexing, `to_vec`      |
//! | `view.rs`    | m2        | zero-copy views: reshape, permute, narrow, ...   |
//! | `ops.rs`     | m3        | broadcasting and `+ - * /` via `std::ops`        |
//! | `reduce.rs`  | m4        | `sum`, `mean`, `max`, along an axis or overall   |
//! | `matmul.rs`  | m5        | naive, cache-friendly and parallel matmul        |
//! | `../tensor-derive/src/lib.rs` | m6 | `#[derive(Dims)]` for named dimensions |
//!
//! `num.rs` and `dims.rs` are given.

mod dims;
mod matmul;
mod num;
mod ops;
mod reduce;
mod tensor;
mod view;

pub use dims::Dims;
pub use num::Num;
pub use ops::broadcast_shapes;
pub use tensor::{MAX_DIMS, Tensor, row_major_strides};

/// `#[derive(Dims)]`: lives in the `rbe-tensor-derive` proc-macro crate (milestone 6). Derive
/// macros and traits live in different namespaces, so the derive and the trait can share a name,
/// just like `serde::Serialize`.
pub use rbe_tensor_derive::Dims;
