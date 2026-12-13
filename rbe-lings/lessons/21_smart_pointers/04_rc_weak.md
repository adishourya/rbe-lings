# Rc, Weak, and reference cycles

You met `Rc<T>` in the book: shared ownership by reference counting, freed when the last `Rc`
goes away. Two things the book left out: how to mutate shared data, and what happens when the
sharing goes in a circle.

## `Rc<RefCell<T>>`

An `Rc<T>` only gives out `&T` (several owners can't all have `&mut`). To change shared data,
put a cell inside: `Rc<RefCell<T>>` is "shared ownership + runtime-checked mutation", the usual
building block for graphs, trees with back-links, and observer lists.

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(Vec::new()));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);
    a.borrow_mut().push("from a");
    b.borrow_mut().push("from b");
    println!("{:?} (owners: {})", shared.borrow(), Rc::strong_count(&shared));
}
```

## Cycles leak

Reference counting can't free a cycle. If `a` holds an `Rc` to `b` and `b` holds an `Rc` to `a`,
then after your local variables go away each still has a count of 1, held by the other. Neither
is ever dropped: their memory leaks and their `Drop` impls never run. This is *safe* (Rust's
safety guarantees don't include "no leaks"; `std::mem::forget` is a safe function too), but it is
almost always a bug.

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

fn main() {
    let a = Rc::new(Node { name: "a", next: RefCell::new(None) });
    let b = Rc::new(Node { name: "b", next: RefCell::new(Some(Rc::clone(&a))) });
    *a.next.borrow_mut() = Some(Rc::clone(&b)); // a -> b -> a
    println!("a: {}, b: {}", Rc::strong_count(&a), Rc::strong_count(&b)); // 2, 2
} // nothing is printed: both nodes leak
```

## `Weak<T>`: a pointer that doesn't keep the value alive

`Rc::downgrade(&rc)` makes a `Weak<T>`. It bumps a separate *weak count*, which does not keep the
value alive: when the strong count reaches 0 the value is dropped, even if `Weak`s remain (the
allocation itself, holding the two counters, lives on until the weak count reaches 0 as well).
To use a `Weak`, `upgrade()` it: you get `Some(Rc<T>)` if the value is still alive and `None`
if it's gone.

The rule for breaking cycles: decide which direction *owns*. In a tree, parents own children
(`Rc`), and children point back to their parent with `Weak`:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct TreeNode {
    value: i32,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

fn main() {
    let leaf = Rc::new(TreeNode {
        value: 3,
        parent: RefCell::new(Weak::new()), // a Weak that points at nothing
        children: RefCell::new(vec![]),
    });
    {
        let branch = Rc::new(TreeNode {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        let p = leaf.parent.borrow().upgrade();
        println!("leaf's parent = {:?}", p.map(|p| p.value)); // Some(5)
        println!("branch has {} child", branch.children.borrow().len());
        println!("branch strong={} weak={}",
                 Rc::strong_count(&branch), Rc::weak_count(&branch)); // 1, 1
    } // branch dropped here: the Weak in leaf doesn't keep it alive
    println!("leaf's parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value)); // None
}
```

## Traps

- **Upgrade, use, let go.** Don't store the `Rc` you get from `upgrade()` in a long-lived place:
  that turns your weak edge back into a strong one.
- **`Rc::new_cyclic`** builds a value that holds a `Weak` to *itself*, for self-referential
  structures, without a separate "fix up the pointer" step.
- **Deep `Rc` chains drop recursively.** Dropping the head of a 1-million-node linked list of
  `Rc`s can overflow the stack. Long lists want an iterative `Drop`.
- **Counting is not free.** Each clone/drop is an increment/decrement and `Rc<RefCell<T>>` adds a
  borrow flag. It's cheap, but in hot loops pass `&T` instead of cloning `Rc`s.

## See also

- [`std::rc`](https://doc.rust-lang.org/std/rc/index.html),
  [`Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html),
  [`Rc::new_cyclic`](https://doc.rust-lang.org/std/rc/struct.Rc.html#method.new_cyclic)
- The Book: [Reference cycles can leak memory](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)
