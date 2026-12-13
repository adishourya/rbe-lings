//! Milestone 3: tensor-valued variables.
//!
//! A `Var` is the tensor version of `Value`. The local derivative of a tensor operation isn't a
//! number anymore (it would be a huge Jacobian matrix), so each node stores a *backward
//! closure* instead: given ∂L/∂out, it returns ∂L/∂parent for each parent. That closure is the
//! vector-Jacobian product, computed without ever building the Jacobian.

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt;
use std::ops::{Add, Mul, Sub};
use std::rc::Rc;

use rbe_tensor::Tensor;

/// Maps ∂L/∂out to ∂L/∂parent, one tensor per parent, each of the parent's shape.
type BackwardFn = Box<dyn Fn(&Tensor<f64>) -> Vec<Tensor<f64>>>;

/// One node of the graph. Given.
pub(crate) struct VarNode {
    pub(crate) data: Tensor<f64>,
    /// `None` until a `backward()` reaches this node.
    pub(crate) grad: Option<Tensor<f64>>,
    pub(crate) op: &'static str,
    pub(crate) parents: Vec<Var>,
    /// `None` for a leaf.
    pub(crate) backward_fn: Option<BackwardFn>,
}

/// A handle to a tensor-valued node; cloning shares the node, as with `Value`.
#[derive(Clone)]
pub struct Var(pub(crate) Rc<RefCell<VarNode>>);

/// Sums `grad` down to `shape`: the gradient of a broadcast.
///
/// If `x` of shape `shape` was broadcast to `grad.shape()` in the forward pass, each element of
/// `x` was used several times, so its gradient is the sum of the gradients of all its copies:
/// sum away the extra leading axes, then sum (keeping the axis) every axis where `shape` has
/// size 1 but `grad` doesn't. Returns `grad` unchanged if the shapes already match.
///
/// `unbroadcast(&ones([2, 3]), &[3])` is `[2, 2, 2]`; `unbroadcast(&ones([2, 3]), &[2, 1])` is
/// `[[3], [3]]`. Panics if `shape` doesn't broadcast to `grad.shape()`.
pub fn unbroadcast(grad: &Tensor<f64>, shape: &[usize]) -> Tensor<f64> {
    assert!(
        shape.len() <= grad.ndim(),
        "unbroadcast: {shape:?} has more axes than {:?}",
        grad.shape()
    );
    let mut g = grad.clone();
    while g.ndim() > shape.len() {
        g = g.sum_axis(0, false);
    }
    for (axis, &size) in shape.iter().enumerate() {
        if size == 1 && g.shape()[axis] != 1 {
            g = g.sum_axis(axis, true);
        }
    }
    assert_eq!(
        g.shape(),
        shape,
        "unbroadcast: {shape:?} doesn't broadcast to {:?}",
        grad.shape()
    );
    g
}

impl Var {
    /// A leaf (an input or a parameter). Given.
    pub fn new(data: Tensor<f64>) -> Var {
        Var(Rc::new(RefCell::new(VarNode {
            data,
            grad: None,
            op: "",
            parents: Vec::new(),
            backward_fn: None,
        })))
    }

    /// A node computed by `op` from `parents`. Given.
    pub(crate) fn from_op(
        data: Tensor<f64>,
        op: &'static str,
        parents: Vec<Var>,
        backward_fn: BackwardFn,
    ) -> Var {
        Var(Rc::new(RefCell::new(VarNode {
            data,
            grad: None,
            op,
            parents,
            backward_fn: Some(backward_fn),
        })))
    }

    /// The forward value (a cheap clone: tensors share their buffer). Given.
    pub fn data(&self) -> Tensor<f64> {
        self.0.borrow().data.clone()
    }

    /// The gradient from the last `backward()`, if one reached this node. Given.
    pub fn grad(&self) -> Option<Tensor<f64>> {
        self.0.borrow().grad.clone()
    }

    /// Replaces the forward value (an optimizer step). Given.
    pub fn set_data(&self, data: Tensor<f64>) {
        self.0.borrow_mut().data = data;
    }

    /// Clears this node's gradient. Given.
    pub fn zero_grad(&self) {
        self.0.borrow_mut().grad = None;
    }

    /// The shape of the forward value. Given.
    pub fn shape(&self) -> Vec<usize> {
        self.0.borrow().data.shape().to_vec()
    }

    /// The label of the operation that made this node (`""` for a leaf). Given.
    pub fn op(&self) -> &'static str {
        self.0.borrow().op
    }

    /// Every node `self` depends on, parents before children, `self` last: the same algorithm
    /// as `Value::topo_order`. Given.
    pub fn topo_order(&self) -> Vec<Var> {
        let mut order = Vec::new();
        let mut visited = HashSet::new();
        let mut stack = vec![(self.clone(), false)];
        while let Some((node, parents_done)) = stack.pop() {
            if parents_done {
                order.push(node);
                continue;
            }
            if !visited.insert(node.0.as_ptr()) {
                continue;
            }
            stack.push((node.clone(), true));
            for parent in node.0.borrow().parents.iter() {
                if !visited.contains(&parent.0.as_ptr()) {
                    stack.push((parent.clone(), false));
                }
            }
        }
        order
    }

    /// Backpropagation from a one-element output (a loss).
    ///
    /// Panics with "backward needs a single-element output" otherwise. Clears the gradients of
    /// all non-leaf nodes, seeds `self` with ones, then in reverse topological order calls
    /// each node's backward closure with its gradient and *adds* the results into the parents'
    /// gradients (a parent whose gradient is `None` just takes the result). Leaves keep
    /// accumulating across calls, as with `Value`.
    pub fn backward(&self) {
        assert_eq!(
            self.0.borrow().data.numel(),
            1,
            "backward needs a single-element output, got shape {:?}",
            self.shape()
        );
        let order = self.topo_order();
        for node in &order {
            let mut n = node.0.borrow_mut();
            if n.backward_fn.is_some() {
                n.grad = None;
            }
        }
        let seed = Tensor::full(&self.shape(), 1.0);
        self.0.borrow_mut().grad = Some(seed);
        for node in order.iter().rev() {
            // Compute everything while `node` is borrowed, then let go of it before the
            // parents are borrowed mutably.
            let (parents, grads) = {
                let n = node.0.borrow();
                let (Some(f), Some(g)) = (&n.backward_fn, &n.grad) else {
                    continue;
                };
                (n.parents.clone(), f(g))
            };
            for (parent, g) in parents.iter().zip(grads) {
                let mut p = parent.0.borrow_mut();
                debug_assert_eq!(g.shape(), p.data.shape(), "gradient of {}", node.op());
                p.grad = Some(match p.grad.take() {
                    Some(old) => &old + &g,
                    None => g,
                });
            }
        }
    }

    /// Matrix product of two 2-D variables: op `"matmul"`.
    ///
    /// For `out = a·b`: ∂L/∂a = g·bᵀ and ∂L/∂b = aᵀ·g (check the shapes: they're the only ones
    /// that fit).
    pub fn matmul(&self, rhs: &Var) -> Var {
        let (a, b) = (self.data(), rhs.data());
        let out = a.matmul(&b);
        Var::from_op(
            out,
            "matmul",
            vec![self.clone(), rhs.clone()],
            Box::new(move |g| vec![g.matmul(&b.t()), a.t().matmul(g)]),
        )
    }

    /// max(x, 0) elementwise: op `"relu"`. The gradient passes where x > 0 and is 0 elsewhere.
    pub fn relu(&self) -> Var {
        let x = self.data();
        let mask = x.map(|v| if v > 0.0 { 1.0 } else { 0.0 });
        Var::from_op(
            x.map(|v| v.max(0.0)),
            "relu",
            vec![self.clone()],
            Box::new(move |g| vec![g * &mask]),
        )
    }

    /// tanh elementwise: op `"tanh"`, derivative 1 − tanh².
    pub fn tanh(&self) -> Var {
        let y = self.data().map(f64::tanh);
        // Keep the output, not the input: the derivative is cheapest written in terms of it.
        let dy = y.map(|t| 1.0 - t * t);
        Var::from_op(
            y,
            "tanh",
            vec![self.clone()],
            Box::new(move |g| vec![g * &dy]),
        )
    }

    /// The sum of all elements, as a 0-d tensor: op `"sum"`. Every input element gets the
    /// output's gradient.
    pub fn sum(&self) -> Var {
        let x = self.data();
        let shape = self.shape();
        Var::from_op(
            Tensor::scalar(x.sum()),
            "sum",
            vec![self.clone()],
            Box::new(move |g| vec![Tensor::full(&shape, g.item())]),
        )
    }

    /// The mean of all elements, as a 0-d tensor: op `"mean"`. Each input element gets
    /// 1/numel of the output's gradient.
    pub fn mean(&self) -> Var {
        let x = self.data();
        let shape = self.shape();
        let n = x.numel() as f64;
        Var::from_op(
            Tensor::scalar(x.mean()),
            "mean",
            vec![self.clone()],
            Box::new(move |g| vec![Tensor::full(&shape, g.item() / n)]),
        )
    }
}

/// `&a + &b` with broadcasting: op `"+"`. Each side gets `g`, unbroadcast to its own shape.
impl Add for &Var {
    type Output = Var;

    fn add(self, rhs: &Var) -> Var {
        let (sa, sb) = (self.shape(), rhs.shape());
        Var::from_op(
            &self.data() + &rhs.data(),
            "+",
            vec![self.clone(), rhs.clone()],
            Box::new(move |g| vec![unbroadcast(g, &sa), unbroadcast(g, &sb)]),
        )
    }
}

/// `&a - &b` with broadcasting: op `"-"`. The right side gets −g.
impl Sub for &Var {
    type Output = Var;

    fn sub(self, rhs: &Var) -> Var {
        let (sa, sb) = (self.shape(), rhs.shape());
        Var::from_op(
            &self.data() - &rhs.data(),
            "-",
            vec![self.clone(), rhs.clone()],
            Box::new(move |g| vec![unbroadcast(g, &sa), unbroadcast(&-g, &sb)]),
        )
    }
}

/// `&a * &b` elementwise with broadcasting: op `"*"`. ∂/∂a = g·b and ∂/∂b = g·a, each
/// unbroadcast.
impl Mul for &Var {
    type Output = Var;

    fn mul(self, rhs: &Var) -> Var {
        let (a, b) = (self.data(), rhs.data());
        let (sa, sb) = (self.shape(), rhs.shape());
        Var::from_op(
            &a * &b,
            "*",
            vec![self.clone(), rhs.clone()],
            Box::new(move |g| vec![unbroadcast(&(g * &b), &sa), unbroadcast(&(g * &a), &sb)]),
        )
    }
}

/// Given: `Var(shape=[..], op=..)`.
impl fmt::Debug for Var {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Var(shape={:?}, op={:?})", self.shape(), self.op())
    }
}
