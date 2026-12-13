//! Helpers shared by the milestone tests.
#![allow(dead_code)]

use rbe_gpu::{Gpu, check_cuda};

/// Opens the GPU, or fails the test with a message saying what is missing and where to read
/// about the setup (gpu/README.md).
pub fn gpu() -> Gpu {
    if let Err(e) = check_cuda() {
        panic!("{e}");
    }
    Gpu::new().unwrap_or_else(|e| panic!("Gpu::new() failed: {e}"))
}

/// Deterministic pseudo-random floats in [lo, hi) (xorshift64*).
pub fn random(n: usize, seed: u64, lo: f32, hi: f32) -> Vec<f32> {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..n)
        .map(|_| {
            s ^= s >> 12;
            s ^= s << 25;
            s ^= s >> 27;
            let bits = s.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40; // 24 random bits
            lo + (hi - lo) * (bits as f32 / (1u64 << 24) as f32)
        })
        .collect()
}

/// Asserts that every element is within `tol * (1 + |expected|)` of the expected value.
pub fn assert_close(what: &str, got: &[f32], expected: &[f32], tol: f32) {
    assert_eq!(
        got.len(),
        expected.len(),
        "{what}: wrong number of elements"
    );
    for (i, (g, e)) in got.iter().zip(expected).enumerate() {
        assert!(
            (g - e).abs() <= tol * (1.0 + e.abs()),
            "{what}: element {i} is {g}, expected {e}"
        );
    }
}
