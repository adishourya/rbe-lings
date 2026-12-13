// `!` is the never type: no value of it exists, so the compiler knows a call to `bail` never
// produces one, and lets it stand in for any type, such as the `u32` the match needs.
fn bail(msg: &str) -> ! {
    panic!("{msg}");
}

fn parse_or_bail(s: &str) -> u32 {
    match s.parse() {
        Ok(n) => n,
        Err(_) => bail("not a number"),
    }
}

fn sum_odd_numbers(up_to: u32) -> u32 {
    let mut acc = 0;
    for i in 0..up_to {
        let addition: u32 = match i % 2 == 1 {
            true => i,
            false => continue,
        };
        acc += addition;
    }
    acc
}

fn main() {
    println!("{}", parse_or_bail("42"));
    println!("{}", sum_odd_numbers(9));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_or_bail("7"), 7);
    }

    #[test]
    #[should_panic(expected = "not a number")]
    fn bails() {
        parse_or_bail("seven");
    }

    #[test]
    fn odd_sum() {
        assert_eq!(sum_odd_numbers(9), 1 + 3 + 5 + 7);
        assert_eq!(sum_odd_numbers(0), 0);
    }
}
