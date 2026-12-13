fn fizzbuzz(n: u32) -> String {
    // Matching on a tuple checks both conditions at once; arm order makes (0, 0) win.
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

fn locate(point: (i32, i32, i32)) -> String {
    match point {
        (0, 0, 0) => "origin".to_string(),
        // `..` skips any number of remaining elements.
        (0, ..) => "on the yz plane".to_string(),
        (x, ..) => format!("x = {x}"),
    }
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
