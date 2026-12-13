//! Milestone 2: backpropagation. Run: `cargo test -p rbe-autograd --test m2_backward`

use rbe_autograd::Value;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6 * (1.0 + a.abs().max(b.abs()))
}

/// Central finite difference of `f` at `xs[i]`.
fn numeric_grad(f: &dyn Fn(&[Value]) -> Value, xs: &[f64], i: usize) -> f64 {
    let h = 1e-6;
    let eval = |d: f64| {
        let vals: Vec<Value> = xs
            .iter()
            .enumerate()
            .map(|(j, &x)| Value::new(if j == i { x + d } else { x }))
            .collect();
        f(&vals).data()
    };
    (eval(h) - eval(-h)) / (2.0 * h)
}

fn check_against_finite_differences(f: &dyn Fn(&[Value]) -> Value, xs: &[f64]) {
    let vals: Vec<Value> = xs.iter().map(|&x| Value::new(x)).collect();
    let out = f(&vals);
    out.backward();
    for (i, v) in vals.iter().enumerate() {
        let want = numeric_grad(f, xs, i);
        assert!(
            close(v.grad(), want),
            "input {i}: backward gave {}, finite differences {want}",
            v.grad()
        );
    }
}

#[test]
fn topo_order_puts_parents_first() {
    let a = Value::new(1.0);
    let b = Value::new(2.0);
    let c = &a * &b;
    let d = &c + &a;
    let e = d.tanh();
    let order = e.topo_order();
    assert_eq!(order.len(), 5, "a, b, c, d, e: each node once");
    assert!(order.last().unwrap().ptr_eq(&e));
    let pos = |v: &Value| {
        order
            .iter()
            .position(|o| o.ptr_eq(v))
            .expect("node missing")
    };
    assert!(pos(&a) < pos(&c) && pos(&b) < pos(&c));
    assert!(pos(&c) < pos(&d) && pos(&a) < pos(&d));
    assert!(pos(&d) < pos(&e));
    assert_eq!(a.topo_order().len(), 1);
}

#[test]
fn topo_order_of_a_diamond() {
    // x feeds two branches that join again; x must appear once
    let x = Value::new(0.3);
    let l = x.exp();
    let r = x.tanh();
    let y = &l * &r;
    let order = y.topo_order();
    assert_eq!(order.len(), 4);
    assert!(order[0].ptr_eq(&x));
}

#[test]
fn simple_gradients() {
    let a = Value::new(2.0);
    let b = Value::new(-3.0);
    let c = &(&a * &b) + &a; // c = ab + a
    c.backward();
    assert_eq!(c.grad(), 1.0);
    assert_eq!(a.grad(), -2.0, "∂c/∂a = b + 1");
    assert_eq!(b.grad(), 2.0, "∂c/∂b = a");
}

#[test]
fn same_value_twice() {
    let a = Value::new(3.0);
    let b = &a + &a;
    b.backward();
    assert_eq!(a.grad(), 2.0, "both uses contribute");
    let x = Value::new(3.0);
    let y = &x * &x;
    y.backward();
    assert_eq!(x.grad(), 6.0);
}

#[test]
fn micrograd_neuron() {
    // the neuron from Karpathy's micrograd walkthrough
    let x1 = Value::new(2.0);
    let x2 = Value::new(0.0);
    let w1 = Value::new(-3.0);
    let w2 = Value::new(1.0);
    let b = Value::new(6.881_373_587_019_543);
    let n = &(&(&x1 * &w1) + &(&x2 * &w2)) + &b;
    let o = n.tanh();
    o.backward();
    assert!(close(o.data(), std::f64::consts::FRAC_1_SQRT_2));
    assert!(close(x1.grad(), -1.5));
    assert!(close(w1.grad(), 1.0));
    assert!(close(x2.grad(), 0.5));
    assert!(close(w2.grad(), 0.0));
    assert!(close(b.grad(), 0.5));
    assert!(close(n.grad(), 0.5), "intermediate nodes get gradients too");
}

#[test]
fn against_finite_differences() {
    let f1 = |v: &[Value]| &(&v[0] * &v[1]).tanh() + &(&v[2] / &v[0]);
    check_against_finite_differences(&f1, &[0.7, -1.3, 2.1]);
    let f2 = |v: &[Value]| {
        let s = &(&v[0] - &v[1]).powf(2.0) + &v[2].exp();
        &(&s * &v[0]).relu() + &(-&v[1])
    };
    check_against_finite_differences(&f2, &[1.5, 0.4, -0.2]);
    let f3 = |v: &[Value]| {
        // a deeper graph that reuses intermediate results
        let mut acc = v[0].clone();
        for _ in 0..10 {
            acc = &(&acc * &v[1]).tanh() + &acc;
        }
        &acc / &v[2]
    };
    check_against_finite_differences(&f3, &[0.3, 0.9, 1.7]);
}

#[test]
fn backward_twice_accumulates_into_leaves() {
    let a = Value::new(2.0);
    let b = Value::new(5.0);
    let c = &a * &b;
    let d = &c + 1.0;
    d.backward();
    d.backward();
    assert_eq!(a.grad(), 10.0, "leaves accumulate: 5 + 5");
    assert_eq!(b.grad(), 4.0);
    assert_eq!(
        c.grad(),
        1.0,
        "intermediate gradients are recomputed, not accumulated"
    );
}

#[test]
fn zero_grad_resets_everything() {
    let a = Value::new(2.0);
    let b = Value::new(5.0);
    let c = &a * &b;
    c.backward();
    c.zero_grad();
    assert_eq!((a.grad(), b.grad(), c.grad()), (0.0, 0.0, 0.0));
    c.backward();
    assert_eq!(a.grad(), 5.0);
}

#[test]
fn backward_from_an_intermediate_node() {
    let a = Value::new(2.0);
    let b = &a * 3.0;
    let c = b.exp();
    b.backward();
    assert_eq!(a.grad(), 3.0);
    assert_eq!(c.grad(), 0.0, "nodes downstream of b are untouched");
}

#[test]
fn a_long_chain() {
    let x = Value::new(1.0);
    let mut y = x.clone();
    for _ in 0..2000 {
        y = &y * 1.0005;
    }
    y.backward();
    assert!(close(x.grad(), 1.0005f64.powi(2000)));
}
