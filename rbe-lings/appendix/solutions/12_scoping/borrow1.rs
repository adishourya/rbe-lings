// A slice borrows the elements without owning them; a `&Vec<i32>` also coerces to it.
fn total(numbers: &[i32]) -> i32 {
    let mut sum = 0;
    for n in numbers {
        sum += n;
    }
    sum
}

fn report() -> String {
    let numbers = vec![1, 2, 3, 4];
    let sum = total(&numbers);
    format!("{} numbers, sum {}", numbers.len(), sum)
}

fn eat(s: String) -> usize {
    s.len()
}

fn peek_then_eat() -> usize {
    let word = String::from("ferris");
    let peek = &word;
    // A borrow lasts until its last use. Using `peek` before the move ends the borrow in time.
    let seen = peek.len();
    let eaten = eat(word);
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
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn peek() {
        assert_eq!(peek_then_eat(), 12);
    }
}
