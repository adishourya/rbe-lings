//! Milestone 5: a tiled matrix multiply with shared memory, checked and timed against the naive
//! one. (Run with `-- --nocapture` to see the timings.)
mod common;

use std::time::Instant;

use common::{assert_close, gpu, random};
use rbe_gpu::matmul::{TILE, matmul_naive, matmul_tiled};
use rbe_gpu::{Gpu, GpuError, GpuTensor};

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
    let c = matmul_tiled(gpu, &ta, &tb).unwrap();
    assert_eq!(c.shape(), &[m, n], "({m} x {k}) @ ({k} x {n})");
    assert_close(
        &format!("tiled ({m} x {k}) @ ({k} x {n})"),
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
    let c = matmul_tiled(&gpu, &a, &b).unwrap();
    assert_eq!(c.shape(), &[2, 2]);
    assert_eq!(c.to_host(), vec![58.0, 64.0, 139.0, 154.0]);
}

#[test]
fn tile_edges() {
    let gpu = gpu();
    let t = TILE as usize;
    // Exactly one tile, one tile plus or minus one in every dimension, and a k that spans
    // several tiles with a ragged last one.
    let shapes = [
        (t, t, t),
        (t - 1, t + 1, t),
        (t + 1, t - 1, t + 1),
        (1, 1, 1),
        (1, 3 * t + 5, 1),
        (2 * t + 3, 1, 2 * t + 3),
        (5, 100, 7),
        (65, 47, 33),
    ];
    for (s, (m, k, n)) in shapes.into_iter().enumerate() {
        check(&gpu, m, k, n, 300 + 2 * s as u64);
    }
}

#[test]
fn larger_random_matrices() {
    let gpu = gpu();
    check(&gpu, 160, 200, 96, 60);
}

#[test]
fn empty_dimensions_and_bad_shapes() {
    let gpu = gpu();
    let a = GpuTensor::zeros(&gpu, &[2, 0]).unwrap();
    let b = GpuTensor::zeros(&gpu, &[0, 3]).unwrap();
    assert_eq!(matmul_tiled(&gpu, &a, &b).unwrap().to_host(), vec![0.0; 6]);
    let a = GpuTensor::zeros(&gpu, &[0, 5]).unwrap();
    let b = GpuTensor::zeros(&gpu, &[5, 4]).unwrap();
    let c = matmul_tiled(&gpu, &a, &b).unwrap();
    assert_eq!(c.shape(), &[0, 4]);
    assert!(c.is_empty());
    let x = GpuTensor::zeros(&gpu, &[2, 3]).unwrap();
    assert!(matches!(
        matmul_tiled(&gpu, &x, &x),
        Err(GpuError::Shape(_))
    ));
}

/// Times both kernels on 1024 x 1024 matrices, checks they agree, and prints the timings.
/// Speed is not asserted: it depends on the GPU.
#[test]
fn tiled_agrees_with_naive_and_is_timed() {
    let gpu = gpu();
    let n = 1024;
    let a = GpuTensor::from_host(&gpu, &random(n * n, 70, -1.0, 1.0), &[n, n]).unwrap();
    let b = GpuTensor::from_host(&gpu, &random(n * n, 71, -1.0, 1.0), &[n, n]).unwrap();

    let time = |f: fn(&Gpu, &GpuTensor, &GpuTensor) -> Result<GpuTensor, GpuError>| {
        f(&gpu, &a, &b).unwrap(); // warm-up: compiles the kernel and wakes the GPU
        gpu.synchronize().unwrap();
        let reps = 5;
        let start = Instant::now();
        let mut out = None;
        for _ in 0..reps {
            out = Some(f(&gpu, &a, &b).unwrap());
        }
        // Launches are asynchronous: wait for the GPU before reading the clock.
        gpu.synchronize().unwrap();
        (
            start.elapsed().as_secs_f64() * 1e3 / reps as f64,
            out.unwrap(),
        )
    };
    let (naive_ms, c_naive) = time(matmul_naive);
    let (tiled_ms, c_tiled) = time(matmul_tiled);
    let gflops = |ms: f64| 2.0 * (n * n * n) as f64 / (ms * 1e6);
    println!(
        "1024x1024 matmul: naive {naive_ms:.3} ms ({:.0} GFLOP/s), tiled {tiled_ms:.3} ms ({:.0} GFLOP/s), speed-up {:.2}x",
        gflops(naive_ms),
        gflops(tiled_ms),
        naive_ms / tiled_ms
    );
    assert_close(
        "tiled vs naive",
        &c_tiled.to_host(),
        &c_naive.to_host(),
        1e-4,
    );
}
