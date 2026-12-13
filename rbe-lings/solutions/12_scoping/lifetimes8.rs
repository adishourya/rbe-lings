// `'a: 'b` lets a `&'a i32` be used where a `&'b i32` is expected: it's valid for all of `'b`,
// and then some.
fn larger<'a: 'b, 'b>(long: &'a i32, short: &'b i32) -> &'b i32 {
    if *long > *short { long } else { short }
}

fn smaller<'a>(first: &'a i32, second: &'a i32) -> &'a i32 {
    if *first < *second { first } else { second }
}

fn main() {
    let first = 2;
    {
        let second = 3;
        println!("smaller {}", smaller(&first, &second));
        println!("larger {}", larger(&first, &second));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_larger() {
        let outer = 10;
        let result;
        {
            let inner = 3;
            result = *larger(&outer, &inner);
            assert_eq!(*larger(&inner, &outer), 10);
        }
        assert_eq!(result, 10);
        assert_eq!(*smaller(&outer, &4), 4);
    }
}
