//! Milestone 4: a naive matrix multiply, one thread per output element.
mod common;

use common::{assert_close, gpu, random};
use rbe_gpu::matmul::matmul_naive;
use rbe_gpu::{Gpu, GpuError, GpuTensor};

/// The reference: row-major (m x k) @ (k x n), accumulated in f64.
fn cpu_matmul(a: &[f32], b: &[f32], m: usize, k: usize, n: usize) -> Vec<f32> {
    let mut c = vec![0.0f32; m * n];
    for i in 0..m {
        for j in 0..n {
            let mut acc = 0.0f64;
            for p in 0..k {
                acc += a[i * k + p] as f64 * b[p * n + j] as f64;
            }
            c[i * n + j] = acc as f32;
        }
    }
    c
}

fn check(gpu: &Gpu, m: usize, k: usize, n: usize, seed: u64) {
    let a = random(m * k, seed, -1.0, 1.0);
    let b = random(k * n, seed + 1, -1.0, 1.0);
    let ta = GpuTensor::from_host(gpu, &a, &[m, k]).unwrap();
    let tb = GpuTensor::from_host(gpu, &b, &[k, n]).unwrap();
    let c = matmul_naive(gpu, &ta, &tb).unwrap();
    assert_eq!(c.shape(), &[m, n], "({m} x {k}) @ ({k} x {n})");
    assert_close(
        &format!("({m} x {k}) @ ({k} x {n})"),
        &c.to_host(),
        &cpu_matmul(&a, &b, m, k, n),
        1e-4,
    );
}

#[test]
fn a_small_known_product() {
    let gpu = gpu();
    let a = GpuTensor::from_host(&gpu, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]).unwrap();
    let b = GpuTensor::from_host(&gpu, &[7.0, 8.0, 9.0, 10.0, 11.0, 12.0], &[3, 2]).unwrap();
    let c = matmul_naive(&gpu, &a, &b).unwrap();
    assert_eq!(c.shape(), &[2, 2]);
    assert_eq!(c.to_host(), vec![58.0, 64.0, 139.0, 154.0]);
}

#[test]
fn identity_leaves_a_matrix_unchanged() {
    let gpu = gpu();
    let n = 37;
    let mut eye = vec![0.0; n * n];
    for i in 0..n {
        eye[i * n + i] = 1.0;
    }
    let x = random(n * 20, 3, -5.0, 5.0);
    let ti = GpuTensor::from_host(&gpu, &eye, &[n, n]).unwrap();
    let tx = GpuTensor::from_host(&gpu, &x, &[n, 20]).unwrap();
    assert_eq!(matmul_naive(&gpu, &ti, &tx).unwrap().to_host(), x);
}

#[test]
fn non_square_shapes() {
    let gpu = gpu();
    // Shapes that are not multiples of the block size, and rows != columns, to catch swapped
    // indices and missing bounds checks.
    for (s, (m, k, n)) in [
        (1, 1, 1),
        (3, 5, 2),
        (1, 64, 1),
        (64, 1, 64),
        (1, 7, 300),
        (300, 7, 1),
        (17, 33, 65),
        (33, 17, 16),
        (100, 50, 75),
    ]
    .into_iter()
    .enumerate()
    {
        check(&gpu, m, k, n, 100 + s as u64 * 2);
    }
}

#[test]
fn larger_random_matrices() {
    let gpu = gpu();
    check(&gpu, 128, 96, 160, 50);
}

#[test]
fn empty_dimensions() {
    let gpu = gpu();
    // k = 0: a sum over nothing, so every element of the (2 x 3) result is 0.
    let a = GpuTensor::zeros(&gpu, &[2, 0]).unwrap();
    let b = GpuTensor::zeros(&gpu, &[0, 3]).unwrap();
    let c = matmul_naive(&gpu, &a, &b).unwrap();
    assert_eq!(c.shape(), &[2, 3]);
    assert_eq!(c.to_host(), vec![0.0; 6]);
    // m = 0: an empty result, and no launch.
    let a = GpuTensor::zeros(&gpu, &[0, 4]).unwrap();
    let b = GpuTensor::zeros(&gpu, &[4, 3]).unwrap();
    let c = matmul_naive(&gpu, &a, &b).unwrap();
    assert_eq!(c.shape(), &[0, 3]);
    assert!(c.is_empty());
}

#[test]
fn bad_shapes_are_errors() {
    let gpu = gpu();
    let t = |shape: &[usize]| GpuTensor::zeros(&gpu, shape).unwrap();
    for (sa, sb) in [
        (&[2, 3][..], &[2, 3][..]),
        (&[2, 3][..], &[4, 3][..]),
        (&[6][..], &[6, 1][..]),
        (&[2, 3][..], &[3][..]),
        (&[1, 2, 3][..], &[3, 1][..]),
    ] {
        match matmul_naive(&gpu, &t(sa), &t(sb)) {
            Err(GpuError::Shape(_)) => {}
            other => panic!("{sa:?} @ {sb:?} should be a Shape error, got {other:?}"),
        }
    }
}
