//! Milestone 2: the first kernels, elementwise add, scale and relu.
mod common;

use common::{gpu, random};
use rbe_gpu::cudarc::driver::{LaunchConfig, PushKernelArg};
use rbe_gpu::ops::{self, BLOCK_1D, ELEMENTWISE, launch_1d};
use rbe_gpu::{GpuError, GpuTensor};

/// Sizes around block boundaries, where off-by-one errors live.
const SIZES: [usize; 9] = [1, 2, 31, 255, 256, 257, 1000, 4096, (1 << 20) + 3];

#[test]
fn launch_config_covers_n_with_the_fewest_blocks() {
    assert!(
        BLOCK_1D.is_multiple_of(32) && BLOCK_1D <= 1024,
        "BLOCK_1D must be a multiple of 32, <= 1024"
    );
    for n in [
        1usize,
        2,
        255,
        256,
        257,
        511,
        512,
        513,
        1_000_000,
        (1 << 24) + 1,
    ] {
        let cfg = launch_1d(n);
        assert_eq!(cfg.block_dim, (BLOCK_1D, 1, 1), "n = {n}");
        assert_eq!(cfg.shared_mem_bytes, 0, "n = {n}");
        let (blocks, gy, gz) = cfg.grid_dim;
        assert_eq!((gy, gz), (1, 1), "n = {n}");
        let threads = blocks as usize * BLOCK_1D as usize;
        assert!(
            threads >= n,
            "n = {n}: {threads} threads don't cover every element"
        );
        assert!(
            threads - (BLOCK_1D as usize) < n,
            "n = {n}: {blocks} blocks is more than needed"
        );
    }
    assert_eq!(launch_1d(0).grid_dim.0, 0);
}

#[test]
fn add_matches_the_cpu() {
    let gpu = gpu();
    for (s, &n) in SIZES.iter().enumerate() {
        let a = random(n, 10 + s as u64, -100.0, 100.0);
        let b = random(n, 20 + s as u64, -100.0, 100.0);
        let ta = GpuTensor::from_host(&gpu, &a, &[n]).unwrap();
        let tb = GpuTensor::from_host(&gpu, &b, &[n]).unwrap();
        let c = ops::add(&gpu, &ta, &tb).unwrap();
        assert_eq!(c.shape(), &[n]);
        let expected: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
        // One IEEE addition per element: the GPU gives exactly the CPU's answer.
        assert_eq!(c.to_host(), expected, "add with n = {n}");
    }
}

#[test]
fn add_keeps_the_shape_and_leaves_inputs_alone() {
    let gpu = gpu();
    let a: Vec<f32> = (0..6).map(|i| i as f32).collect();
    let b = vec![10.0; 6];
    let ta = GpuTensor::from_host(&gpu, &a, &[2, 3]).unwrap();
    let tb = GpuTensor::from_host(&gpu, &b, &[2, 3]).unwrap();
    let c = ops::add(&gpu, &ta, &tb).unwrap();
    assert_eq!(c.shape(), &[2, 3]);
    assert_eq!(c.to_host(), vec![10.0, 11.0, 12.0, 13.0, 14.0, 15.0]);
    assert_eq!(ta.to_host(), a);
    assert_eq!(tb.to_host(), b);
    // Chaining: the output of one kernel is the input of the next.
    let d = ops::add(&gpu, &c, &c).unwrap();
    assert_eq!(d.to_host(), vec![20.0, 22.0, 24.0, 26.0, 28.0, 30.0]);
}

#[test]
fn add_rejects_different_shapes() {
    let gpu = gpu();
    let a = GpuTensor::zeros(&gpu, &[2, 3]).unwrap();
    let b = GpuTensor::zeros(&gpu, &[3, 2]).unwrap();
    let c = GpuTensor::zeros(&gpu, &[6]).unwrap();
    assert!(matches!(ops::add(&gpu, &a, &b), Err(GpuError::Shape(_))));
    assert!(matches!(ops::add(&gpu, &a, &c), Err(GpuError::Shape(_))));
}

#[test]
fn scale_matches_the_cpu() {
    let gpu = gpu();
    for (s, &n) in SIZES.iter().enumerate() {
        let x = random(n, 30 + s as u64, -10.0, 10.0);
        let t = GpuTensor::from_host(&gpu, &x, &[n]).unwrap();
        for alpha in [2.5f32, -1.0, 0.0] {
            let y = ops::scale(&gpu, &t, alpha).unwrap();
            let expected: Vec<f32> = x.iter().map(|v| alpha * v).collect();
            assert_eq!(y.to_host(), expected, "scale by {alpha} with n = {n}");
        }
    }
}

#[test]
fn relu_matches_the_cpu() {
    let gpu = gpu();
    for (s, &n) in SIZES.iter().enumerate() {
        let x = random(n, 40 + s as u64, -1.0, 1.0);
        let t = GpuTensor::from_host(&gpu, &x, &[n]).unwrap();
        let y = ops::relu(&gpu, &t).unwrap();
        let expected: Vec<f32> = x.iter().map(|v| v.max(0.0)).collect();
        assert_eq!(y.to_host(), expected, "relu with n = {n}");
    }
}

#[test]
fn empty_tensors_launch_nothing() {
    let gpu = gpu();
    let e = GpuTensor::from_host(&gpu, &[], &[0, 4]).unwrap();
    assert!(ops::add(&gpu, &e, &e).unwrap().is_empty());
    assert_eq!(ops::scale(&gpu, &e, 3.0).unwrap().shape(), &[0, 4]);
    assert!(ops::relu(&gpu, &e).unwrap().is_empty());
}

/// Launches a kernel with more threads than elements, on buffers longer than `n`, and checks
/// that nothing past `n` was written: the bounds check in the kernel.
#[test]
fn kernels_check_their_bounds() {
    let gpu = gpu();
    let len = 1024;
    let n: u32 = 700;
    let cfg = LaunchConfig {
        grid_dim: (4, 1, 1),
        block_dim: (256, 1, 1),
        shared_mem_bytes: 0,
    };
    let a = GpuTensor::from_host(&gpu, &vec![1.0; len], &[len]).unwrap();
    let b = GpuTensor::from_host(&gpu, &vec![2.0; len], &[len]).unwrap();

    for kernel in ["add", "scale", "relu"] {
        let mut out = GpuTensor::from_host(&gpu, &vec![-7.0; len], &[len]).unwrap();
        let f = gpu.function(ELEMENTWISE, kernel).unwrap();
        let alpha = 3.0f32;
        let mut launch = gpu.stream().launch_builder(&f);
        match kernel {
            "add" => launch.arg(a.data()).arg(b.data()),
            "scale" => launch.arg(a.data()).arg(&alpha),
            _ => launch.arg(a.data()),
        };
        launch.arg(out.data_mut()).arg(&n);
        // SAFETY: the arguments match the kernels' documented signatures, and the buffers hold
        // `len >= n` floats.
        unsafe { launch.launch(cfg) }.unwrap();
        let got = out.to_host();
        let expected = match kernel {
            "add" => 3.0,
            "scale" => 3.0,
            _ => 1.0,
        };
        assert!(
            got[..n as usize].iter().all(|&v| v == expected),
            "{kernel}: wrong values below n"
        );
        assert!(
            got[n as usize..].iter().all(|&v| v == -7.0),
            "{kernel}: wrote past n = {n} (missing `if (i < n)`?)"
        );
    }
}
