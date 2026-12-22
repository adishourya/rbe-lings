//! Milestone 5: rbe-tensor tensors on the GPU.
mod common;

use common::{assert_close, gpu, random};
use rbe_tensor::Tensor;
use rbe_wgpu::GpuTensor;
use rbe_wgpu::interop::matmul_on_gpu;

#[test]
fn round_trip_keeps_values_and_shape() {
    let gpu = gpu();
    let t = Tensor::from_vec(random(24, 1, -1.0, 1.0), &[2, 3, 4]);
    let back = GpuTensor::from_tensor(&gpu, &t).unwrap().to_tensor(&gpu);
    assert_eq!(back.shape(), &[2, 3, 4]);
    assert_eq!(back.to_vec(), t.to_vec());
}

#[test]
fn views_upload_in_logical_order() {
    let gpu = gpu();
    let t = Tensor::from_vec((0..6).map(|x| x as f32).collect(), &[2, 3]);
    // [[0, 3], [1, 4], [2, 5]]: a transposed view shares the buffer [0, 1, 2, 3, 4, 5].
    let tt = t.t();
    let g = GpuTensor::from_tensor(&gpu, &tt).unwrap();
    assert_eq!(g.shape(), &[3, 2]);
    assert_eq!(g.to_host(&gpu), vec![0.0, 3.0, 1.0, 4.0, 2.0, 5.0]);
    // A narrowed view starting part-way into the buffer.
    let row = t.narrow(0, 1, 1);
    assert_eq!(
        GpuTensor::from_tensor(&gpu, &row).unwrap().to_host(&gpu),
        vec![3.0, 4.0, 5.0]
    );
}

#[test]
fn matmul_on_gpu_matches_the_cpu() {
    let gpu = gpu();
    let a = Tensor::from_vec(random(37 * 50, 2, -1.0, 1.0), &[37, 50]);
    let b = Tensor::from_vec(random(50 * 29, 3, -1.0, 1.0), &[50, 29]);
    let gpu_result = matmul_on_gpu(&gpu, &a, &b).unwrap();
    let cpu_result = a.matmul(&b);
    assert_eq!(gpu_result.shape(), &[37, 29]);
    assert_close(
        "matmul_on_gpu",
        &gpu_result.to_vec(),
        &cpu_result.to_vec(),
        1e-4,
    );
}

#[test]
fn matmul_on_gpu_with_a_transposed_operand() {
    let gpu = gpu();
    let a = Tensor::from_vec(random(20 * 16, 4, -1.0, 1.0), &[20, 16]);
    let b = Tensor::from_vec(random(18 * 16, 5, -1.0, 1.0), &[18, 16]);
    // a @ b^T, where b^T is a view, not a copy.
    let got = matmul_on_gpu(&gpu, &a, &b.t()).unwrap();
    let expected = a.matmul(&b.t().contiguous());
    assert_close("a @ b^T", &got.to_vec(), &expected.to_vec(), 1e-4);
}

#[test]
fn shape_errors_come_back_as_errors() {
    let gpu = gpu();
    let a = Tensor::<f32>::zeros(&[2, 3]);
    let b = Tensor::<f32>::zeros(&[4, 5]);
    assert!(matmul_on_gpu(&gpu, &a, &b).is_err());
}
