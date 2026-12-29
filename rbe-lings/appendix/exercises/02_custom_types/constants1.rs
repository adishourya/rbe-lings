// Practises: `const` vs `static`; both need an explicit type.
// RBE: Custom Types → constants

// TODO: these two lines do not compile. Add the missing types.
static LANGUAGE = "Rust";
const THRESHOLD = 10;

fn is_big(n: i32) -> bool {
    n > THRESHOLD
}

fn main() {
    println!("This is {LANGUAGE}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert!(is_big(16));
        assert!(!is_big(10));
        assert_eq!(LANGUAGE.len(), 4);
    }
}
