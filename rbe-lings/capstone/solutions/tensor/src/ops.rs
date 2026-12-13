//! Milestone 3: elementwise operations and broadcasting.

use std::ops::{Add, Div, Mul, Neg, Sub};
use std::sync::Arc;

use crate::Num;
use crate::tensor::{MAX_DIMS, Tensor};

/// The shape two shapes broadcast to, or `None` if they are incompatible.
///
/// NumPy's rule: line the shapes up from the right (the shorter one is padded on the left with
/// 1s); each pair of sizes must be equal, or one of them must be 1, and the result takes the
/// larger. `[2, 3, 1]` and `[4]` → `[2, 3, 4]`; `[2, 3]` and `[4]` → `None`.
pub fn broadcast_shapes(a: &[usize], b: &[usize]) -> Option<Vec<usize>> {
    let n = a.len().max(b.len());
    // Pad on the left with 1s by reading "before the start" as size 1.
    let at = |s: &[usize], i: usize| {
        let pad = n - s.len();
        if i < pad { 1 } else { s[i - pad] }
    };
    (0..n)
        .map(|i| match (at(a, i), at(b, i)) {
            (x, y) if x == y => Some(x),
            (1, y) => Some(y),
            (x, 1) => Some(x),
            _ => None,
        })
        .collect()
}

impl<T> Tensor<T> {
    /// A view of `self` with the larger `shape` (no copy, no allocation): new leading axes and
    /// axes where `self` has size 1 get stride 0, so every step along them reads the same element.
    ///
    /// Panics with "cannot broadcast {self shape} to {shape}" if `self` doesn't broadcast to
    /// `shape` (it must be `broadcast_shapes(self.shape(), shape) == Some(shape)`).
    pub fn broadcast_to(&self, shape: &[usize]) -> Tensor<T> {
        let fail = || -> ! { panic!("cannot broadcast {:?} to {shape:?}", self.shape()) };
        if shape.len() < self.ndim || shape.len() > MAX_DIMS {
            fail();
        }
        let lead = shape.len() - self.ndim;
        let mut strides = [0; MAX_DIMS];
        for i in 0..self.ndim {
            strides[lead + i] = match (self.shape[i], shape[lead + i]) {
                (have, want) if have == want => self.strides[i],
                (1, _) => 0,
                _ => fail(),
            };
        }
        Tensor::from_parts(
            Arc::clone(&self.data),
            self.offset,
            shape,
            &strides[..shape.len()],
        )
    }
}

impl<T: Copy> Tensor<T> {
    /// A new tensor of the same shape with `f` applied to every element.
    pub fn map<U: Copy>(&self, f: impl FnMut(T) -> U) -> Tensor<U> {
        Tensor::from_vec(self.to_vec().into_iter().map(f).collect(), self.shape())
    }

    /// `f` applied pairwise after broadcasting both tensors to a common shape.
    ///
    /// Panics with "shape mismatch: cannot broadcast {a} with {b}" if the shapes don't broadcast.
    pub fn zip_map<U: Copy, V: Copy>(&self, other: &Tensor<U>, f: impl Fn(T, U) -> V) -> Tensor<V> {
        let shape = broadcast_shapes(self.shape(), other.shape()).unwrap_or_else(|| {
            panic!(
                "shape mismatch: cannot broadcast {:?} with {:?}",
                self.shape(),
                other.shape()
            )
        });
        let a = self.broadcast_to(&shape).to_vec();
        let b = other.broadcast_to(&shape).to_vec();
        let data = a.into_iter().zip(b).map(|(x, y)| f(x, y)).collect();
        Tensor::from_vec(data, &shape)
    }
}

/// Implements one arithmetic operator for tensors.
///
/// The two impls at the top are the real ones: `&a + &b` (tensor with tensor, broadcasting) and
/// `&a + 2.0` (tensor with scalar). Taking references means the operands are not consumed.
/// The four after them are given and only forward, so owned tensors work too.
macro_rules! binary_op {
    ($Trait:ident, $method:ident, $op:tt) => {
        impl<T: Num> $Trait<&Tensor<T>> for &Tensor<T> {
            type Output = Tensor<T>;

            fn $method(self, rhs: &Tensor<T>) -> Tensor<T> {
                self.zip_map(rhs, |x, y| x $op y)
            }
        }

        impl<T: Num> $Trait<T> for &Tensor<T> {
            type Output = Tensor<T>;

            fn $method(self, rhs: T) -> Tensor<T> {
                self.map(|x| x $op rhs)
            }
        }

        // Given: forwarding impls for owned operands.
        impl<T: Num> $Trait<Tensor<T>> for Tensor<T> {
            type Output = Tensor<T>;

            fn $method(self, rhs: Tensor<T>) -> Tensor<T> {
                &self $op &rhs
            }
        }

        impl<T: Num> $Trait<&Tensor<T>> for Tensor<T> {
            type Output = Tensor<T>;

            fn $method(self, rhs: &Tensor<T>) -> Tensor<T> {
                &self $op rhs
            }
        }

        impl<T: Num> $Trait<Tensor<T>> for &Tensor<T> {
            type Output = Tensor<T>;

            fn $method(self, rhs: Tensor<T>) -> Tensor<T> {
                self $op &rhs
            }
        }

        impl<T: Num> $Trait<T> for Tensor<T> {
            type Output = Tensor<T>;

            fn $method(self, rhs: T) -> Tensor<T> {
                &self $op rhs
            }
        }
    };
}

binary_op!(Add, add, +);
binary_op!(Sub, sub, -);
binary_op!(Mul, mul, *);
binary_op!(Div, div, /);

/// `-&a`. Given.
impl<T: Num> Neg for &Tensor<T> {
    type Output = Tensor<T>;

    fn neg(self) -> Tensor<T> {
        self.map(|x| -x)
    }
}

/// `2.0 * &a` and friends. Given. The orphan rule forbids a generic
/// `impl<T: Num> Mul<&Tensor<T>> for T` (the type before `for` would be an uncovered type
/// parameter), so each concrete scalar type gets its own impl.
macro_rules! scalar_lhs {
    ($($t:ty),*) => {$(
        impl Add<&Tensor<$t>> for $t {
            type Output = Tensor<$t>;
            fn add(self, rhs: &Tensor<$t>) -> Tensor<$t> {
                rhs.map(|x| self + x)
            }
        }
        impl Sub<&Tensor<$t>> for $t {
            type Output = Tensor<$t>;
            fn sub(self, rhs: &Tensor<$t>) -> Tensor<$t> {
                rhs.map(|x| self - x)
            }
        }
        impl Mul<&Tensor<$t>> for $t {
            type Output = Tensor<$t>;
            fn mul(self, rhs: &Tensor<$t>) -> Tensor<$t> {
                rhs.map(|x| self * x)
            }
        }
        impl Div<&Tensor<$t>> for $t {
            type Output = Tensor<$t>;
            fn div(self, rhs: &Tensor<$t>) -> Tensor<$t> {
                rhs.map(|x| self / x)
            }
        }
    )*};
}

scalar_lhs!(f32, f64, i32, i64);
