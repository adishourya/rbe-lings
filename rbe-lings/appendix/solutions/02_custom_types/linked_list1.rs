use List::*;

enum List {
    Cons(u32, Box<List>),
    Nil,
}

impl List {
    fn new() -> List {
        Nil
    }

    fn prepend(self, elem: u32) -> List {
        Cons(elem, Box::new(self))
    }

    fn len(&self) -> u32 {
        match self {
            Cons(_, tail) => 1 + tail.len(),
            Nil => 0,
        }
    }

    fn stringify(&self) -> String {
        match self {
            Cons(head, tail) => format!("{}, {}", head, tail.stringify()),
            Nil => "Nil".to_string(),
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
