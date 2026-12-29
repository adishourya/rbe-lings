// `move` copies `n` into the closure, so the closure no longer points at the dead stack frame.
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

// Each counter owns its own `count`, so two counters don't share state.
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

fn make_shout(name: String) -> impl FnOnce() -> String {
    move || name + "!"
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
