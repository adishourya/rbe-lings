use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn new_root(value: i32) -> Rc<Node> {
    Rc::new(Node {
        value,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn add_child(parent: &Rc<Node>, value: i32) -> Rc<Node> {
    // The child's back-edge is `Weak`: if it were an `Rc`, parent and child would keep each
    // other alive forever and the whole tree would leak.
    let child = Rc::new(Node {
        value,
        parent: RefCell::new(Rc::downgrade(parent)),
        children: RefCell::new(Vec::new()),
    });
    parent.children.borrow_mut().push(Rc::clone(&child));
    child
}

fn path_to_root(node: &Rc<Node>) -> Vec<i32> {
    let mut path = vec![node.value];
    // Upgrade one step at a time; each temporary `Rc` is dropped as soon as we move up, so the
    // walk never turns a weak edge into a lasting strong one. `None` = root, or a dead parent.
    let mut current = node.parent.borrow().upgrade();
    while let Some(n) = current {
        path.push(n.value);
        current = n.parent.borrow().upgrade();
    }
    path
}

fn main() {
    let root = new_root(1);
    let mid = add_child(&root, 2);
    let leaf = add_child(&mid, 3);
    println!("{:?}", path_to_root(&leaf));
    println!(
        "mid: strong={} weak={}",
        Rc::strong_count(&mid),
        Rc::weak_count(&mid)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        let root = new_root(1);
        let a = add_child(&root, 2);
        let b = add_child(&root, 3);
        let c = add_child(&b, 4);
        assert_eq!(path_to_root(&root), [1]);
        assert_eq!(path_to_root(&a), [2, 1]);
        assert_eq!(path_to_root(&c), [4, 3, 1]);
        let kids: Vec<i32> = root.children.borrow().iter().map(|n| n.value).collect();
        assert_eq!(kids, [2, 3]);
    }

    #[test]
    fn counts() {
        let root = new_root(1);
        let a = add_child(&root, 2);
        let _b = add_child(&a, 3);
        // `a` is owned by the local and by `root`'s children; `_b` points back at it weakly.
        assert_eq!(Rc::strong_count(&a), 2);
        assert_eq!(Rc::weak_count(&a), 1);
        // Children don't keep the root alive.
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1);
    }

    #[test]
    fn parent_can_die() {
        let root = new_root(1);
        let a = add_child(&root, 2);
        drop(root);
        assert!(a.parent.borrow().upgrade().is_none());
        assert_eq!(path_to_root(&a), [2]);
    }
}
