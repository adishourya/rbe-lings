//! Milestone 2: backpropagation through the `Value` graph.

use std::collections::HashSet;

use crate::value::Value;

impl Value {
    /// Every node `self` depends on (itself included), each exactly once, ordered so that every
    /// node comes after all of its parents. `self` is last.
    ///
    /// A node reached along two paths (`a` in `a * b + a`) must appear once: identify nodes by
    /// address (`Rc::as_ptr`), not by value.
    pub fn topo_order(&self) -> Vec<Value> {
        let mut order = Vec::new();
        let mut visited = HashSet::new();
        // An explicit stack instead of recursion, so a long chain of operations can't overflow
        // the thread's stack. `true` means "all parents are done: emit this node".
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
            for parent in node.parents() {
                if !visited.contains(&parent.0.as_ptr()) {
                    stack.push((parent, false));
                }
            }
        }
        order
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
        let order = self.topo_order();
        for node in &order {
            let mut n = node.0.borrow_mut();
            if !n.parents.is_empty() {
                n.grad = 0.0;
            }
        }
        self.0.borrow_mut().grad = 1.0;
        for node in order.iter().rev() {
            // Copy what we need out first, so this `Ref` is gone before the parents are borrowed
            // mutably. Cloning the list only clones `Rc` handles.
            let (grad, parents) = {
                let n = node.0.borrow();
                (n.grad, n.parents.clone())
            };
            for (parent, local) in parents {
                parent.0.borrow_mut().grad += grad * local;
            }
        }
    }

    /// Sets the gradient of every node in the graph (leaves included) to 0.
    pub fn zero_grad(&self) {
        for node in self.topo_order() {
            node.0.borrow_mut().grad = 0.0;
        }
    }
}
