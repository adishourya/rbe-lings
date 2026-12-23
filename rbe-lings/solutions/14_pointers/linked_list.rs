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
        let old = self.first.take();
        self.first = Some(Box::new(Node { value, next: old }));
    }

    /// Takes the first one out.
    fn pop(&mut self) -> Option<i32> {
        let node = self.first.take()?;
        self.first = node.next;
        Some(node.value)
    }

    fn sum(&self) -> i32 {
        let mut total = 0;
        let mut here = &self.first;
        while let Some(node) = here {
            total += node.value;
            here = &node.next;
        }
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
