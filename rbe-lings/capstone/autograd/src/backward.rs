//! Milestone 2: backpropagation through the `Value` graph.

// The `todo!()` bodies below don't use their parameters yet; delete this `allow` once you're done.
#![allow(unused_variables, dead_code, unused_imports)]

use std::collections::HashSet;

use crate::value::Value;

impl Value {
    /// Every node `self` depends on (itself included), each exactly once, ordered so that every
    /// node comes after all of its parents. `self` is last.
    ///
    /// A node reached along two paths (`a` in `a * b + a`) must appear once: identify nodes by
    /// address (`Rc::as_ptr`), not by value.
    pub fn topo_order(&self) -> Vec<Value> {
        // TODO: depth-first search from `self`, emitting a node after all its parents.
        //       Keep a `HashSet` of visited nodes keyed by address (`node.0.as_ptr()`). Recursion works;
        //       an explicit stack of `(node, parents_done)` pairs also survives very deep graphs.
        todo!()
    }

    /// Backpropagation: fills in ∂self/∂node for every node in the graph.
    ///
    /// 1. Reset the gradient of every node that has parents (the intermediate results) to 0,
    ///    and set `self`'s gradient to 1 (∂self/∂self).
    /// 2. Visit the nodes in reverse topological order, so each node's gradient is complete
    ///    before it is used, and for each parent add `node.grad * local_grad` to `parent.grad`.
    ///
    /// Leaves (no parents) are not reset: calling `backward()` twice adds their gradients up,
    /// like PyTorch. Use `zero_grad` between steps.
    pub fn backward(&self) {
        // TODO: reset the grads of nodes that have parents, set `self`'s to 1, then walk
        //       `topo_order()` in reverse doing `parent.grad += node.grad * local` for every parent.
        //       Copy `grad` and `parents` out of the `borrow()` before you `borrow_mut()` a parent.
        todo!()
    }

    /// Sets the gradient of every node in the graph (leaves included) to 0.
    pub fn zero_grad(&self) {
        // TODO: set `grad = 0.0` on every node of `topo_order()`.
        todo!()
    }
}
