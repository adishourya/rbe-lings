// Practises: lifetime coercion: a longer lifetime can stand in for a shorter one, either inferred
// by the compiler or declared with an outlives bound `'a: 'b` ("'a lasts at least as long as 'b").
// RBE: Scoping rules → Lifetimes → Coercion

// Returns whichever reference points at the larger number. The result is typed `&'b i32`.
// Returning `short` is fine. Returning `long` (a `&'a i32`) as a `&'b i32` is only fine if `'a`
// lasts at least as long as `'b`, and nothing here says so.
//
// TODO: "lifetime may not live long enough". Declare the relationship between the two lifetimes
// in the `<...>` list. Don't change the body.
fn larger<'a, 'b>(long: &'a i32, short: &'b i32) -> &'b i32 {
    if *long > *short { long } else { short }
}

// Here the compiler does the coercion for you: at each call, `'a` is inferred as the shorter of
// the two arguments' lifetimes, and the longer-lived one is coerced down to it.
fn smaller<'a>(first: &'a i32, second: &'a i32) -> &'a i32 {
    if *first < *second { first } else { second }
}

fn main() {
    let first = 2; // longer lifetime
    {
        let second = 3; // shorter lifetime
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
