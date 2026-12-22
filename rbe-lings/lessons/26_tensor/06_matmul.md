# Matrix multiplication, fast

Matrix multiplication is the operation deep learning spends most of its time in. For `a` of
shape `[m, k]` and `b` of shape `[k, n]`, the product `c` is `[m, n]` with

```text
c[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + ... + a[i][k-1] * b[k-1][j]
```

That's `m * n * k` multiply-adds. Milestone 5 writes it three times, and each version is about
the same arithmetic in a different order.

## 1. Naive: i, j, p

```rust,ignore
for i in 0..m {
    for j in 0..n {
        let mut acc = T::ZERO;
        for p in 0..k {
            acc += a[i][p] * b[p][j];
        }
        c[i][j] = acc;
    }
}
```

Read through the strides (`data[offset + i * s0 + p * s1]`), this works on any view with no
copy, which makes it a good *reference* to test the others against. But look at the innermost
loop: `a[i][p]` walks along a row (neighbouring addresses) while `b[p][j]` walks **down a
column**, jumping `n` elements per step.

## Why the order matters: caches

The CPU doesn't read single numbers from memory; it reads 64-byte *cache lines* (16 `f32`s) and
keeps recently used lines in small, fast caches. Reading the next element of a line you already
have costs about a nanosecond; missing every cache level costs ~100. Walking down a column of a
large row-major matrix touches a new cache line on every step, and by the time you come back for
the next column, the old lines have been evicted.

## 2. Loop order i, p, j

Swap the two inner loops. For fixed `i` and `p`, `a[i][p]` is a constant, and the inner loop
adds `a[i][p] * (row p of b)` into `row i of c`:

```rust
fn main() {
    let (m, k, n) = (2, 3, 2);
    let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];      // [2, 3]
    let b = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0];   // [3, 2]
    let mut c = vec![0.0; m * n];
    for (c_row, a_row) in c.chunks_mut(n).zip(a.chunks(k)) {
        for (&a_ip, b_row) in a_row.iter().zip(b.chunks(n)) {
            for (c_ij, &b_pj) in c_row.iter_mut().zip(b_row) {
                *c_ij += a_ip * b_pj;
            }
        }
    }
    println!("{c:?}"); // [58.0, 64.0, 139.0, 154.0]
}
```

Now every inner access is sequential, and the iterator form has no bounds checks for the
compiler to keep, so it can vectorise the inner loop with SIMD. Same answer (up to float
rounding order), often several times faster. The price: both operands must be contiguous, so
call `contiguous()` first (free when they already are).

The next step, which you can try once the test passes, is *blocking* (tiling): compute the
product in tiles of, say, 64 × 64 so the working set fits in L1/L2. Fast BLAS libraries go much
further, with hand-written kernels per CPU; the GPU chapters move the same problem to a GPU.

## 3. In parallel with rayon

Each output row depends only on one row of `a` and all of `b`, so rows can be computed on
different cores. [`rayon`](https://docs.rs/rayon) makes this nearly a one-word change:

```rust,ignore
use rayon::prelude::*;

c.par_chunks_mut(n)
    .zip(a.par_chunks(k))
    .for_each(|(c_row, a_row)| row_times_matrix(c_row, a_row, b, n));
```

`par_chunks_mut` hands each worker thread **disjoint** `&mut` slices of the output, so there's
no locking and no `unsafe`: the borrow checker already knows the rows don't overlap. The closure
captures `b: &[T]` and shares it across threads, which requires `T: Sync`; that's one reason
`Num` includes `Send + Sync`.

Threads aren't free (rayon's pool is started on first use, and splitting work has overhead), so
`matmul` only goes parallel above a size threshold and uses the sequential `i, p, j` version
below it.

## Traps

- Check shapes first: both 2-D, inner dimensions equal. Panic with both shapes in the message.
- Degenerate sizes: `k == 0` gives an `m × n` matrix of zeros; `n == 0` gives an empty result.
  `chunks(0)` panics, so guard it.
- Timings in a debug build mean little. Try `cargo test --release -p rbe-tensor --test m5_matmul
  -- --nocapture timings` to see the real difference.

## See also

- [rayon's `ParallelSliceMut::par_chunks_mut`](https://docs.rs/rayon/latest/rayon/slice/trait.ParallelSliceMut.html#method.par_chunks_mut)
- [What every programmer should know about memory](https://people.freebsd.org/~lstewart/articles/cpumemory.pdf), Ulrich Drepper, section 6
- [`Send` and `Sync`](https://doc.rust-lang.org/nomicon/send-and-sync.html) in the Rustonomicon
- [How to optimize GEMM](https://github.com/flame/how-to-optimize-gemm/wiki), step by step
