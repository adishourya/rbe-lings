// Calling an `FnMut` needs a mutable borrow of it, hence `mut f`.
fn run_twice<F: FnMut()>(mut f: F) {
    f();
    f();
}

// We only call `f` once, so `FnOnce` is enough, and it is the bound that lets the most closures in.
fn give_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn apply_to_3<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(3)
}

fn counter() -> u32 {
    let mut calls = 0;
    run_twice(|| calls += 1);
    calls
}

fn farewell() -> String {
    let name = String::from("Ferris");
    give_once(move || name)
}

fn main() {
    println!("{} {} {}", counter(), farewell(), apply_to_3(|x| 2 * x));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twice() {
        assert_eq!(counter(), 2);
    }

    #[test]
    fn once() {
        assert_eq!(farewell(), "Ferris");
    }

    #[test]
    fn three() {
        assert_eq!(apply_to_3(|x| 2 * x), 6);
        let offset = 10;
        assert_eq!(apply_to_3(|x| x + offset), 13);
    }
}
