use std::ptr::NonNull;

struct Node<T> {
    value: T,
    next: Option<NonNull<Node<T>>>,
}

struct Stack<T> {
    head: Option<NonNull<Node<T>>>,
    len: usize,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { head: None, len: 0 }
    }

    fn push(&mut self, value: T) {
        let node = Box::new(Node {
            value,
            next: self.head,
        });
        // `Box::leak` gives up the box and returns a `&mut Node`, which `NonNull::from` turns
        // into a non-null pointer with no checks needed. The box's ownership now lives in the
        // invariant: "we free it in `pop` (or `drop`, which calls `pop`)".
        self.head = Some(NonNull::from(Box::leak(node)));
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        self.head.map(|n| {
            // SAFETY: `n` came from `Box::leak` in `push` and is owned by this stack alone.
            // Rebuilding the `Box` takes that ownership back, and we unlink the node at once, so
            // it can never be freed twice.
            let node = unsafe { Box::from_raw(n.as_ptr()) };
            self.head = node.next;
            self.len -= 1;
            node.value
        })
    }

    fn peek(&self) -> Option<&T> {
        // SAFETY: by the invariant `head` points at a live node we own; the `&T` borrows `self`,
        // so the node can't be popped while the reference lives.
        self.head.map(|n| unsafe { &(*n.as_ptr()).value })
    }

    fn peek_mut(&mut self) -> Option<&mut T> {
        // SAFETY: as in `peek`; `&mut self` guarantees this is the only reference into the node.
        self.head.map(|n| unsafe { &mut (*n.as_ptr()).value })
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        // A loop, not recursion: dropping a node that owned the next node (like a `Box` chain)
        // would recurse once per element and overflow the stack on long lists.
        while self.pop().is_some() {}
    }
}

fn main() {
    let mut s = Stack::new();
    for w in ["a", "b", "c"] {
        s.push(w.to_string());
    }
    if let Some(top) = s.peek_mut() {
        top.push('!');
    }
    println!("{:?} {:?} len={}", s.pop(), s.peek(), s.len);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn lifo() {
        let mut s = Stack::new();
        assert_eq!(s.pop(), None);
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.len, 3);
        assert_eq!(s.peek(), Some(&3));
        *s.peek_mut().unwrap() = 30;
        assert_eq!(s.pop(), Some(30));
        assert_eq!(s.pop(), Some(2));
        s.push(4);
        assert_eq!(s.pop(), Some(4));
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
        assert_eq!(s.len, 0);
        assert_eq!(s.peek_mut(), None);
    }

    #[test]
    fn drops_everything_once() {
        // Each element holds a clone of `token`, so the strong count tells us how many elements
        // are still alive: a leak keeps it high, a double drop would panic or underflow.
        let token = Rc::new(());
        {
            let mut s = Stack::new();
            for _ in 0..10 {
                s.push(Rc::clone(&token));
            }
            drop(s.pop());
            assert_eq!(Rc::strong_count(&token), 10);
        }
        assert_eq!(Rc::strong_count(&token), 1, "the stack leaked its elements");
    }

    #[test]
    fn long_list_drop_does_not_overflow() {
        let mut s = Stack::new();
        for i in 0..200_000 {
            s.push(i);
        }
        drop(s);
    }
}
