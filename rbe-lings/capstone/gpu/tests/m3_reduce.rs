//! Milestone 3: a shared-memory tree reduction.
mod common;

use common::{gpu, random};
use rbe_gpu::GpuTensor;
use rbe_gpu::cudarc::driver::{LaunchConfig, PushKernelArg};
use rbe_gpu::reduce::{self, REDUCE, REDUCE_BLOCK};

/// The exact sum, in f64, as a reference.
fn cpu_sum(x: &[f32]) -> f64 {
    x.iter().map(|&v| v as f64).sum()
}

fn gpu_sum(gpu: &rbe_gpu::Gpu, x: &[f32]) -> f32 {
    let t = GpuTensor::from_host(gpu, x, &[x.len()]).unwrap();
    reduce::sum(gpu, &t).unwrap()
}

#[test]
fn block_size_is_a_power_of_two() {
    assert!(REDUCE_BLOCK.is_power_of_two() && (32..=1024).contains(&REDUCE_BLOCK));
}

#[test]
fn small_sums_are_exact() {
    let gpu = gpu();
    assert_eq!(gpu_sum(&gpu, &[]), 0.0);
    assert_eq!(gpu_sum(&gpu, &[5.0]), 5.0);
    assert_eq!(gpu_sum(&gpu, &[1.0, 2.0, 3.0]), 6.0);
    assert_eq!(gpu_sum(&gpu, &[-1.5, 1.5, 4.0]), 4.0);
}

#[test]
fn every_size_near_block_boundaries() {
    let gpu = gpu();
    // Small integers add exactly in f32 (up to 2^24), whatever the order, so these must be exact.
    let b = REDUCE_BLOCK as usize;
    for n in [
        2,
        3,
        7,
        b - 1,
        b,
        b + 1,
        2 * b - 1,
        2 * b + 1,
        b * b - 1,
        b * b,
        b * b + 1,
        100_003,
    ] {
        let x: Vec<f32> = (0..n).map(|i| (i % 7) as f32 - 3.0).collect();
        assert_eq!(gpu_sum(&gpu, &x) as f64, cpu_sum(&x), "n = {n}");
    }
}

#[test]
fn ones_exactly() {
    let gpu = gpu();
    let n = (1 << 20) + 7;
    assert_eq!(gpu_sum(&gpu, &vec![1.0; n]), n as f32);
}

#[test]
fn a_million_random_values() {
    let gpu = gpu();
    let x = random(1_000_000, 7, 0.0, 1.0);
    let exact = cpu_sum(&x);
    let got = gpu_sum(&gpu, &x) as f64;
    // Float addition isn't associative: the tree adds in another order than a loop does, so
    // allow a relative error (a tree of f32 adds is accurate to about log2(n) * 2^-24).
    let rel = (got - exact).abs() / exact;
    assert!(
        rel < 1e-5,
        "sum = {got}, expected {exact} (relative error {rel:e})"
    );
}

#[test]
fn mixed_signs() {
    let gpu = gpu();
    let x = random(300_001, 8, -1.0, 1.0);
    let exact = cpu_sum(&x);
    let scale: f64 = x.iter().map(|v| v.abs() as f64).sum();
    let got = gpu_sum(&gpu, &x) as f64;
    assert!(
        (got - exact).abs() <= 1e-5 * scale,
        "sum = {got}, expected {exact}"
    );
}

#[test]
fn the_input_is_not_modified() {
    let gpu = gpu();
    let x = random(5000, 9, -1.0, 1.0);
    let t = GpuTensor::from_host(&gpu, &x, &[50, 100]).unwrap();
    reduce::sum(&gpu, &t).unwrap();
    assert_eq!(t.to_host(), x);
}

/// One launch of `block_sum`, checked block by block, with two block sizes: the kernel must use
/// `blockDim.x`, not a hard-coded size.
#[test]
fn block_sum_kernel_contract() {
    let gpu = gpu();
    let f = gpu.function(REDUCE, "block_sum").unwrap();
    let n: u32 = 1000;
    let x: Vec<f32> = (0..n).map(|i| (i % 11) as f32).collect();
    let tx = GpuTensor::from_host(&gpu, &x, &[n as usize]).unwrap();
    for block in [64u32, 128, 256] {
        let blocks = n.div_ceil(block);
        let mut partial = GpuTensor::from_host(
            &gpu,
            &vec![-1.0; blocks as usize + 1],
            &[blocks as usize + 1],
        )
        .unwrap();
        let cfg = LaunchConfig {
            grid_dim: (blocks, 1, 1),
            block_dim: (block, 1, 1),
            shared_mem_bytes: block * 4,
        };
        let mut launch = gpu.stream().launch_builder(&f);
        launch.arg(tx.data()).arg(partial.data_mut()).arg(&n);
        // SAFETY: block_sum(const float*, float*, unsigned int) with n inputs, one output per
        // block and one float of shared memory per thread.
        unsafe { launch.launch(cfg) }.unwrap();
        let got = partial.to_host();
        for (b, chunk) in x.chunks(block as usize).enumerate() {
            let expected: f32 = chunk.iter().sum();
            assert_eq!(got[b], expected, "block size {block}: partial[{b}]");
        }
        assert_eq!(
            got[blocks as usize], -1.0,
            "block size {block}: wrote past the last block"
        );
    }
}
