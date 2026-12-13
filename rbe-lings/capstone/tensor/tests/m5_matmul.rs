//! Milestone 5: matrix multiplication. Run: `cargo test -p rbe-tensor --test m5_matmul -- --nocapture`
//! to see the timings (build with `--release` for meaningful ones).

use std::time::Instant;

use rbe_tensor::Tensor;

/// A tiny deterministic generator so the test needs no dependencies.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) % 19) as i64 - 9
    }

    fn matrix(&mut self, m: usize, n: usize) -> Tensor<i64> {
        Tensor::from_vec((0..m * n).map(|_| self.next()).collect(), &[m, n])
    }
}

/// Integer matrices make every method's result exactly comparable.
fn reference(a: &Tensor<i64>, b: &Tensor<i64>) -> Vec<i64> {
    let (m, k, n) = (a.shape()[0], a.shape()[1], b.shape()[1]);
    let mut out = vec![0; m * n];
    for i in 0..m {
        for j in 0..n {
            out[i * n + j] = (0..k).map(|p| a[[i, p]] * b[[p, j]]).sum();
        }
    }
    out
}

fn check_all(a: &Tensor<i64>, b: &Tensor<i64>) {
    let want = reference(a, b);
    let shape = [a.shape()[0], b.shape()[1]];
    for (name, got) in [
        ("matmul_naive", a.matmul_naive(b)),
        ("matmul_ikj", a.matmul_ikj(b)),
        ("matmul_par", a.matmul_par(b)),
        ("matmul", a.matmul(b)),
    ] {
        assert_eq!(
            got.shape(),
            &shape,
            "{name} shape for {:?} × {:?}",
            a.shape(),
            b.shape()
        );
        assert_eq!(
            got.to_vec(),
            want,
            "{name} for {:?} × {:?}",
            a.shape(),
            b.shape()
        );
    }
}

#[test]
fn small_known_product() {
    let a = Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]);
    let b = Tensor::from_vec(vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0], &[3, 2]);
    let want = vec![58.0, 64.0, 139.0, 154.0];
    assert_eq!(a.matmul_naive(&b).to_vec(), want);
    assert_eq!(a.matmul_ikj(&b).to_vec(), want);
    assert_eq!(a.matmul_par(&b).to_vec(), want);
    assert_eq!(a.matmul(&b).to_vec(), want);
    let a32 = a.map(|x| x as f32);
    let b32 = b.map(|x| x as f32);
    assert_eq!(a32.matmul(&b32).to_vec(), vec![58.0f32, 64.0, 139.0, 154.0]);
}

#[test]
fn identity() {
    let mut rng = Lcg(1);
    let a = rng.matrix(5, 5);
    let mut eye = vec![0i64; 25];
    for i in 0..5 {
        eye[i * 6] = 1;
    }
    let eye = Tensor::from_vec(eye, &[5, 5]);
    assert_eq!(a.matmul(&eye), a);
    assert_eq!(eye.matmul(&a), a);
}

#[test]
fn many_shapes() {
    let mut rng = Lcg(42);
    for &(m, k, n) in &[
        (1, 1, 1),
        (1, 7, 1),
        (7, 1, 7),
        (3, 5, 2),
        (2, 5, 3),
        (1, 16, 9),
        (9, 16, 1),
        (17, 13, 11),
        (32, 32, 32),
    ] {
        let a = rng.matrix(m, k);
        let b = rng.matrix(k, n);
        check_all(&a, &b);
    }
}

#[test]
fn empty_dimensions() {
    let a = Tensor::<i64>::zeros(&[3, 0]);
    let b = Tensor::<i64>::zeros(&[0, 4]);
    check_all(&a, &b); // 3×0 · 0×4 is a 3×4 matrix of zeros
    let c = Tensor::<i64>::zeros(&[0, 2]);
    let d = Tensor::<i64>::zeros(&[2, 5]);
    check_all(&c, &d);
    check_all(&d.t(), &c.t());
}

#[test]
fn views_as_operands() {
    let mut rng = Lcg(7);
    let a = rng.matrix(6, 4);
    let b = rng.matrix(6, 5);
    // aᵀ · b, with aᵀ a non-contiguous view
    check_all(&a.t(), &b);
    // a sub-block of a bigger matrix
    let big = rng.matrix(10, 10);
    check_all(
        &big.narrow(0, 2, 4).narrow(1, 3, 5),
        &big.narrow(0, 1, 5).narrow(1, 0, 3),
    );
    // a broadcast operand (stride 0)
    let row = rng.matrix(1, 3).broadcast_to(&[4, 3]);
    check_all(&row, &rng.matrix(3, 2));
    // matmul doesn't mind a transposed rhs either
    let c = rng.matrix(5, 6);
    check_all(&a.t(), &c.t());
}

#[test]
fn big_enough_to_go_parallel() {
    let mut rng = Lcg(3);
    let a = rng.matrix(80, 70);
    let b = rng.matrix(70, 60);
    check_all(&a, &b);
}

#[test]
fn floats_agree_with_the_naive_version() {
    let mut rng = Lcg(9);
    let a = rng.matrix(33, 21).map(|x| x as f64 / 7.0);
    let b = rng.matrix(21, 17).map(|x| x as f64 / 3.0);
    let want = a.matmul_naive(&b).to_vec();
    for got in [a.matmul_ikj(&b), a.matmul_par(&b), a.matmul(&b)] {
        for (x, y) in got.to_vec().iter().zip(&want) {
            assert!((x - y).abs() < 1e-9, "{x} vs {y}");
        }
    }
}

#[test]
#[should_panic(expected = "shape mismatch")]
fn inner_dimensions_must_agree() {
    Tensor::<f32>::zeros(&[2, 3]).matmul(&Tensor::<f32>::zeros(&[2, 3]));
}

#[test]
#[should_panic(expected = "2-D")]
fn only_matrices() {
    Tensor::<f32>::zeros(&[2, 3, 4]).matmul(&Tensor::<f32>::zeros(&[4, 2]));
}

#[test]
#[should_panic(expected = "shape mismatch")]
fn naive_checks_shapes_too() {
    Tensor::<i64>::zeros(&[2, 3]).matmul_naive(&Tensor::<i64>::zeros(&[4, 3]));
}

#[test]
fn timings() {
    let n = 128;
    let mut rng = Lcg(5);
    let a = rng.matrix(n, n).map(|x| x as f32);
    let b = rng.matrix(n, n).map(|x| x as f32);
    let mut results = Vec::new();
    for (name, f) in [
        (
            "naive",
            Tensor::matmul_naive as fn(&Tensor<f32>, &Tensor<f32>) -> Tensor<f32>,
        ),
        ("ikj", Tensor::matmul_ikj),
        ("par", Tensor::matmul_par),
    ] {
        let start = Instant::now();
        let r = f(&a, &b);
        println!("{name:>6}: {n}×{n} in {:?}", start.elapsed());
        results.push(r.to_vec());
    }
    assert_eq!(results[0], results[1]);
    assert_eq!(results[0], results[2]);
}
