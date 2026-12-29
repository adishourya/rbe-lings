// Practises: type inference looks at how a binding is used later; when nothing pins the type
// down, you have to annotate it.
// RBE: Types → Inference

fn bytes_of(text: &str) -> Vec<u8> {
    // No annotation needed: pushing a `u8` later tells the compiler this is a `Vec<u8>`.
    let mut bytes = Vec::new();
    for b in text.bytes() {
        bytes.push(b);
    }
    bytes
}

fn double(input: &str) -> i64 {
    // TODO: `parse` can produce many types, and `n * 2` doesn't say which one.
    // Add exactly one type annotation so this compiles.
    let n = input.trim().parse().unwrap();
    n * 2
}

fn count_words(text: &str) -> usize {
    // TODO: the compiler can't tell what this vector holds. Fill it with the words of `text`
    // (`text.split_whitespace()` gives you `&str`s) so that inference works it out, no annotation.
    let words = Vec::new();
    words.len()
}

fn main() {
    println!(
        "{:?} {} {}",
        bytes_of("hi"),
        double("21"),
        count_words("a b c")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inferred() {
        assert_eq!(bytes_of("AB"), vec![65, 66]);
        assert_eq!(double(" 21 "), 42);
        assert_eq!(count_words("the quick  brown fox"), 4);
        assert_eq!(count_words(""), 0);
    }
}
