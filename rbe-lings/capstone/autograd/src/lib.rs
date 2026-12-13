//! rbe-autograd: reverse-mode automatic differentiation, built milestone by milestone.
//!
//! | file          | milestone | what you build                                          |
//! |---------------|-----------|---------------------------------------------------------|
//! | `value.rs`    | m1        | a scalar `Value` graph built by arithmetic               |
//! | `backward.rs` | m2        | `backward()`: topological order, gradient accumulation   |
//! | `var.rs`      | m3        | `Var`: tensor-valued nodes on rbe-tensor                 |
//! | `nn.rs`       | m4        | `Linear`, `Mlp`, `Sgd`, and an MLP that learns XOR       |
//!
//! `rng.rs` is given.

mod backward;
mod nn;
mod rng;
mod value;
mod var;

pub use nn::{Linear, Mlp, Sgd, mse};
pub use rng::Rng;
pub use value::Value;
pub use var::{Var, unbroadcast};

/// Re-exported so users of this crate can name tensors without a second dependency.
pub use rbe_tensor::Tensor;
