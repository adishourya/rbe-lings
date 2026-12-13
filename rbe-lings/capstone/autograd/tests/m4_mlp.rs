//! Milestone 4: layers, SGD, and XOR. Run: `cargo test -p rbe-autograd --test m4_mlp -- --nocapture`

use rbe_autograd::{Linear, Mlp, Rng, Sgd, Tensor, Var, mse};

#[test]
fn rng_is_deterministic() {
    let (mut a, mut b) = (Rng::new(7), Rng::new(7));
    for _ in 0..100 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
    let x = Rng::new(1).uniform(-2.0, 3.0);
    assert!((-2.0..3.0).contains(&x));
}

#[test]
fn linear_init_and_forward() {
    let mut rng = Rng::new(0);
    let l = Linear::new(3, 4, &mut rng);
    assert_eq!(l.weight.shape(), vec![3, 4]);
    assert_eq!(l.bias.shape(), vec![4]);
    assert_eq!(l.bias.data().to_vec(), vec![0.0; 4]);
    let a = (6.0f64 / 7.0).sqrt();
    let w = l.weight.data().to_vec();
    assert!(w.iter().all(|x| (-a..a).contains(x)), "weights in [-a, a)");
    // the weights are the first 12 draws of the generator, in row-major order
    let mut check = Rng::new(0);
    for &x in &w {
        assert!((x - check.uniform(-a, a)).abs() < 1e-15);
    }
    let distinct = w.iter().filter(|&&x| x != w[0]).count();
    assert!(distinct > 0, "random, not constant");

    l.bias
        .set_data(Tensor::from_vec(vec![1.0, 2.0, 3.0, 4.0], &[4]));
    let x = Var::new(Tensor::from_vec(
        vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        &[2, 3],
    ));
    let y = l.forward(&x).data();
    assert_eq!(y.shape(), &[2, 4]);
    // row 0 of x picks row 0 of W, row 1 picks row 1, then the bias is added to each row
    for j in 0..4 {
        assert!((y[[0, j]] - (w[j] + (j + 1) as f64)).abs() < 1e-12);
        assert!((y[[1, j]] - (w[4 + j] + (j + 1) as f64)).abs() < 1e-12);
    }
    let p = l.parameters();
    assert_eq!(p.len(), 2);
    p[0].set_data(Tensor::zeros(&[3, 4]));
    assert_eq!(
        l.weight.data().to_vec(),
        vec![0.0; 12],
        "parameters() returns handles, not copies"
    );
}

#[test]
fn mlp_structure() {
    let mut rng = Rng::new(1);
    let m = Mlp::new(&[2, 5, 3, 1], &mut rng);
    assert_eq!(m.layers.len(), 3);
    assert_eq!(m.layers[1].weight.shape(), vec![5, 3]);
    assert_eq!(m.parameters().len(), 6);
    let x = Var::new(Tensor::zeros(&[7, 2]));
    let y = m.forward(&x);
    assert_eq!(y.shape(), vec![7, 1]);
    assert_eq!(y.op(), "+", "no activation after the last layer");
    // same seed, same network
    let m2 = Mlp::new(&[2, 5, 3, 1], &mut Rng::new(1));
    assert_eq!(m2.layers[2].weight.data(), m.layers[2].weight.data());
}

#[test]
fn mlp_uses_tanh_between_layers() {
    let mut rng = Rng::new(3);
    let m = Mlp::new(&[1, 1, 1], &mut rng);
    m.layers[0]
        .weight
        .set_data(Tensor::from_vec(vec![100.0], &[1, 1]));
    m.layers[1]
        .weight
        .set_data(Tensor::from_vec(vec![1.0], &[1, 1]));
    let x = Var::new(Tensor::from_vec(vec![1.0, -1.0], &[2, 1]));
    let y = m.forward(&x).data().to_vec();
    assert!(
        (y[0] - 1.0).abs() < 1e-9 && (y[1] + 1.0).abs() < 1e-9,
        "tanh(±100) = ±1: {y:?}"
    );
}

#[test]
fn mse_loss() {
    let p = Var::new(Tensor::from_vec(vec![1.0, 2.0, 3.0], &[3, 1]));
    let t = Var::new(Tensor::from_vec(vec![1.0, 0.0, 6.0], &[3, 1]));
    let l = mse(&p, &t);
    assert_eq!(l.data().item(), (0.0 + 4.0 + 9.0) / 3.0);
    l.backward();
    let g = p.grad().unwrap().to_vec();
    let want = [0.0, 4.0 / 3.0, -2.0];
    assert!(
        g.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12),
        "{g:?}"
    );
}

#[test]
fn sgd_step_and_zero_grad() {
    let w = Var::new(Tensor::from_vec(vec![1.0, -1.0], &[2]));
    let untouched = Var::new(Tensor::from_vec(vec![5.0], &[1]));
    let opt = Sgd::new(vec![w.clone(), untouched.clone()], 0.1);
    (&w * &w).sum().backward(); // grad = 2w
    opt.step();
    let v = w.data().to_vec();
    assert!(
        (v[0] - 0.8).abs() < 1e-12 && (v[1] + 0.8).abs() < 1e-12,
        "{v:?}"
    );
    assert_eq!(
        untouched.data().to_vec(),
        vec![5.0],
        "no gradient, no update"
    );
    opt.zero_grad();
    assert!(w.grad().is_none());
    opt.step();
    assert_eq!(
        w.data().to_vec(),
        v,
        "step without gradients changes nothing"
    );
}

#[test]
fn learns_xor() {
    let x = Var::new(Tensor::from_vec(
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0],
        &[4, 2],
    ));
    let y = Var::new(Tensor::from_vec(vec![0.0, 1.0, 1.0, 0.0], &[4, 1]));
    let mut rng = Rng::new(42);
    let model = Mlp::new(&[2, 8, 1], &mut rng);
    let opt = Sgd::new(model.parameters(), 0.2);
    let mut first = None;
    let mut loss = f64::NAN;
    for step in 0..500 {
        opt.zero_grad();
        let l = mse(&model.forward(&x), &y);
        loss = l.data().item();
        first.get_or_insert(loss);
        l.backward();
        opt.step();
        if step % 100 == 0 {
            println!("step {step:3}: loss {loss:.5}");
        }
    }
    println!("final loss {loss:.6}");
    assert!(
        loss < 0.01,
        "loss after 500 steps is {loss} (started at {first:?})"
    );
    let pred = model.forward(&x).data().to_vec();
    for (p, t) in pred.iter().zip([0.0, 1.0, 1.0, 0.0]) {
        assert!((p - t).abs() < 0.25, "predictions {pred:?}");
    }
}
