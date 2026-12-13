// Practises: a recursive enum with `Box`, methods with `self` / `&self`, recursion over a list.
// RBE: Enums → Testcase: linked-list

use List::*;

enum List {
    // A node: an element and a pointer to the rest of the list.
    Cons(u32, Box<List>),
    // The end of the list.
    Nil,
}

// TODO: fill in the `todo!()`s.
impl List {
    fn new() -> List {
        Nil
    }

    // Consume the list and return a new one with `elem` at the front.
    fn prepend(self, elem: u32) -> List {
        todo!()
    }

    fn len(&self) -> u32 {
        // `self` is a `&List`, so match on `*self`, or just `self` and let match ergonomics help.
        // The length of `Cons(_, tail)` is 1 + tail.len(); the length of `Nil` is 0.
        todo!()
    }

    fn stringify(&self) -> String {
        // Cons(1, Cons(2, Nil)) -> "1, 2, Nil"
        match self {
            Cons(head, tail) => format!("{}, {}", head, tail.stringify()),
            Nil => todo!(),
        }
    }
}

fn main() {
    let list = List::new().prepend(3).prepend(2).prepend(1);
    println!("{} (length {})", list.stringify(), list.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_and_measure() {
        let list = List::new().prepend(3).prepend(2).prepend(1);
        assert_eq!(list.len(), 3);
        assert_eq!(list.stringify(), "1, 2, 3, Nil");
    }

    #[test]
    fn empty() {
        assert_eq!(List::new().len(), 0);
        assert_eq!(List::new().stringify(), "Nil");
    }
}
