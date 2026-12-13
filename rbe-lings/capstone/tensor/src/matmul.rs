//! Milestone 5: matrix multiplication, three ways.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

use rayon::prelude::*;

use crate::Num;
use crate::tensor::Tensor;

/// Above this many multiply-adds (`m * k * n`), `matmul` goes parallel: below it, handing rows to
/// threads costs more than it saves.
const PARALLEL_THRESHOLD: usize = 1 << 18;

/// Checks that `a` and `b` can be multiplied and returns `(m, k, n)`: `a` is `m × k`, `b` is
/// `k × n`. Panics with "matmul needs 2-D tensors" or "matmul: shape mismatch: [m, k] × [k2, n]".
fn dims<T>(a: &Tensor<T>, b: &Tensor<T>) -> (usize, usize, usize) {
    // TODO: assert both are 2-D (message containing "2-D") and `a.shape()[1] == b.shape()[0]`
    //       (message containing "shape mismatch" and both shapes); return `(m, k, n)`.
    todo!()
}

impl<T: Num> Tensor<T> {
    /// The textbook triple loop `out[i][j] = Σ_p a[i][p] * b[p][j]`, reading both operands
    /// through their strides (so views work without a copy). The reference the others are
    /// tested against.
    pub fn matmul_naive(&self, rhs: &Tensor<T>) -> Tensor<T> {
        // TODO: three nested loops i, j, p; read elements through `offset` and `strides`
        //       (the fields are visible inside the crate) so views need no copy.
        todo!()
    }

    /// The cache-friendly order: make both operands contiguous, then for each row `i` of the
    /// output, for each `p`, add `a[i][p] * (row p of b)` to it. The innermost loop then walks
    /// `b` and `out` one element after another instead of jumping `n` elements per step.
    pub fn matmul_ikj(&self, rhs: &Tensor<T>) -> Tensor<T> {
        // TODO: `contiguous()` both, take `as_slice()`, then for each output row
        //       (`chunks_mut(n)`) and matching row of `a`: `row_times_matrix`. Watch out for n == 0 or
        //       k == 0: `chunks(0)` panics.
        todo!()
    }

    /// `matmul_ikj` with the output rows computed in parallel by rayon. Each thread owns
    /// distinct rows of the output (`par_chunks_mut`), so no locking is needed.
    pub fn matmul_par(&self, rhs: &Tensor<T>) -> Tensor<T> {
        // TODO: same as `matmul_ikj`, with `par_chunks_mut` / `par_chunks` from rayon.
        todo!()
    }

    /// Matrix product of two 2-D tensors: `matmul_par` when the work exceeds
    /// `PARALLEL_THRESHOLD` multiply-adds, `matmul_ikj` otherwise.
    ///
    /// Panics if either tensor isn't 2-D or the inner dimensions differ.
    pub fn matmul(&self, rhs: &Tensor<T>) -> Tensor<T> {
        // TODO: pick `matmul_par` when `m * k * n >= PARALLEL_THRESHOLD`, else `matmul_ikj`.
        todo!()
    }
}

/// `out_row += a_row · b`, where `b` is a contiguous `a_row.len() × n` matrix.
fn row_times_matrix<T: Num>(out_row: &mut [T], a_row: &[T], b: &[T], n: usize) {
    // TODO: for each `a_row[p]` and the matching row p of `b` (`b.chunks(n)`), add
    //       `a_row[p] * b[p][j]` into `out_row[j]` for every j.
    todo!()
}
