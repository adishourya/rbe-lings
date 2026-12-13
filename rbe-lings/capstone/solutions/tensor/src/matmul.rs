//! Milestone 5: matrix multiplication, three ways.

use rayon::prelude::*;

use crate::Num;
use crate::tensor::Tensor;

/// Above this many multiply-adds (`m * k * n`), `matmul` goes parallel: below it, handing rows to
/// threads costs more than it saves.
const PARALLEL_THRESHOLD: usize = 1 << 18;

/// Checks that `a` and `b` can be multiplied and returns `(m, k, n)`: `a` is `m × k`, `b` is
/// `k × n`. Panics with "matmul needs 2-D tensors" or "matmul: shape mismatch: [m, k] × [k2, n]".
fn dims<T>(a: &Tensor<T>, b: &Tensor<T>) -> (usize, usize, usize) {
    assert!(
        a.ndim() == 2 && b.ndim() == 2,
        "matmul needs 2-D tensors, got {:?} × {:?}",
        a.shape(),
        b.shape()
    );
    let (m, k, k2, n) = (a.shape()[0], a.shape()[1], b.shape()[0], b.shape()[1]);
    assert_eq!(
        k,
        k2,
        "matmul: shape mismatch: {:?} × {:?}",
        a.shape(),
        b.shape()
    );
    (m, k, n)
}

impl<T: Num> Tensor<T> {
    /// The textbook triple loop `out[i][j] = Σ_p a[i][p] * b[p][j]`, reading both operands
    /// through their strides (so views work without a copy). The reference the others are
    /// tested against.
    pub fn matmul_naive(&self, rhs: &Tensor<T>) -> Tensor<T> {
        let (m, k, n) = dims(self, rhs);
        let (sa, sb) = (self.strides(), rhs.strides());
        let mut out = Vec::with_capacity(m * n);
        for i in 0..m {
            for j in 0..n {
                let mut acc = T::ZERO;
                for p in 0..k {
                    acc += self.data[self.offset + i * sa[0] + p * sa[1]]
                        * rhs.data[rhs.offset + p * sb[0] + j * sb[1]];
                }
                out.push(acc);
            }
        }
        Tensor::from_vec(out, &[m, n])
    }

    /// The cache-friendly order: make both operands contiguous, then for each row `i` of the
    /// output, for each `p`, add `a[i][p] * (row p of b)` to it. The innermost loop then walks
    /// `b` and `out` one element after another instead of jumping `n` elements per step.
    pub fn matmul_ikj(&self, rhs: &Tensor<T>) -> Tensor<T> {
        let (m, k, n) = dims(self, rhs);
        let (a, b) = (self.contiguous(), rhs.contiguous());
        let (a, b) = (a.as_slice().unwrap(), b.as_slice().unwrap());
        let mut out = vec![T::ZERO; m * n];
        if n == 0 {
            return Tensor::from_vec(out, &[m, n]);
        }
        for (out_row, a_row) in out.chunks_mut(n).zip(a.chunks(k.max(1))) {
            row_times_matrix(out_row, a_row, b, n);
        }
        Tensor::from_vec(out, &[m, n])
    }

    /// `matmul_ikj` with the output rows computed in parallel by rayon. Each thread owns
    /// distinct rows of the output (`par_chunks_mut`), so no locking is needed.
    pub fn matmul_par(&self, rhs: &Tensor<T>) -> Tensor<T> {
        let (m, k, n) = dims(self, rhs);
        let (a, b) = (self.contiguous(), rhs.contiguous());
        let (a, b) = (a.as_slice().unwrap(), b.as_slice().unwrap());
        let mut out = vec![T::ZERO; m * n];
        if n == 0 {
            return Tensor::from_vec(out, &[m, n]);
        }
        out.par_chunks_mut(n)
            .zip(a.par_chunks(k.max(1)))
            .for_each(|(out_row, a_row)| row_times_matrix(out_row, a_row, b, n));
        Tensor::from_vec(out, &[m, n])
    }

    /// Matrix product of two 2-D tensors: `matmul_par` when the work exceeds
    /// `PARALLEL_THRESHOLD` multiply-adds, `matmul_ikj` otherwise.
    ///
    /// Panics if either tensor isn't 2-D or the inner dimensions differ.
    pub fn matmul(&self, rhs: &Tensor<T>) -> Tensor<T> {
        let (m, k, n) = dims(self, rhs);
        if m * k * n >= PARALLEL_THRESHOLD {
            self.matmul_par(rhs)
        } else {
            self.matmul_ikj(rhs)
        }
    }
}

/// `out_row += a_row · b`, where `b` is a contiguous `a_row.len() × n` matrix.
fn row_times_matrix<T: Num>(out_row: &mut [T], a_row: &[T], b: &[T], n: usize) {
    for (&a_ip, b_row) in a_row.iter().zip(b.chunks(n)) {
        for (o, &b_pj) in out_row.iter_mut().zip(b_row) {
            *o += a_ip * b_pj;
        }
    }
}
