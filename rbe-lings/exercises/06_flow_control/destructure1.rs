// Practises: destructuring tuples in `match`, with `_` and `..` for the parts you don't need.
// RBE: match → Destructuring → tuples

fn fizzbuzz(n: u32) -> String {
    // TODO: match on the tuple `(n % 3, n % 5)`: (0, 0) is "FizzBuzz", a 0 in the first place is
    // "Fizz", a 0 in the second place is "Buzz", and anything else is the number itself.
    todo!()
}

fn locate(point: (i32, i32, i32)) -> String {
    // TODO: (0, 0, 0) is "origin"; a point with x == 0 (whatever y and z are) is
    // "on the yz plane"; any other point is "x = <x>". Use `..` in one of the patterns.
    todo!()
}

fn main() {
    for n in 1..=15 {
        print!("{} ", fizzbuzz(n));
    }
    println!("{}", locate((0, 4, 2)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fizz() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(9), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
        assert_eq!(fizzbuzz(30), "FizzBuzz");
    }

    #[test]
    fn points() {
        assert_eq!(locate((0, 0, 0)), "origin");
        assert_eq!(locate((0, 3, -1)), "on the yz plane");
        assert_eq!(locate((7, 0, 0)), "x = 7");
    }
}
