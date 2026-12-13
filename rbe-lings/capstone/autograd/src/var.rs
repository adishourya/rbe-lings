//! Milestone 3: tensor-valued variables.
//!
//! A `Var` is the tensor version of `Value`. The local derivative of a tensor operation isn't a
//! number anymore (it would be a huge Jacobian matrix), so each node stores a *backward
//! closure* instead: given ∂L/∂out, it returns ∂L/∂parent for each parent. That closure is the
//! vector-Jacobian product, computed without ever building the Jacobian.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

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
    // TODO: `sum_axis(0, false)` while `grad` has more axes than `shape`; then
    //       `sum_axis(axis, true)` wherever `shape[axis] == 1` but the gradient's isn't. Assert the
    //       result has `shape` (message containing "unbroadcast").
    todo!()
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
        // TODO: like `Value::backward`, with tensors: assert one element (message containing
        //       "single-element"), set non-leaf grads to `None`, seed `self` with `Tensor::full(shape, 1.0)`,
        //       then in reverse topological order call the node's `backward_fn` on its grad and add each
        //       result into the matching parent's grad (`None` → take it, `Some(old)` → `&old + &g`).
        //       Release the node's `borrow()` before you `borrow_mut()` a parent.
        todo!()
    }

    /// Matrix product of two 2-D variables: op `"matmul"`.
    ///
    /// For `out = a·b`: ∂L/∂a = g·bᵀ and ∂L/∂b = aᵀ·g (check the shapes: they're the only ones
    /// that fit).
    pub fn matmul(&self, rhs: &Var) -> Var {
        // TODO: forward with `Tensor::matmul`; the closure (a `move` closure owning clones of
        //       both inputs' data) returns `vec![g·bᵀ, aᵀ·g]` (`.t()` is a free view).
        todo!()
    }

    /// max(x, 0) elementwise: op `"relu"`. The gradient passes where x > 0 and is 0 elsewhere.
    pub fn relu(&self) -> Var {
        // TODO: precompute a 0/1 mask of where x > 0; the closure returns `vec![g * mask]`.
        todo!()
    }

    /// tanh elementwise: op `"tanh"`, derivative 1 − tanh².
    pub fn tanh(&self) -> Var {
        // TODO: y = tanh x (`map(f64::tanh)`); the closure returns `vec![g * (1 − y²)]`.
        todo!()
    }

    /// The sum of all elements, as a 0-d tensor: op `"sum"`. Every input element gets the
    /// output's gradient.
    pub fn sum(&self) -> Var {
        // TODO: forward `Tensor::scalar(x.sum())`; backward `Tensor::full(input shape, g.item())`.
        todo!()
    }

    /// The mean of all elements, as a 0-d tensor: op `"mean"`. Each input element gets
    /// 1/numel of the output's gradient.
    pub fn mean(&self) -> Var {
        // TODO: like `sum`, with every element getting `g.item() / numel`.
        todo!()
    }
}

/// `&a + &b` with broadcasting: op `"+"`. Each side gets `g`, unbroadcast to its own shape.
impl Add for &Var {
    type Output = Var;

    fn add(self, rhs: &Var) -> Var {
        // TODO: forward `&a + &b` on the data; backward `unbroadcast(g, shape)` for each side.
        todo!()
    }
}

/// `&a - &b` with broadcasting: op `"-"`. The right side gets −g.
impl Sub for &Var {
    type Output = Var;

    fn sub(self, rhs: &Var) -> Var {
        // TODO: like `add`, but the right side gets `-g`.
        todo!()
    }
}

/// `&a * &b` elementwise with broadcasting: op `"*"`. ∂/∂a = g·b and ∂/∂b = g·a, each
/// unbroadcast.
impl Mul for &Var {
    type Output = Var;

    fn mul(self, rhs: &Var) -> Var {
        // TODO: backward: `g * b` for the left side, `g * a` for the right, each unbroadcast.
        todo!()
    }
}

/// Given: `Var(shape=[..], op=..)`.
impl fmt::Debug for Var {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Var(shape={:?}, op={:?})", self.shape(), self.op())
    }
}
