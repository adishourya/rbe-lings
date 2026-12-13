//! Milestone 1: the `Value` graph. Run: `cargo test -p rbe-autograd --test m1_value`

use rbe_autograd::Value;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn leaves() {
    let a = Value::new(3.0);
    assert_eq!(a.data(), 3.0);
    assert_eq!(a.grad(), 0.0);
    assert_eq!(a.op(), "");
    assert!(a.parents().is_empty());
    assert!(a.local_grads().is_empty());
    a.set_data(-1.5);
    assert_eq!(a.data(), -1.5);
}

#[test]
fn clones_share_the_node() {
    let a = Value::new(1.0);
    let b = a.clone();
    assert!(a.ptr_eq(&b));
    b.set_data(5.0);
    assert_eq!(a.data(), 5.0, "a clone is a second handle to the same node");
    assert!(!a.ptr_eq(&Value::new(5.0)));
}

#[test]
fn binary_ops_forward_and_graph() {
    let a = Value::new(2.0);
    let b = Value::new(-3.0);
    let cases: [(Value, f64, &str, [f64; 2]); 4] = [
        (&a + &b, -1.0, "+", [1.0, 1.0]),
        (&a - &b, 5.0, "-", [1.0, -1.0]),
        (&a * &b, -6.0, "*", [-3.0, 2.0]),
        (&a / &b, -2.0 / 3.0, "/", [-1.0 / 3.0, -2.0 / 9.0]),
    ];
    for (c, data, op, locals) in cases {
        assert!(close(c.data(), data), "{op}: data {} want {data}", c.data());
        assert_eq!(c.op(), op);
        let parents = c.parents();
        assert_eq!(parents.len(), 2, "{op}");
        assert!(
            parents[0].ptr_eq(&a),
            "{op}: first parent is the left operand"
        );
        assert!(
            parents[1].ptr_eq(&b),
            "{op}: second parent is the right operand"
        );
        let got = c.local_grads();
        assert!(
            close(got[0], locals[0]) && close(got[1], locals[1]),
            "{op}: {got:?} want {locals:?}"
        );
        assert_eq!(c.grad(), 0.0);
    }
}

#[test]
fn unary_ops() {
    let x = Value::new(0.5);
    let checks: [(Value, &str, f64, f64); 5] = [
        (-&x, "neg", -0.5, -1.0),
        (x.powf(3.0), "powf", 0.125, 0.75),
        (x.exp(), "exp", 0.5f64.exp(), 0.5f64.exp()),
        (x.tanh(), "tanh", 0.5f64.tanh(), 1.0 - 0.5f64.tanh().powi(2)),
        (x.relu(), "relu", 0.5, 1.0),
    ];
    for (v, op, data, local) in checks {
        assert_eq!(v.op(), op);
        assert!(close(v.data(), data), "{op}: {} want {data}", v.data());
        assert_eq!(v.parents().len(), 1, "{op}");
        assert!(v.parents()[0].ptr_eq(&x), "{op}");
        assert!(
            close(v.local_grads()[0], local),
            "{op}: local {:?} want {local}",
            v.local_grads()
        );
    }
    let n = Value::new(-2.0).relu();
    assert_eq!(n.data(), 0.0);
    assert_eq!(n.local_grads(), vec![0.0]);
    assert_eq!(
        Value::new(0.0).relu().local_grads(),
        vec![0.0],
        "relu'(0) is 0 by convention"
    );
}

#[test]
fn scalars_and_owned_values() {
    let a = Value::new(4.0);
    assert_eq!((&a + 1.0).data(), 5.0);
    assert_eq!((2.0 * &a).data(), 8.0);
    assert_eq!((1.0 - &a).data(), -3.0);
    assert_eq!((&a / 2.0).data(), 2.0);
    assert_eq!((a.clone() * a.clone()).data(), 16.0);
    let c = &a * 3.0;
    assert_eq!(c.parents().len(), 2, "the f64 became a leaf");
    assert_eq!(c.parents()[1].data(), 3.0);
}

#[test]
fn shared_subexpressions() {
    // d = a*b + a: `a` is used twice, and both uses point at the same node
    let a = Value::new(2.0);
    let b = Value::new(5.0);
    let ab = &a * &b;
    let d = &ab + &a;
    assert_eq!(d.data(), 12.0);
    assert!(d.parents()[0].ptr_eq(&ab));
    assert!(d.parents()[1].ptr_eq(&a));
    assert!(ab.parents()[0].ptr_eq(&a));
    let sq = &a * &a;
    assert_eq!(sq.local_grads(), vec![2.0, 2.0]);
    assert!(sq.parents()[0].ptr_eq(&sq.parents()[1]));
}

#[test]
fn forward_values_are_computed_eagerly() {
    let a = Value::new(1.0);
    let b = &a + 1.0;
    a.set_data(100.0);
    assert_eq!(b.data(), 2.0, "b was computed when it was built");
}

#[test]
fn debug_output() {
    let s = format!("{:?}", &Value::new(1.5) * &Value::new(2.0));
    assert!(s.contains('3') && s.contains('*'), "{s}");
}
