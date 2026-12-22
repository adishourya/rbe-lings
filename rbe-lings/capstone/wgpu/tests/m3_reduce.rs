//! Milestone 3: a tree reduction in workgroup memory.
mod common;

use common::{gpu, random};
use rbe_wgpu::ops::GROUP;
use rbe_wgpu::reduce::{REDUCE, sum};
use rbe_wgpu::{Gpu, GpuTensor};

/// The sum in f64, as a reference.
fn cpu_sum(x: &[f32]) -> f64 {
    x.iter().map(|&v| v as f64).sum()
}

fn gpu_sum(gpu: &Gpu, x: &[f32]) -> f32 {
    sum(gpu, &GpuTensor::from_host(gpu, x, &[x.len()]).unwrap()).unwrap()
}

#[test]
fn every_size_near_workgroup_edges() {
    let gpu = gpu();
    let g = GROUP as usize;
    // Small whole numbers add exactly in f32, whatever the order, so these must be exact.
    for n in [
        0,
        1,
        2,
        3,
        7,
        g - 1,
        g,
        g + 1,
        2 * g + 1,
        g * g - 1,
        g * g,
        g * g + 1,
        100_003,
    ] {
        let x: Vec<f32> = (0..n).map(|i| (i % 7) as f32 - 3.0).collect();
        assert_eq!(gpu_sum(&gpu, &x) as f64, cpu_sum(&x), "n = {n}");
    }
}

#[test]
fn a_million_random_values() {
    let gpu = gpu();
    let x = random(1_000_000, 7, 0.0, 1.0);
    let (got, expected) = (gpu_sum(&gpu, &x) as f64, cpu_sum(&x));
    // Float addition isn't associative: a tree adds in another order than a loop, so allow a
    // small relative error.
    let error = (got - expected).abs() / expected;
    assert!(error < 1e-5, "sum = {got}, expected {expected}");
}

#[test]
fn the_input_is_not_modified() {
    let gpu = gpu();
    let x = random(5000, 9, -1.0, 1.0);
    let t = GpuTensor::from_host(&gpu, &x, &[50, 100]).unwrap();
    sum(&gpu, &t).unwrap();
    assert_eq!(t.to_host(&gpu), x);
}

/// One run of the kernel, checked workgroup by workgroup.
#[test]
fn each_workgroup_writes_its_own_sum() {
    let gpu = gpu();
    let x: Vec<f32> = (0..1000).map(|i| (i % 11) as f32).collect();
    let t = GpuTensor::from_host(&gpu, &x, &[1000]).unwrap();
    let out = GpuTensor::from_host(&gpu, &[-1.0; 5], &[5]).unwrap();
    let kernel = gpu.kernel(REDUCE, "group_sum", 1).unwrap();
    gpu.dispatch(
        &kernel,
        [1000, 0, 0, 0],
        &[t.buffer()],
        out.buffer(),
        [4, 1, 1],
    );
    let mut expected: Vec<f32> = x.chunks(GROUP as usize).map(|c| c.iter().sum()).collect();
    expected.push(-1.0); // there is no fifth workgroup
    assert_eq!(out.to_host(&gpu), expected);
}
