// Practises: ownership: assigning or passing a non-`Copy` value *moves* it, and the old name can't
// be used any more; `Copy` types like integers are copied instead.
// RBE: Scoping rules → Ownership and moves
//
// TODO: `greeting` and `vec_values` don't compile. Read each error (which line moved the value,
// which line used it afterwards), then fix it with the smallest change you can. No `.clone()`:
// part of the point is that you don't need it. Then fill in the prediction in the tests.

// Takes ownership of `s` and hands back a new `String`. (`String + &str` consumes the left side.)
fn append_world(s: String) -> String {
    s + " world"
}

// Takes ownership of the vector; its heap memory is freed when this function returns.
fn sum_and_free(v: Vec<i32>) -> i32 {
    let mut sum = 0;
    for n in v {
        sum += n;
    }
    sum
}

fn greeting() -> String {
    let s = String::from("hello");
    // `append_world` returns ownership; the return value is thrown away here.
    append_world(s);
    format!("{s}!")
}

fn vec_values() -> (i32, i32) {
    let v = vec![1, 2, 3];
    let total = sum_and_free(v);
    let first = v[0];
    (first, total)
}

fn copies() -> (u32, u32) {
    let x = 5;
    // `u32` is `Copy`: this copies the bits, and `x` stays usable.
    let mut y = x;
    y += 1;
    (x, y)
}

fn main() {
    println!("{}", greeting());
    println!("{:?}", vec_values());
    println!("{:?}", copies());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves() {
        assert_eq!(greeting(), "hello world!");
        assert_eq!(vec_values(), (1, 6));
    }

    #[test]
    fn copy_types() {
        // TODO: predict `x` and `y`.
        assert_eq!(copies(), (0, 0));
    }
}
