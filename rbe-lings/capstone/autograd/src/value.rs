//! Milestone 1: a scalar `Value` graph (micrograd-style).
//!
//! Every arithmetic operation on `Value`s makes a new node that remembers its inputs (its
//! *parents*) and, for each of them, the *local derivative* ∂out/∂parent, computed while the
//! forward value is. Milestone 2's `backward()` walks this graph from the output to the leaves.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

use std::cell::RefCell;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::rc::Rc;

/// One node of the graph. Given.
pub(crate) struct Node {
    /// The forward value.
    pub(crate) data: f64,
    /// ∂(output of the last `backward()`)/∂(this node), accumulated.
    pub(crate) grad: f64,
    /// A short label: `""` for a leaf, otherwise "+", "*", "tanh", ...
    pub(crate) op: &'static str,
    /// The inputs this node was computed from, each with ∂self/∂input.
    pub(crate) parents: Vec<(Value, f64)>,
}

/// A handle to a node. Cloning a `Value` clones the handle, not the node: both handles see the
/// same data and gradient. That sharing is what lets one value feed several operations.
#[derive(Clone)]
pub struct Value(pub(crate) Rc<RefCell<Node>>);

impl Value {
    /// A leaf: a value with no parents (an input or a parameter), gradient 0.
    pub fn new(data: f64) -> Value {
        // TODO: a leaf is `from_op` with op `""` and no parents.
        todo!()
    }

    /// A node computed by `op` from `parents`, each paired with ∂data/∂parent. Gradient 0.
    pub(crate) fn from_op(data: f64, op: &'static str, parents: Vec<(Value, f64)>) -> Value {
        // TODO: wrap a fresh `Node` (gradient 0) in `Rc::new(RefCell::new(...))`.
        todo!()
    }

    /// The forward value.
    pub fn data(&self) -> f64 {
        // TODO: `borrow()` the node and copy the field out.
        todo!()
    }

    /// The gradient accumulated by `backward()` (0 before any).
    pub fn grad(&self) -> f64 {
        // TODO: like `data`.
        todo!()
    }

    /// Overwrites the forward value (an optimizer updating a parameter). Nodes already computed
    /// from it are not recomputed.
    pub fn set_data(&self, data: f64) {
        // TODO: `borrow_mut()`.
        todo!()
    }

    /// The label of the operation that made this node (`""` for a leaf).
    pub fn op(&self) -> &'static str {
        // TODO: like `data`.
        todo!()
    }

    /// Handles to the parents, in operand order (`a - b` → `[a, b]`).
    pub fn parents(&self) -> Vec<Value> {
        // TODO: clone the handles out of `parents` (cloning a `Value` is an `Rc` clone).
        todo!()
    }

    /// ∂self/∂parent for each parent, in the same order as `parents()`.
    pub fn local_grads(&self) -> Vec<f64> {
        // TODO: the `f64` half of each `parents` pair.
        todo!()
    }

    /// True if both handles point to the same node.
    pub fn ptr_eq(&self, other: &Value) -> bool {
        // TODO: `Rc::ptr_eq`.
        todo!()
    }

    /// `self` to the power `p`: op `"powf"`, d/dx xᵖ = p·xᵖ⁻¹.
    pub fn powf(&self, p: f64) -> Value {
        // TODO: compute xᵖ and the local derivative p·xᵖ⁻¹ now; `from_op(.., "powf", ..)`.
        todo!()
    }

    /// eˣ: op `"exp"`, its own derivative.
    pub fn exp(&self) -> Value {
        // TODO: op "exp"; eˣ is its own derivative.
        todo!()
    }

    /// tanh x: op `"tanh"`, derivative 1 − tanh²x.
    pub fn tanh(&self) -> Value {
        // TODO: op "tanh"; derivative 1 − t² where t = tanh x.
        todo!()
    }

    /// max(x, 0): op `"relu"`, derivative 1 where x > 0, else 0 (also at exactly 0).
    pub fn relu(&self) -> Value {
        // TODO: op "relu"; local derivative 1.0 if x > 0, else 0.0.
        todo!()
    }
}

/// `&a + &b`: op `"+"`, local derivatives 1 and 1.
impl Add for &Value {
    type Output = Value;

    fn add(self, rhs: &Value) -> Value {
        // TODO: `from_op(a + b, "+", vec![(self.clone(), 1.0), (rhs.clone(), 1.0)])`.
        todo!()
    }
}

/// `&a - &b`: op `"-"`, local derivatives 1 and −1.
impl Sub for &Value {
    type Output = Value;

    fn sub(self, rhs: &Value) -> Value {
        // TODO: op "-", local derivatives 1 and −1.
        todo!()
    }
}

/// `&a * &b`: op `"*"`, ∂/∂a = b and ∂/∂b = a.
impl Mul for &Value {
    type Output = Value;

    fn mul(self, rhs: &Value) -> Value {
        // TODO: op "*": the derivative with respect to each side is the other side's value.
        todo!()
    }
}

/// `&a / &b`: op `"/"`, ∂/∂a = 1/b and ∂/∂b = −a/b².
impl Div for &Value {
    type Output = Value;

    fn div(self, rhs: &Value) -> Value {
        // TODO: op "/": 1/b for the left side, −a/b² for the right side.
        todo!()
    }
}

/// `-&a`: op `"neg"`, local derivative −1.
impl Neg for &Value {
    type Output = Value;

    fn neg(self) -> Value {
        // TODO: op "neg", local derivative −1.
        todo!()
    }
}

/// Given: the same operators for owned `Value`s and for `f64` on either side (an `f64` becomes
/// a fresh leaf), all forwarding to the `&Value op &Value` impls above.
macro_rules! forward {
    ($Trait:ident, $method:ident) => {
        impl $Trait for Value {
            type Output = Value;
            fn $method(self, rhs: Value) -> Value {
                (&self).$method(&rhs)
            }
        }
        impl $Trait<&Value> for Value {
            type Output = Value;
            fn $method(self, rhs: &Value) -> Value {
                (&self).$method(rhs)
            }
        }
        impl $Trait<Value> for &Value {
            type Output = Value;
            fn $method(self, rhs: Value) -> Value {
                self.$method(&rhs)
            }
        }
        impl $Trait<f64> for &Value {
            type Output = Value;
            fn $method(self, rhs: f64) -> Value {
                self.$method(&Value::new(rhs))
            }
        }
        impl $Trait<f64> for Value {
            type Output = Value;
            fn $method(self, rhs: f64) -> Value {
                (&self).$method(&Value::new(rhs))
            }
        }
        impl $Trait<&Value> for f64 {
            type Output = Value;
            fn $method(self, rhs: &Value) -> Value {
                (&Value::new(self)).$method(rhs)
            }
        }
        impl $Trait<Value> for f64 {
            type Output = Value;
            fn $method(self, rhs: Value) -> Value {
                (&Value::new(self)).$method(&rhs)
            }
        }
    };
}

forward!(Add, add);
forward!(Sub, sub);
forward!(Mul, mul);
forward!(Div, div);

/// Given.
impl Neg for Value {
    type Output = Value;

    fn neg(self) -> Value {
        -&self
    }
}

/// Given: `Value(data=…, grad=…, op=…)`, without the parents (they could be huge).
impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.0.borrow();
        write!(f, "Value(data={}, grad={}, op={:?})", n.data, n.grad, n.op)
    }
}
