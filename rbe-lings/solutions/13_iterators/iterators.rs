/// The lengths of the words.
fn lengths(words: &[&str]) -> Vec<usize> {
    words.iter().map(|w| w.len()).collect()
}

/// What all amounts over the limit add up to.
fn sum_over(amounts: &[i32], limit: i32) -> i32 {
    amounts.iter().filter(|cents| **cents > limit).sum()
}

/// The words with a capital at the start, in lower case.
fn names(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter(|word| word.starts_with(|c: char| c.is_uppercase()))
        .map(|word| word.to_lowercase())
        .collect()
}

fn main() {
    println!("{:?}", lengths(&["tea", "cake"]));
    println!("{}", sum_over(&[350, 1200, 1500], 1000));
    println!("{:?}", names("then Ann met Ben there"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(lengths(&["tea", "cake", ""]), vec![3, 4, 0]);
        assert_eq!(sum_over(&[350, 1200, 1500], 1000), 2700);
        assert_eq!(sum_over(&[], 0), 0);
        assert_eq!(names("then Ann met Ben there"), vec!["ann", "ben"]);
    }
}
