//! Milestone 1: the GPU handle and tensors in device memory.
mod common;

use common::{gpu, random};
use rbe_gpu::{GpuError, GpuTensor};

#[test]
fn opens_the_device() {
    let gpu = gpu();
    let name = gpu.name().expect("name");
    assert!(!name.trim().is_empty(), "the device name is empty");
    let (major, minor) = gpu.compute_capability().expect("compute capability");
    assert!(
        (3..=20).contains(&major) && minor < 10,
        "implausible compute capability {major}.{minor}"
    );
    println!("device: {name}, compute capability {major}.{minor}");
}

#[test]
fn two_handles_coexist() {
    let a = gpu();
    let b = gpu();
    assert_eq!(a.name().unwrap(), b.name().unwrap());
    // Both are the same device's primary context, so a tensor made through one can be read
    // through the other's stream after synchronizing.
    let t = GpuTensor::from_host(&a, &[1.0, 2.0], &[2]).unwrap();
    b.synchronize().unwrap();
    assert_eq!(t.to_host(), vec![1.0, 2.0]);
}

#[test]
fn round_trip_keeps_values_and_shape() {
    let gpu = gpu();
    let data: Vec<f32> = (0..24).map(|i| i as f32 * 0.5 - 3.0).collect();
    let t = GpuTensor::from_host(&gpu, &data, &[2, 3, 4]).unwrap();
    assert_eq!(t.shape(), &[2, 3, 4]);
    assert_eq!(t.len(), 24);
    assert!(!t.is_empty());
    assert_eq!(t.to_host(), data);
    // Reading twice gives the same data: to_host copies, it doesn't move.
    assert_eq!(t.to_host(), data);
}

#[test]
fn special_values_survive() {
    let gpu = gpu();
    let data = [
        f32::INFINITY,
        f32::NEG_INFINITY,
        -0.0,
        f32::MIN_POSITIVE,
        f32::MAX,
    ];
    let back = GpuTensor::from_host(&gpu, &data, &[5]).unwrap().to_host();
    for (b, d) in back.iter().zip(&data) {
        assert_eq!(b.to_bits(), d.to_bits(), "{d} changed into {b}");
    }
    let nan = GpuTensor::from_host(&gpu, &[f32::NAN], &[1])
        .unwrap()
        .to_host();
    assert!(nan[0].is_nan());
}

#[test]
fn a_million_elements() {
    let gpu = gpu();
    let data = random(1 << 20, 1, -1.0, 1.0);
    let t = GpuTensor::from_host(&gpu, &data, &[1024, 1024]).unwrap();
    assert_eq!(t.to_host(), data);
}

#[test]
fn scalar_and_empty_tensors() {
    let gpu = gpu();
    let s = GpuTensor::from_host(&gpu, &[42.0], &[]).unwrap();
    assert_eq!(s.shape(), &[] as &[usize]);
    assert_eq!(s.len(), 1);
    assert_eq!(s.to_host(), vec![42.0]);

    let e = GpuTensor::from_host(&gpu, &[], &[3, 0]).unwrap();
    assert_eq!(e.shape(), &[3, 0]);
    assert!(e.is_empty());
    assert_eq!(e.to_host(), Vec::<f32>::new());
}

#[test]
fn wrong_length_is_a_shape_error() {
    let gpu = gpu();
    for (data, shape) in [
        (&[1.0, 2.0, 3.0][..], &[2, 2][..]),
        (&[1.0, 2.0][..], &[][..]),
        (&[][..], &[1][..]),
        (&[1.0; 7][..], &[2, 3][..]),
    ] {
        match GpuTensor::from_host(&gpu, data, shape) {
            Err(GpuError::Shape(_)) => {}
            other => {
                panic!("from_host({data:?}, {shape:?}) should be a Shape error, got {other:?}")
            }
        }
    }
}

#[test]
fn zeros_are_zero() {
    let gpu = gpu();
    let z = GpuTensor::zeros(&gpu, &[3, 5]).unwrap();
    assert_eq!(z.shape(), &[3, 5]);
    assert_eq!(z.to_host(), vec![0.0; 15]);
    let big = GpuTensor::zeros(&gpu, &[1 << 18]).unwrap();
    assert!(big.to_host().iter().all(|&v| v == 0.0));
    let empty = GpuTensor::zeros(&gpu, &[0]).unwrap();
    assert!(empty.is_empty());
}

#[test]
fn reshape_is_metadata_only() {
    let gpu = gpu();
    let data: Vec<f32> = (0..12).map(|i| i as f32).collect();
    let t = GpuTensor::from_host(&gpu, &data, &[3, 4]).unwrap();
    let t = t.reshape(&[2, 6]).unwrap();
    assert_eq!(t.shape(), &[2, 6]);
    assert_eq!(t.to_host(), data);
    let t = t.reshape(&[12]).unwrap();
    assert_eq!(t.shape(), &[12]);
    match t.reshape(&[5, 2]) {
        Err(GpuError::Shape(_)) => {}
        other => panic!("reshaping 12 elements to [5, 2] should fail, got {other:?}"),
    }
}
