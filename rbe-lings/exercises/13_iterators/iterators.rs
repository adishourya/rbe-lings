// GOAL
//   Write chains of iterators instead of loops.
//
// DO
//   1. Write `lengths(words)` again without its loop: it gives back the length of each word.
//   2. Finish `sum_over(amounts, limit)`: add up all amounts greater than `limit`.
//   3. Finish `names(text)`: give back all words that begin with a capital, in lower case. (`char`
//      has `is_uppercase()`.)
//
// RULES
//   - One chain in each function. The words `for` and `while` and the call `.push(` may not be in
//     your code.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [3, 4]
//   2700
//   ["ann", "ben"]
//
// `rbe` also runs the tests at the bottom of this file.

/// The lengths of the words.
fn lengths(words: &[&str]) -> Vec<usize> {
    let mut result = Vec::new();
    for w in words {
        result.push(w.len());
    }
    result
}

/// What all amounts over the limit add up to.
fn sum_over(amounts: &[i32], limit: i32) -> i32 {
    0
}

/// The words with a capital at the start, in lower case. (`char` has `is_uppercase()`.)
fn names(text: &str) -> Vec<String> {
    Vec::new()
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
