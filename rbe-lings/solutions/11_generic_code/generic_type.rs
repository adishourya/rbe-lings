struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

impl<T: PartialEq> Stack<T> {
    fn contains(&self, item: &T) -> bool {
        self.items.contains(item)
    }
}

fn main() {
    let mut plates = Stack::new();
    plates.push("blue");
    plates.push("red");
    println!("{:?} {}", plates.peek(), plates.contains(&"blue"));
    println!(
        "{:?} {:?} {:?} {}",
        plates.pop(),
        plates.pop(),
        plates.pop(),
        plates.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut s = Stack::new();
        assert_eq!(s.pop(), None);
        s.push(1);
        s.push(2);
        assert_eq!(s.peek(), Some(&2));
        assert_eq!(s.len(), 2);
        assert!(s.contains(&1) && !s.contains(&3));
        assert_eq!(s.pop(), Some(2));
        struct NoEquals;
        let mut other = Stack::new();
        other.push(NoEquals); // a type without == can be in a stack too
        assert_eq!(other.len(), 1);
    }
}
