struct Stack<T> {
    items: Vec<T>,
}

// `impl<T>` declares `T`; `Stack<T>` then uses it. Without the first `<T>`, `T` would have to be
// an existing concrete type.
impl<T> Stack<T> {
    fn empty() -> Self {
        Stack { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn peek(&self) -> Option<&T> {
        self.items.last()
    }
}

// No `<T>` after `impl`: this block is only for `Stack<i32>`, so it may use `i32`'s abilities.
impl Stack<i32> {
    fn sum(&self) -> i32 {
        let mut total = 0;
        for n in &self.items {
            total += n;
        }
        total
    }
}

impl Stack<String> {
    fn joined(&self, sep: &str) -> String {
        self.items.join(sep)
    }
}

fn main() {
    let mut s = Stack::empty();
    s.push(2);
    s.push(40);
    println!("top {:?}, sum {}", s.peek(), s.sum());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let mut s = Stack::empty();
        assert_eq!(s.sum(), 0);
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.peek(), Some(&3));
        assert_eq!(s.sum(), 6);
    }

    #[test]
    fn strings() {
        let mut s = Stack::empty();
        for w in ["a", "b", "c"] {
            s.push(w.to_string());
        }
        assert_eq!(s.joined("-"), "a-b-c");
    }

    #[test]
    fn any_type() {
        let mut s: Stack<char> = Stack::empty();
        assert_eq!(s.peek(), None);
        s.push('z');
        assert_eq!(s.peek(), Some(&'z'));
    }
}
