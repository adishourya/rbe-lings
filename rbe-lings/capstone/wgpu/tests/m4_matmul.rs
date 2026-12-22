//! Milestone 4: matrix multiplication, naive and tiled. (Run with `-- --nocapture` to see the
//! timings.)
mod common;

use common::{assert_close, gpu, random};
use rbe_wgpu::matmul::{TILE, matmul_naive, matmul_tiled};
use rbe_wgpu::{Gpu, GpuError, GpuTensor};
use std::time::Instant;

type Matmul = fn(&Gpu, &GpuTensor, &GpuTensor) -> Result<GpuTensor, GpuError>;
const BOTH: [(&str, Matmul); 2] = [("naive", matmul_naive), ("tiled", matmul_tiled)];

fn cpu_matmul(a: &[f32], b: &[f32], m: usize, k: usize, n: usize) -> Vec<f32> {
    let mut c = vec![0.0f32; m * n];
    for i in 0..m {
        for j in 0..n {
            let products = (0..k).map(|p| a[i * k + p] as f64 * b[p * n + j] as f64);
            c[i * n + j] = products.sum::<f64>() as f32;
        }
    }
    c
}

#[test]
fn a_small_known_product() {
    let gpu = gpu();
    let a = GpuTensor::from_host(&gpu, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]).unwrap();
    let b = GpuTensor::from_host(&gpu, &[7.0, 8.0, 9.0, 10.0, 11.0, 12.0], &[3, 2]).unwrap();
    for (name, matmul) in BOTH {
        let c = matmul(&gpu, &a, &b).unwrap();
        assert_eq!(c.shape(), &[2, 2], "{name}");
        assert_eq!(c.to_host(&gpu), [58.0, 64.0, 139.0, 154.0], "{name}");
    }
}

#[test]
fn shapes_around_tile_edges() {
    let gpu = gpu();
    let t = TILE as usize;
    let shapes = [
        (t, t, t),
        (t - 1, t + 1, t),
        (t + 1, t - 1, t + 1),
        (1, 1, 1),
        (1, 3 * t + 5, 1),
        (2 * t + 3, 1, 2 * t + 3),
        (65, 47, 33),
        (120, 100, 96),
    ];
    for (seed, (m, k, n)) in (0..).zip(shapes) {
        let a = random(m * k, 2 * seed, -1.0, 1.0);
        let b = random(k * n, 2 * seed + 1, -1.0, 1.0);
        let ta = GpuTensor::from_host(&gpu, &a, &[m, k]).unwrap();
        let tb = GpuTensor::from_host(&gpu, &b, &[k, n]).unwrap();
        let expected = cpu_matmul(&a, &b, m, k, n);
        for (name, matmul) in BOTH {
            let c = matmul(&gpu, &ta, &tb).unwrap();
            let what = format!("{name} ({m} x {k}) @ ({k} x {n})");
            assert_eq!(c.shape(), &[m, n], "{what}");
            assert_close(&what, &c.to_host(&gpu), &expected, 1e-4);
        }
    }
}

#[test]
fn empty_and_mismatched_shapes() {
    let gpu = gpu();
    let zeros = |shape: &[usize]| GpuTensor::zeros(&gpu, shape).unwrap();
    for (name, matmul) in BOTH {
        let c = matmul(&gpu, &zeros(&[2, 0]), &zeros(&[0, 3])).unwrap();
        assert_eq!(c.to_host(&gpu), [0.0; 6], "{name}");
        let c = matmul(&gpu, &zeros(&[0, 5]), &zeros(&[5, 4])).unwrap();
        assert_eq!(c.shape(), &[0, 4], "{name}");
        for (a, b) in [
            (zeros(&[2, 3]), zeros(&[2, 3])),
            (zeros(&[4]), zeros(&[4, 1])),
        ] {
            let result = matmul(&gpu, &a, &b);
            assert!(matches!(result, Err(GpuError::Shape(_))), "{name}");
        }
    }
}

/// Times both kernels and checks that they agree. Speed isn't asserted: it depends on the GPU, and
/// on a software driver the tiled one may well be slower.
#[test]
fn timed() {
    let gpu = gpu();
    let n = if gpu.is_software() { 256 } else { 1024 };
    let a = GpuTensor::from_host(&gpu, &random(n * n, 70, -1.0, 1.0), &[n, n]).unwrap();
    let b = GpuTensor::from_host(&gpu, &random(n * n, 71, -1.0, 1.0), &[n, n]).unwrap();
    println!("{n} x {n} on {}", gpu.name());
    let results = BOTH.map(|(name, matmul)| {
        matmul(&gpu, &a, &b).unwrap(); // the first run also compiles the kernel
        gpu.synchronize();
        let start = Instant::now();
        let c = matmul(&gpu, &a, &b).unwrap();
        // A dispatch returns at once: wait for the GPU before reading the clock.
        gpu.synchronize();
        println!("{name}: {:.2} ms", start.elapsed().as_secs_f64() * 1e3);
        c.to_host(&gpu)
    });
    assert_close("tiled vs naive", &results[1], &results[0], 1e-3);
}
