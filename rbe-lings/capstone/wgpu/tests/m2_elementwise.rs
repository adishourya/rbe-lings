//! Milestone 2: elementwise kernels.
mod common;

use common::{assert_close, gpu, random};
use rbe_wgpu::ops::{self, GROUP, UNARY, groups_1d};
use rbe_wgpu::{GpuError, GpuTensor};

/// Sizes around the edges of a workgroup.
const SIZES: [usize; 8] = [0, 1, 2, 255, 256, 257, 1000, 100_003];

#[test]
fn as_few_workgroups_as_possible() {
    let gpu = gpu();
    for (n, groups) in [(0, 0), (1, 1), (256, 1), (257, 2), (1000, 4)] {
        assert_eq!(groups_1d(&gpu, n).unwrap(), [groups, 1, 1], "n = {n}");
    }
    let too_many = u32::MAX as usize;
    let most = gpu.device().limits().max_compute_workgroups_per_dimension;
    if u32::MAX.div_ceil(GROUP) > most {
        assert!(matches!(
            groups_1d(&gpu, too_many),
            Err(GpuError::TooLarge(_))
        ));
    }
}

#[test]
fn add_matches_the_cpu() {
    let gpu = gpu();
    for n in SIZES {
        let (a, b) = (random(n, 1, -9.0, 9.0), random(n, 2, -9.0, 9.0));
        let ta = GpuTensor::from_host(&gpu, &a, &[n]).unwrap();
        let tb = GpuTensor::from_host(&gpu, &b, &[n]).unwrap();
        let expected: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
        let got = ops::add(&gpu, &ta, &tb).unwrap();
        assert_close(
            &format!("add, n = {n}"),
            &got.to_host(&gpu),
            &expected,
            1e-6,
        );
    }
}

#[test]
fn scale_and_relu_match_the_cpu() {
    let gpu = gpu();
    for n in SIZES {
        let x = random(n, 3, -9.0, 9.0);
        let t = GpuTensor::from_host(&gpu, &x, &[n]).unwrap();
        let scaled: Vec<f32> = x.iter().map(|v| -2.5 * v).collect();
        let got = ops::scale(&gpu, &t, -2.5).unwrap();
        assert_close(
            &format!("scale, n = {n}"),
            &got.to_host(&gpu),
            &scaled,
            1e-6,
        );
        let positive: Vec<f32> = x.iter().map(|v| v.max(0.0)).collect();
        let got = ops::relu(&gpu, &t).unwrap();
        assert_close(
            &format!("relu, n = {n}"),
            &got.to_host(&gpu),
            &positive,
            0.0,
        );
    }
}

#[test]
fn shapes_are_kept_and_checked() {
    let gpu = gpu();
    let a = GpuTensor::from_host(&gpu, &[1.0, -2.0, 3.0, -4.0], &[2, 2]).unwrap();
    let b = GpuTensor::zeros(&gpu, &[4]).unwrap();
    assert!(matches!(ops::add(&gpu, &a, &b), Err(GpuError::Shape(_))));
    let twice = ops::add(&gpu, &a, &a).unwrap();
    assert_eq!(twice.shape(), &[2, 2]);
    assert_eq!(twice.to_host(&gpu), [2.0, -4.0, 6.0, -8.0]);
    assert_eq!(ops::relu(&gpu, &a).unwrap().shape(), &[2, 2]);
    assert_eq!(a.to_host(&gpu), [1.0, -2.0, 3.0, -4.0], "the input changed");
}

/// Kernels submitted one after another see each other's results, with no waiting in between.
#[test]
fn operations_chain_on_the_gpu() {
    let gpu = gpu();
    let x = GpuTensor::from_host(&gpu, &[-1.0, 0.5, 2.0], &[3]).unwrap();
    let y = ops::relu(&gpu, &ops::scale(&gpu, &x, 2.0).unwrap()).unwrap();
    let z = ops::add(&gpu, &y, &x).unwrap();
    assert_eq!(z.to_host(&gpu), [-1.0, 1.5, 6.0]);
}

/// The bounds check: a kernel told that n is 3 must leave the rest of the output alone.
#[test]
fn nothing_is_written_past_n() {
    let gpu = gpu();
    let x = GpuTensor::from_host(&gpu, &[1.0; 8], &[8]).unwrap();
    let out = GpuTensor::from_host(&gpu, &[7.0; 8], &[8]).unwrap();
    let kernel = gpu.kernel(UNARY, "relu", 1).unwrap();
    gpu.dispatch(
        &kernel,
        [3, 0, 0, 0],
        &[x.buffer()],
        out.buffer(),
        [1, 1, 1],
    );
    assert_eq!(out.to_host(&gpu), [1.0, 1.0, 1.0, 7.0, 7.0, 7.0, 7.0, 7.0]);
}
