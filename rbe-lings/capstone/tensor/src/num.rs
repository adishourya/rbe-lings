//! The numeric element trait. Given: not an exercise.

use std::fmt::Debug;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

/// What a tensor element needs for arithmetic: implemented for `f32`, `f64`, `i32` and `i64`.
///
/// `Send + Sync + 'static` let the parallel matmul (milestone 5) hand rows to rayon's threads.
pub trait Num:
    Copy
    + Default
    + PartialOrd
    + Debug
    + Send
    + Sync
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
{
    const ZERO: Self;
    const ONE: Self;
    /// `n` converted to `Self` (used by `mean` to divide by a count).
    fn from_usize(n: usize) -> Self;
}

macro_rules! impl_num {
    ($($t:ty: $zero:expr, $one:expr);*) => {$(
        impl Num for $t {
            const ZERO: Self = $zero;
            const ONE: Self = $one;
            fn from_usize(n: usize) -> Self {
                n as $t
            }
        }
    )*};
}

impl_num!(f32: 0.0, 1.0; f64: 0.0, 1.0; i32: 0, 1; i64: 0, 1);
