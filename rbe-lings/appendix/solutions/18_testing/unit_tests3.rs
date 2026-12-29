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
            let x = word
                .parse()
                .map_err(|_| format!("not a number: {word:?}"))?;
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

    // `expected` makes the test fail if it panics for any other reason, e.g. a bug in `new`.
    #[test]
    #[should_panic(expected = "pop from an empty stack")]
    fn pop_from_empty() {
        Stack::new().pop_or_panic();
    }

    // Returning `Err` fails the test and prints the error, just like a panic would.
    #[test]
    fn parse_then_pop() -> Result<(), String> {
        let mut stack = Stack::parse("1 2 3")?;
        assert_eq!(stack.pop_or_panic(), 3);
        assert!(Stack::parse("1 two 3").is_err());
        Ok(())
    }

    // An ignored test still has to compile, so it can't silently rot.
    #[test]
    #[ignore = "needs RBE_FIXTURES_DIR"]
    fn parse_fixture_file() {
        let dir = std::env::var("RBE_FIXTURES_DIR").expect("set RBE_FIXTURES_DIR to run this test");
        let text = std::fs::read_to_string(std::path::Path::new(&dir).join("stack.txt")).unwrap();
        assert!(!Stack::parse(&text).unwrap().is_empty());
    }
}
