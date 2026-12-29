// Practises: test attributes and signatures: `#[should_panic(expected = ...)]` for a test that
// must panic, a test returning `Result` so it can use `?`, and `#[ignore]` for a test that
// can't run everywhere.
// RBE: Testing → Unit testing
//
// The code under test is correct. Fix the TESTS: each TODO says what is wrong with one of them.

#[derive(Debug, Default)]
pub struct Stack {
    items: Vec<i32>,
}

impl Stack {
    pub fn new() -> Stack {
        Stack::default()
    }

    pub fn push(&mut self, x: i32) {
        self.items.push(x);
    }

    pub fn pop_or_panic(&mut self) -> i32 {
        self.items.pop().expect("pop from an empty stack")
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    // "1 2 3" -> a stack with 3 on top.
    pub fn parse(text: &str) -> Result<Stack, String> {
        let mut stack = Stack::new();
        for word in text.split_whitespace() {
            let x = word.parse().map_err(|_| format!("not a number: {word:?}"))?;
            stack.push(x);
        }
        Ok(stack)
    }
}

fn main() {
    let mut stack = Stack::parse("1 2 3").unwrap();
    stack.push(4);
    println!("popped {}, {} left", stack.pop_or_panic(), stack.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_then_pop() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.pop_or_panic(), 2);
        assert_eq!(stack.len(), 1);
    }

    // TODO: this test is supposed to pass *because* `pop_or_panic` panics. Add the attribute
    // that says so, with the expected message, so it can't pass by panicking some other way.
    #[test]
    fn pop_from_empty() {
        Stack::new().pop_or_panic();
    }

    // TODO: `?` can't be used in a function that returns `()`. Make this test return
    // `Result<(), String>` (and end it with `Ok(())`).
    #[test]
    fn parse_then_pop() {
        let mut stack = Stack::parse("1 2 3")?;
        assert_eq!(stack.pop_or_panic(), 3);
        assert!(Stack::parse("1 two 3").is_err());
    }

    // TODO: this test needs fixture files that only exist on the CI machine. Mark it so that
    // `cargo test` skips it (it still runs with `cargo test -- --ignored`).
    #[test]
    fn parse_fixture_file() {
        let dir = std::env::var("RBE_FIXTURES_DIR").expect("set RBE_FIXTURES_DIR to run this test");
        let text = std::fs::read_to_string(std::path::Path::new(&dir).join("stack.txt")).unwrap();
        assert!(!Stack::parse(&text).unwrap().is_empty());
    }
}
