// Practises: borrowing with `&T`: a function can use a value without taking ownership, so the
// caller keeps it; and a value can't be moved away while a borrow of it is still in use.
// RBE: Scoping rules → Borrowing

// TODO (1): `report` uses `numbers` after passing it to `total`. Make `total` borrow its input
// instead of taking ownership. Change its parameter to a slice, `&[i32]`, and the call site to match.
fn total(numbers: Vec<i32>) -> i32 {
    let mut sum = 0;
    for n in numbers {
        sum += n;
    }
    sum
}

fn report() -> String {
    let numbers = vec![1, 2, 3, 4];
    let sum = total(numbers);
    format!("{} numbers, sum {}", numbers.len(), sum)
}

// Takes ownership of the string and frees it.
fn eat(s: String) -> usize {
    s.len()
}

fn peek_then_eat() -> usize {
    let word = String::from("ferris");
    let peek = &word;
    // TODO (2): "cannot move out of `word` because it is borrowed". `peek` is used on the next
    // line, after the string was eaten: it would point at freed memory. Reorder two lines.
    let eaten = eat(word);
    let seen = peek.len();
    seen + eaten
}

fn main() {
    println!("{}", report());
    println!("{}", peek_then_eat());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_sum() {
        assert_eq!(report(), "4 numbers, sum 10");
        let v = vec![10, -3];
        assert_eq!(total(&v), 7);
        // `v` was only borrowed, so it's still ours.
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn peek() {
        assert_eq!(peek_then_eat(), 12);
    }
}
