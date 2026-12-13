//! Milestone 6: one `Backend` trait, a CPU and a CUDA implementation, and one computation run on
//! both.
mod common;

use common::{assert_close, gpu, random};
use rbe_gpu::GpuError;
use rbe_gpu::backend::{Backend, Cpu, CpuTensor, Cuda};

fn cuda() -> Cuda {
    drop(gpu()); // fails with the setup message if CUDA is missing
    Cuda::new().unwrap()
}

/// The output of [`mlp`]: values, shape, and their sum.
type MlpOut = (Vec<f32>, Vec<usize>, f32);

/// A two-layer perceptron's forward pass, `0.5 * relu(x @ w1 + bias) @ w2`, plus the sum of the
/// output, written once for every backend.
fn mlp<B: Backend>(be: &B, seed: u64) -> Result<MlpOut, GpuError> {
    let (batch, inp, hidden, out) = (33, 20, 50, 10);
    let x = be.tensor(&random(batch * inp, seed, -1.0, 1.0), &[batch, inp])?;
    let w1 = be.tensor(&random(inp * hidden, seed + 1, -0.5, 0.5), &[inp, hidden])?;
    let bias = be.tensor(
        &random(batch * hidden, seed + 2, -0.1, 0.1),
        &[batch, hidden],
    )?;
    let w2 = be.tensor(&random(hidden * out, seed + 3, -0.5, 0.5), &[hidden, out])?;
    let h = be.relu(&be.add(&be.matmul(&x, &w1)?, &bias)?)?;
    let y = be.scale(&be.matmul(&h, &w2)?, 0.5)?;
    let total = be.sum(&y)?;
    Ok((be.to_host(&y), be.shape(&y).to_vec(), total))
}

#[test]
fn names() {
    assert_eq!(Cpu.name(), "cpu");
    assert_eq!(cuda().name(), "cuda");
}

#[test]
fn cpu_backend_basics() {
    let a = Cpu.tensor(&[1.0, -2.0, 3.0, -4.0], &[2, 2]).unwrap();
    assert_eq!(Cpu.shape(&a), &[2, 2]);
    assert_eq!(Cpu.to_host(&a), vec![1.0, -2.0, 3.0, -4.0]);
    assert_eq!(Cpu.add(&a, &a).unwrap().data, vec![2.0, -4.0, 6.0, -8.0]);
    assert_eq!(
        Cpu.scale(&a, -0.5).unwrap().data,
        vec![-0.5, 1.0, -1.5, 2.0]
    );
    assert_eq!(Cpu.relu(&a).unwrap().data, vec![1.0, 0.0, 3.0, 0.0]);
    assert_eq!(
        Cpu.matmul(&a, &a).unwrap(),
        CpuTensor {
            data: vec![-5.0, 6.0, -9.0, 10.0],
            shape: vec![2, 2]
        }
    );
    assert_eq!(Cpu.sum(&a).unwrap(), -2.0);
    let r = Cpu
        .tensor(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3])
        .unwrap();
    let c = Cpu
        .tensor(&[1.0, 0.0, 0.0, 1.0, 1.0, 1.0], &[3, 2])
        .unwrap();
    assert_eq!(Cpu.matmul(&r, &c).unwrap().data, vec![4.0, 5.0, 10.0, 11.0]);
    assert_eq!(Cpu.matmul(&r, &c).unwrap().shape, vec![2, 2]);
}

/// Both backends must reject the same bad input.
fn rejects_bad_shapes<B: Backend>(be: &B) {
    let name = be.name();
    assert!(
        matches!(be.tensor(&[1.0; 5], &[2, 3]), Err(GpuError::Shape(_))),
        "{name}: 5 values in a [2, 3] tensor"
    );
    let a = be.tensor(&[0.0; 6], &[2, 3]).unwrap();
    let b = be.tensor(&[0.0; 6], &[3, 2]).unwrap();
    assert!(
        matches!(be.add(&a, &b), Err(GpuError::Shape(_))),
        "{name}: add [2,3] + [3,2]"
    );
    assert!(
        matches!(be.matmul(&a, &a), Err(GpuError::Shape(_))),
        "{name}: matmul [2,3] @ [2,3]"
    );
    let v = be.tensor(&[0.0; 3], &[3]).unwrap();
    assert!(
        matches!(be.matmul(&a, &v), Err(GpuError::Shape(_))),
        "{name}: matmul [2,3] @ [3]"
    );
}

#[test]
fn both_backends_reject_bad_shapes() {
    rejects_bad_shapes(&Cpu);
    rejects_bad_shapes(&cuda());
}

#[test]
fn each_op_agrees() {
    let cuda = cuda();
    let x = random(1000, 5, -2.0, 2.0);
    let y = random(1000, 6, -2.0, 2.0);
    let (cx, cy) = (
        Cpu.tensor(&x, &[10, 100]).unwrap(),
        Cpu.tensor(&y, &[10, 100]).unwrap(),
    );
    let (gx, gy) = (
        cuda.tensor(&x, &[10, 100]).unwrap(),
        cuda.tensor(&y, &[10, 100]).unwrap(),
    );
    assert_eq!(
        cuda.to_host(&cuda.add(&gx, &gy).unwrap()),
        Cpu.add(&cx, &cy).unwrap().data
    );
    assert_eq!(
        cuda.to_host(&cuda.scale(&gx, 1.5).unwrap()),
        Cpu.scale(&cx, 1.5).unwrap().data
    );
    assert_eq!(
        cuda.to_host(&cuda.relu(&gx).unwrap()),
        Cpu.relu(&cx).unwrap().data
    );
    let gt = cuda.tensor(&y, &[100, 10]).unwrap();
    let ct = Cpu.tensor(&y, &[100, 10]).unwrap();
    let gm = cuda.matmul(&gx, &gt).unwrap();
    assert_eq!(cuda.shape(&gm), &[10, 10]);
    assert_close(
        "matmul",
        &cuda.to_host(&gm),
        &Cpu.matmul(&cx, &ct).unwrap().data,
        1e-4,
    );
    let (gs, cs) = (cuda.sum(&gx).unwrap(), Cpu.sum(&cx).unwrap());
    assert!((gs - cs).abs() < 1e-3, "sum: cuda {gs}, cpu {cs}");
}

#[test]
fn one_computation_two_backends() {
    let cuda = cuda();
    let (cpu_y, cpu_shape, cpu_sum) = mlp(&Cpu, 1).unwrap();
    let (gpu_y, gpu_shape, gpu_sum) = mlp(&cuda, 1).unwrap();
    assert_eq!(cpu_shape, vec![33, 10]);
    assert_eq!(gpu_shape, cpu_shape);
    assert_close("mlp output", &gpu_y, &cpu_y, 1e-4);
    assert!(
        (gpu_sum - cpu_sum).abs() <= 1e-3 * (1.0 + cpu_sum.abs()),
        "sum of the output: cuda {gpu_sum}, cpu {cpu_sum}"
    );
    // The output isn't trivially zero: relu let some values through.
    assert!(cpu_y.iter().any(|&v| v != 0.0));
}

#[test]
fn one_generic_fn_two_instances() {
    // `mlp` is monomorphised once per backend: two separate functions from one source.
    let run_cpu: fn(&Cpu, u64) -> Result<MlpOut, GpuError> = mlp::<Cpu>;
    let run_cuda: fn(&Cuda, u64) -> Result<MlpOut, GpuError> = mlp::<Cuda>;
    let cuda = cuda();
    for seed in [10, 20] {
        let (a, _, _) = run_cpu(&Cpu, seed).unwrap();
        let (b, _, _) = run_cuda(&cuda, seed).unwrap();
        assert_close(&format!("mlp seed {seed}"), &b, &a, 1e-4);
    }
}
