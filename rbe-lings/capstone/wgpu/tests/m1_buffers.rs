//! Milestone 1: open the GPU, and keep tensors in its memory.
mod common;

use common::{gpu, random};
use rbe_wgpu::{GpuError, GpuTensor};

#[test]
fn opens_the_gpu() {
    let gpu = gpu();
    println!("running on {}", gpu.name());
    if gpu.is_software() {
        println!("(a software driver: your kernels run on the CPU)");
    }
}

#[test]
fn there_and_back() {
    let gpu = gpu();
    let data = random(1000, 1, -1.0, 1.0);
    let t = GpuTensor::from_host(&gpu, &data, &[10, 100]).unwrap();
    assert_eq!(t.shape(), &[10, 100]);
    assert_eq!(t.to_host(&gpu), data);
    assert_eq!(t.to_host(&gpu), data, "reading twice must work");
}

#[test]
fn zeros_scalars_and_empty_tensors() {
    let gpu = gpu();
    let z = GpuTensor::zeros(&gpu, &[3, 4]).unwrap();
    assert_eq!(z.to_host(&gpu), vec![0.0; 12]);
    let scalar = GpuTensor::from_host(&gpu, &[2.5], &[]).unwrap();
    assert_eq!(scalar.to_host(&gpu), vec![2.5]);
    let empty = GpuTensor::from_host(&gpu, &[], &[0, 7]).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.to_host(&gpu), Vec::<f32>::new());
}

#[test]
fn the_length_must_match_the_shape() {
    let gpu = gpu();
    let e = GpuTensor::from_host(&gpu, &[1.0, 2.0, 3.0], &[2, 2]).unwrap_err();
    assert!(matches!(e, GpuError::Shape(_)), "{e:?}");
}

#[test]
fn reshape_keeps_the_data() {
    let gpu = gpu();
    let data: Vec<f32> = (0..12).map(|x| x as f32).collect();
    let t = GpuTensor::from_host(&gpu, &data, &[3, 4]).unwrap();
    let t = t.reshape(&[2, 6]).unwrap();
    assert_eq!(t.shape(), &[2, 6]);
    assert_eq!(t.to_host(&gpu), data);
    assert!(matches!(t.reshape(&[5]), Err(GpuError::Shape(_))));
}
