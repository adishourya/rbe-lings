// One `'a` for both inputs: the result is valid only as long as *both* arguments are.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// Returning the owned `String` moves it out to the caller, so nothing is left dangling.
fn greeting(name: &str) -> String {
    let mut s = String::from("hello, ");
    s.push_str(name);
    s
}

fn push_larger(out: &mut Vec<i32>, a: &i32, b: &i32) {
    out.push(if a > b { *a } else { *b });
}

fn main() {
    let outer = String::from("a long string");
    let result;
    {
        let inner = String::from("short");
        result = longest(&outer, &inner);
        println!("longest: {result}");
    }
    println!("{}", greeting("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_of_two() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("a", "bc"), "bc");
    }

    #[test]
    fn owned_result() {
        assert_eq!(greeting("Ferris"), "hello, Ferris");
    }

    #[test]
    fn larger() {
        let mut out = Vec::new();
        push_larger(&mut out, &3, &9);
        push_larger(&mut out, &-1, &-5);
        assert_eq!(out, [9, -1]);
    }
}
