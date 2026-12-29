static LANGUAGE: &str = "Rust";
const THRESHOLD: i32 = 10;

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
