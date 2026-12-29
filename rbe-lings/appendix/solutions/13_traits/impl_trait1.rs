// Practises: `impl Trait` in return position, for closures and iterator chains.
// RBE: Traits → `impl Trait`

// A closure's type has no name you could write, so `impl Fn` is the only way to return one
// without boxing it.
fn make_adder(y: i32) -> impl Fn(i32) -> i32 {
    move |x| x + y
}

// The full type would be `Map<Filter<Iter<'_, i32>, ...>, ...>`, with closures in it again.
// In edition 2024 the hidden type may borrow `numbers` without writing `+ '_`.
fn double_positives(numbers: &[i32]) -> impl Iterator<Item = i32> {
    numbers.iter().filter(|x| **x > 0).map(|x| x * 2)
}

fn parse_csv(line: &str) -> impl Iterator<Item = i32> {
    line.split(',').map(|s| s.trim().parse().unwrap())
}

fn main() {
    let add_five = make_adder(5);
    println!("{}", add_five(10));
    println!("{:?}", double_positives(&[-1, 2, 3]).collect::<Vec<_>>());
    println!("{}", parse_csv("1, 2, 3").sum::<i32>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adder() {
        let add_five = make_adder(5);
        assert_eq!(add_five(10), 15);
        assert_eq!(make_adder(-1)(1), 0);
    }

    #[test]
    fn positives() {
        let v = [-2, 1, 0, 4];
        assert_eq!(double_positives(&v).collect::<Vec<_>>(), [2, 8]);
    }

    #[test]
    fn csv() {
        assert_eq!(parse_csv("10, 20,30").collect::<Vec<_>>(), [10, 20, 30]);
    }
}
