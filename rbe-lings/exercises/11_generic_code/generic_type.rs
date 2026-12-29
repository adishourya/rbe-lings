// GOAL
//   Make a stack for any type of item. The last one in is the first one out.
//
// DO
//   1. Make a struct `Stack<T>`, and write `Stack::new()`, which gives back an empty one.
//   2. Write the method `push(item)`: it puts the item on top.
//   3. Write the method `pop()`: it takes the top item off and gives it back in Some, or gives
//      back None if the stack is empty.
//   4. Write the method `peek()`: it gives back an Option with a reference to the top item, and
//      leaves it there.
//   5. Write the method `len()`: it gives back how many items there are, as a usize.
//   6. Write the method `contains(item)`: it takes a reference to an item, and gives back whether
//      an equal one is in the stack.
//
// RULES
//   - Only `contains` may need a type with `==`. All other methods work for every type, so put
//     `contains` in an `impl` block of its own.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some("red") true
//   Some("red") Some("blue") None 0
//
// `rbe` also runs the tests at the bottom of this file.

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
