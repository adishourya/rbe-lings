// Practises: `impl<T> Type<T>` (methods for every `T`) vs `impl Type<Concrete>` (methods for one `T`).
// RBE: Generics → Implementation

struct Stack<T> {
    items: Vec<T>,
}

// TODO (1): this doesn't compile: `T` is used before it is declared. Fix the `impl` line.
impl Stack<T> {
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

// Methods that exist only on a `Stack<i32>`.
impl Stack<i32> {
    fn sum(&self) -> i32 {
        // TODO (2): add up every item.
        todo!()
    }
}

// Methods that exist only on a `Stack<String>`.
impl Stack<String> {
    fn joined(&self, sep: &str) -> String {
        // TODO (3): all items with `sep` between them, e.g. "a-b-c". (`Vec<String>` has a `join` method.)
        todo!()
    }
}

fn main() {
    let mut s = Stack::empty();
    s.push(2);
    s.push(40);
    println!("top {:?}, sum {}", s.peek(), s.sum());

    // Try it: a `Stack<char>` has `push` and `peek`, but no `sum`.
    // let mut c = Stack::empty();
    // c.push('x');
    // c.sum();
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
