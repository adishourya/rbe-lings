// A linked list: each node has a value and, maybe, a next node. It's a good exercise for `Box` and
// `Option`. (In a real program you'd take a `Vec`. It's faster for nearly everything.)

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
