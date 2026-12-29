fn append_world(s: String) -> String {
    s + " world"
}

fn sum_and_free(v: Vec<i32>) -> i32 {
    let mut sum = 0;
    for n in v {
        sum += n;
    }
    sum
}

fn greeting() -> String {
    let s = String::from("hello");
    // `s` was moved into the call; shadowing it with the returned value gives us a usable `s` again.
    let s = append_world(s);
    format!("{s}!")
}

fn vec_values() -> (i32, i32) {
    let v = vec![1, 2, 3];
    // Read from the vector while we still own it; after the move, `v` is gone (and so is the heap
    // memory it owned).
    let first = v[0];
    let total = sum_and_free(v);
    (first, total)
}

fn copies() -> (u32, u32) {
    let x = 5;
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
        // `y` is an independent copy, so changing it leaves `x` alone.
        assert_eq!(copies(), (5, 6));
    }
}
