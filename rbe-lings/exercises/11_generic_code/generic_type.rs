// TODO: a `Stack<T>`, where the last one in is the first one out.
// - `new()`, `push(item)`, `pop()` (an Option), `peek()` (an Option with a reference to the top
//   one), and `len()`
// - `contains(&item)`, only for types that have ==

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
