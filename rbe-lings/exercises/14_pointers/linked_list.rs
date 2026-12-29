// GOAL
//   Build a linked list: each node has a value and, maybe, a next node. It's good practice for
//   `Box` and `Option`. (In a real program you'd take a `Vec`. It's faster for nearly everything.)
//
// DO
//   1. Finish `push(value)`: make a new node with this value in front. The old first node, which
//      is already in `old`, comes after it.
//   2. Finish `pop()`: take the first node out of the list and give back its value in Some. The
//      node after it becomes the first. If the list is empty, give back None.
//   3. Finish `sum()`: go from node to node with `while let Some(node) = here`, and add up the
//      values.
//
// RULES
//   - Leave the structs, `main` and the tests as they are.
//
// PRINTS, when it's right
//   3 Some(2) Some(1) None
//
// `rbe` also runs the tests at the bottom of this file.

struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

struct List {
    first: Option<Box<Node>>,
}

impl List {
    fn new() -> Self {
        List { first: None }
    }

    /// Puts it in front.
    fn push(&mut self, value: i32) {
        // `take()` gets what's in an Option, and leaves None there. Without it, you'd move
        // something out of a borrowed list.
        let old = self.first.take();
        // TODO
    }

    /// Takes the first one out.
    fn pop(&mut self) -> Option<i32> {
        // TODO
        None
    }

    fn sum(&self) -> i32 {
        let mut total = 0;
        let mut here = &self.first;
        // TODO: `while let Some(node) = here`
        total
    }
}

fn main() {
    let mut list = List::new();
    list.push(1);
    list.push(2);
    println!(
        "{} {:?} {:?} {:?}",
        list.sum(),
        list.pop(),
        list.pop(),
        list.pop()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut list = List::new();
        assert_eq!((list.sum(), list.pop()), (0, None));
        list.push(1);
        list.push(2);
        list.push(3);
        assert_eq!(list.sum(), 6);
        assert_eq!((list.pop(), list.pop(), list.sum()), (Some(3), Some(2), 1));
    }
}
