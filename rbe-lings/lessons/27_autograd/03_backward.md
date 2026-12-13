# Backpropagation

Milestone 2 adds three methods to `Value`: `topo_order`, `backward` and `zero_grad`. Together
they are the core of every deep learning framework.

## Topological order

The backward pass must handle a node only after every node that *uses* it has passed its
gradient down; otherwise the node would forward an incomplete gradient. Equivalently: list the
nodes so that each comes after all its parents (a *topological order*), then walk the list
backwards.

Depth-first search gives such an order: visit a node's parents first, then emit the node. A
`HashSet` of visited nodes makes each node appear once, even when it's reachable along many
paths (in `a * b + a`, `a` is reached twice).

What goes in the set? Not the `Value` (it has no `Hash`, and two nodes with equal data are still
different nodes) but the node's **address**. `RefCell::as_ptr` (through the `Rc`) gives a raw
pointer, and raw pointers are `Hash + Eq` by address. Using it as a key is safe: we never
dereference it, and every node stays alive while the graph exists.

```rust
use std::collections::HashSet;

// a graph as adjacency lists: node -> its parents
fn topo(node: usize, parents: &[Vec<usize>], seen: &mut HashSet<usize>, out: &mut Vec<usize>) {
    if !seen.insert(node) {
        return; // already emitted
    }
    for &p in &parents[node] {
        topo(p, parents, seen, out);
    }
    out.push(node); // after all its parents
}

fn main() {
    // 0 = a, 1 = b, 2 = c = a*b, 3 = L = c + a
    let parents = vec![vec![], vec![], vec![0, 1], vec![2, 0]];
    let mut out = Vec::new();
    topo(3, &parents, &mut HashSet::new(), &mut out);
    println!("{out:?}"); // [0, 1, 2, 3]
}
```

Recursion is the clearest version. It has one weakness: a chain of a hundred thousand operations
recurses a hundred thousand deep and can overflow the thread's stack. The robust version keeps
an explicit stack of `(node, parents_done)` pairs: pop a node, push it back marked "done", push
its parents; when a "done" node is popped, emit it.

## The backward pass

```text
backward(out):
    order = out.topo_order()
    set grad = 0 on every non-leaf node in order
    out.grad = 1
    for node in order, reversed:
        for (parent, local) in node.parents:
            parent.grad += node.grad * local
```

`+=`, never `=`: a node used in several places gets one contribution per use (the "add along
all paths" of the chain rule). `a + a` must give `a.grad() == 2`.

## Accumulation and `zero_grad`

What happens if you call `backward()` twice? Following PyTorch, gradients of **leaves** (inputs
and parameters: nodes without parents) keep accumulating, so they double. That's a feature:
it lets you sum gradients over several losses or mini-batches before an update. The flip side is
that a training loop must clear them before each backward pass, which is `zero_grad()`.

Intermediate nodes are different: they are *recomputed* each time (reset to 0 at the start of
`backward`). If they accumulated too, the second pass would push their doubled gradient into the
leaves and produce nonsense.

## The `RefCell` trap

```rust,ignore
let n = node.0.borrow();                 // Ref alive...
for (parent, local) in &n.parents {
    parent.0.borrow_mut().grad += n.grad * local;  // ...while borrowing a parent mutably
}
```

This happens to work, because a node is never its own parent. But it holds a shared borrow of
`node` while mutably borrowing other cells, and the compiler can't check that those are never
the same cell: one refactor (say, also touching `node`'s own gradient inside the loop) and it
panics at runtime with `BorrowMutError`. Make it obviously safe instead: copy what you need out
of the borrow (`n.grad` and a clone of `n.parents`, which is just a few `Rc` clones), let the
`Ref` drop, then update the parents.

## Checking gradients numerically

The test compares `backward()` with the central difference `(f(x + h) - f(x - h)) / 2h` for
`h = 1e-6`, which is accurate to roughly 1e-9 for smooth functions. When it disagrees, the bug
is almost always a wrong local derivative (sign of `-`, the `-a/b²` of `/`) or an `=` that
should be `+=`.

## See also

- [Topological sorting](https://en.wikipedia.org/wiki/Topological_sorting), depth-first algorithm
- [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html), [`RefCell::as_ptr`](https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.as_ptr), and [`Hash` for raw pointers](https://doc.rust-lang.org/std/primitive.pointer.html#impl-Hash-for-*const+T)
- [PyTorch: why gradients accumulate](https://pytorch.org/tutorials/recipes/recipes/zeroing_out_gradients.html)
- The Rustonomicon: [what unsafe can and can't do](https://doc.rust-lang.org/nomicon/what-unsafe-does.html), for why holding a raw pointer is safe and dereferencing it is not
