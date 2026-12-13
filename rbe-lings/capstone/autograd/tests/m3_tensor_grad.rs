//! Milestone 3: tensor-valued variables. Run: `cargo test -p rbe-autograd --test m3_tensor_grad`
//!
//! Every gradient is checked against central finite differences: nudge one input element by ±h,
//! rerun the forward pass, and compare the slope with what `backward()` computed.

use rbe_autograd::{Tensor, Var, unbroadcast};

/// Deterministic, irregular test data in roughly [-1, 1].
fn data(shape: &[usize], seed: u64) -> Tensor<f64> {
    let n: usize = shape.iter().product();
    let v = (0..n)
        .map(|i| (((i as u64 + 1) * 2_654_435_761 + seed * 40_503) % 2000) as f64 / 1000.0 - 1.0)
        .collect();
    Tensor::from_vec(v, shape)
}

fn gradcheck(f: &dyn Fn(&[Var]) -> Var, inputs: &[Tensor<f64>]) {
    let vars: Vec<Var> = inputs.iter().map(|t| Var::new(t.clone())).collect();
    let out = f(&vars);
    assert_eq!(
        out.shape().iter().product::<usize>(),
        1,
        "gradcheck needs a scalar output"
    );
    out.backward();
    let h = 1e-6;
    for (k, input) in inputs.iter().enumerate() {
        let grad = vars[k]
            .grad()
            .unwrap_or_else(|| panic!("input {k} got no gradient"));
        assert_eq!(
            grad.shape(),
            input.shape(),
            "input {k}: gradient has the wrong shape"
        );
        let base = input.to_vec();
        for (i, &g) in grad.to_vec().iter().enumerate() {
            let eval = |d: f64| {
                let mut nudged = base.clone();
                nudged[i] += d;
                let vars: Vec<Var> = inputs
                    .iter()
                    .enumerate()
                    .map(|(j, t)| {
                        Var::new(if j == k {
                            Tensor::from_vec(nudged.clone(), t.shape())
                        } else {
                            t.clone()
                        })
                    })
                    .collect();
                f(&vars).data().item()
            };
            let want = (eval(h) - eval(-h)) / (2.0 * h);
            assert!(
                (g - want).abs() < 1e-5 * (1.0 + want.abs()),
                "input {k}, element {i}: backward {g}, finite differences {want}"
            );
        }
    }
}

#[test]
fn unbroadcast_sums_copies() {
    let g = Tensor::full(&[2, 3], 1.0);
    assert_eq!(unbroadcast(&g, &[2, 3]), g);
    assert_eq!(unbroadcast(&g, &[3]).to_vec(), vec![2.0; 3]);
    let col = unbroadcast(&g, &[2, 1]);
    assert_eq!(col.shape(), &[2, 1]);
    assert_eq!(col.to_vec(), vec![3.0; 2]);
    let all = unbroadcast(&g, &[]);
    assert_eq!(all.shape(), &[] as &[usize]);
    assert_eq!(all.item(), 6.0);
    let r = unbroadcast(&data(&[4, 2, 3], 1), &[2, 1]);
    assert_eq!(r.shape(), &[2, 1]);
    let x = data(&[4, 2, 3], 1);
    let want = x.sum_axis(0, false).sum_axis(1, true);
    assert_eq!(r.to_vec(), want.to_vec());
}

#[test]
fn forward_values() {
    let a = Var::new(Tensor::from_vec(vec![1.0, -2.0, 3.0, -4.0], &[2, 2]));
    let b = Var::new(Tensor::from_vec(vec![0.5, 2.0], &[2]));
    assert_eq!((&a + &b).data().to_vec(), vec![1.5, 0.0, 3.5, -2.0]);
    assert_eq!((&a - &b).data().to_vec(), vec![0.5, -4.0, 2.5, -6.0]);
    assert_eq!((&a * &b).data().to_vec(), vec![0.5, -4.0, 1.5, -8.0]);
    assert_eq!(a.relu().data().to_vec(), vec![1.0, 0.0, 3.0, 0.0]);
    assert_eq!(a.sum().data().item(), -2.0);
    assert_eq!(a.sum().shape(), Vec::<usize>::new());
    assert_eq!(a.mean().data().item(), -0.5);
    assert_eq!(a.matmul(&a).data().to_vec(), vec![-5.0, 6.0, -9.0, 10.0]);
    assert!((a.tanh().data().to_vec()[0] - 1f64.tanh()).abs() < 1e-15);
    assert_eq!((&a * &b).op(), "*");
    assert_eq!(a.matmul(&a).op(), "matmul");
    assert_eq!(a.op(), "");
}

#[test]
fn grad_of_sum_and_mean() {
    let x = Var::new(data(&[2, 3], 2));
    x.sum().backward();
    assert_eq!(x.grad().unwrap().to_vec(), vec![1.0; 6]);
    let y = Var::new(data(&[4], 3));
    y.mean().backward();
    assert_eq!(y.grad().unwrap().to_vec(), vec![0.25; 4]);
}

#[test]
fn grad_add_sub_mul() {
    gradcheck(
        &|v| (&v[0] + &v[1]).sum(),
        &[data(&[2, 3], 1), data(&[2, 3], 2)],
    );
    gradcheck(
        &|v| (&v[0] - &v[1]).sum(),
        &[data(&[2, 3], 1), data(&[2, 3], 2)],
    );
    gradcheck(
        &|v| (&v[0] * &v[1]).sum(),
        &[data(&[2, 3], 1), data(&[2, 3], 2)],
    );
    // weight the output so every element's gradient differs
    let w = data(&[3, 2], 9);
    gradcheck(
        &|v| (&(&v[0] * &v[1]) * &Var::new(w.clone())).sum(),
        &[data(&[3, 2], 4), data(&[3, 2], 5)],
    );
}

#[test]
fn grad_with_broadcasting() {
    let w = data(&[3, 4], 7);
    let weighted = move |x: Var| (&x * &Var::new(w.clone())).sum();
    let wc = weighted.clone();
    gradcheck(
        &move |v| wc(&v[0] + &v[1]),
        &[data(&[3, 4], 1), data(&[4], 2)],
    );
    let wc = weighted.clone();
    gradcheck(
        &move |v| wc(&v[0] - &v[1]),
        &[data(&[3, 1], 3), data(&[3, 4], 4)],
    );
    let wc = weighted.clone();
    gradcheck(
        &move |v| wc(&v[0] * &v[1]),
        &[data(&[1, 4], 5), data(&[3, 1], 6)],
    );
    gradcheck(
        &move |v| weighted(&v[0] * &v[1]),
        &[data(&[3, 4], 8), data(&[], 9)],
    );
}

#[test]
fn grad_matmul() {
    gradcheck(
        &|v| v[0].matmul(&v[1]).sum(),
        &[data(&[2, 3], 1), data(&[3, 4], 2)],
    );
    let w = data(&[3, 2], 5);
    gradcheck(
        &move |v| (&v[0].matmul(&v[1]) * &Var::new(w.clone())).sum(),
        &[data(&[3, 5], 3), data(&[5, 2], 4)],
    );
    gradcheck(&|v| v[0].matmul(&v[0]).mean(), &[data(&[3, 3], 6)]);
}

#[test]
fn grad_relu_and_tanh() {
    // values away from 0, where relu isn't differentiable
    let x = Tensor::from_vec(vec![0.5, -0.7, 1.2, -0.1, 0.3, -1.5], &[2, 3]);
    let w = data(&[2, 3], 1);
    let wc = w.clone();
    gradcheck(
        &move |v| (&v[0].relu() * &Var::new(wc.clone())).sum(),
        std::slice::from_ref(&x),
    );
    gradcheck(&move |v| (&v[0].tanh() * &Var::new(w.clone())).sum(), &[x]);
}

#[test]
fn grad_of_a_small_network() {
    // tanh(x·W1 + b1)·W2 + b2, squared error: everything of milestone 4 at once
    let f = |v: &[Var]| {
        let h = (&v[0].matmul(&v[1]) + &v[2]).tanh();
        let out = &h.matmul(&v[3]) + &v[4];
        let d = &out - &Var::new(Tensor::from_vec(vec![0.0, 1.0, 1.0, 0.0], &[4, 1]));
        (&d * &d).mean()
    };
    gradcheck(
        &f,
        &[
            data(&[4, 2], 1),
            data(&[2, 3], 2),
            data(&[3], 3),
            data(&[3, 1], 4),
            data(&[1], 5),
        ],
    );
}

#[test]
fn a_var_used_twice_accumulates() {
    let x = Var::new(Tensor::from_vec(vec![1.0, 2.0, 3.0], &[3]));
    let y = (&x + &x).sum();
    y.backward();
    assert_eq!(x.grad().unwrap().to_vec(), vec![2.0; 3]);
    gradcheck(
        &|v| (&(&v[0] * &v[0]) + &v[0].tanh()).sum(),
        &[data(&[3], 1)],
    );
}

#[test]
fn backward_twice_accumulates_and_zero_grad_clears() {
    let x = Var::new(Tensor::from_vec(vec![1.0, 2.0], &[2]));
    let h = &x * &x;
    let y = h.sum();
    y.backward();
    y.backward();
    assert_eq!(
        x.grad().unwrap().to_vec(),
        vec![4.0, 8.0],
        "leaves accumulate: 2x + 2x"
    );
    assert_eq!(
        h.grad().unwrap().to_vec(),
        vec![1.0, 1.0],
        "intermediates are recomputed"
    );
    x.zero_grad();
    assert!(x.grad().is_none());
    y.backward();
    assert_eq!(x.grad().unwrap().to_vec(), vec![2.0, 4.0]);
}

#[test]
#[should_panic(expected = "single-element")]
fn backward_needs_a_scalar() {
    Var::new(Tensor::full(&[2, 2], 1.0)).relu().backward();
}
