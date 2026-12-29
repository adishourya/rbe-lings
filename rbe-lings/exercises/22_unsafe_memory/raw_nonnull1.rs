// GOAL
//   Practise `Option<NonNull<T>>` as an owning link, `Box::into_raw`/`Box::from_raw` to hand
//   ownership of heap nodes to and from raw pointers, and a `Drop` that frees every node once.
//
//   `Stack<T>` is a singly linked list whose nodes are owned through raw pointers, not `Box`es.
//   Invariant: `head` is `None` or points at a node created by `Box::into_raw` that only this
//   stack owns, and the same holds for every `next`.
//
// DO
//   1. Fill in `push` and `pop`.
//   2. Fill in `peek_mut`.
//   3. `Stack` leaks every node it still holds when it's dropped. Implement `Drop`.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   Some("c!") Some("b") len=2
//
// `rbe` also runs the tests at the bottom of this file.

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
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        todo!()
    }

    fn peek(&self) -> Option<&T> {
        // SAFETY: by the invariant `head` points at a live node we own; the `&T` borrows `self`,
        // so the node can't be popped while the reference lives.
        self.head.map(|n| unsafe { &(*n.as_ptr()).value })
    }

    fn peek_mut(&mut self) -> Option<&mut T> {
        todo!()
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
