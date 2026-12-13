// Practises: returning closures with `impl Fn`/`impl FnMut`/`impl FnOnce`, and why they need
// `move`.
// RBE: Functions → Closures → As output parameters

// TODO: this doesn't compile: the closure borrows `n`, but `n` dies when `make_adder` returns.
// Make the closure take ownership of what it captures.
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
}

// TODO: return a closure that counts its calls: 1 on the first call, 2 on the second, and so on.
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    || todo!()
}

// TODO: return a closure that gives away `name` with "!" appended. Appending to an owned
// `String` consumes it (`name + "!"`), which is why this one can only be `FnOnce`.
fn make_shout(name: String) -> impl FnOnce() -> String {
    move || todo!()
}

fn main() {
    let add_five = make_adder(5);
    let mut next = make_counter();
    next();
    println!(
        "{} {} {}",
        add_five(1),
        next(),
        make_shout("hey".to_string())()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adder() {
        let add_two = make_adder(2);
        assert_eq!(add_two(40), 42);
        assert_eq!(add_two(0), 2);
    }

    #[test]
    fn counter() {
        let mut a = make_counter();
        let mut b = make_counter();
        assert_eq!(a(), 1);
        assert_eq!(a(), 2);
        assert_eq!(b(), 1);
        assert_eq!(a(), 3);
    }

    #[test]
    fn shout() {
        assert_eq!(make_shout("ferris".to_string())(), "ferris!");
    }
}
