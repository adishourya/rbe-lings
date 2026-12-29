// Practises: taking closures as parameters with `Fn`, `FnMut` and `FnOnce` bounds, and picking
// the least restrictive bound that still works.
// RBE: Functions → Closures → As input parameters
//
// Recall: `Fn` captures by `&`, `FnMut` by `&mut`, `FnOnce` by value. A function that takes an
// `FnOnce` accepts any closure; one that takes `Fn` accepts the fewest.
//
// TODO: fix the bounds on `run_twice` and `give_once` so everything compiles, and implement
// `apply_to_3`.

// The body calls `f` twice, but an `FnOnce` may only be called once.
fn run_twice<F: FnOnce()>(f: F) {
    f();
    f();
}

// The caller below passes a closure that gives away a captured `String`, so it can only be
// called once. Is `Fn` the right bound?
fn give_once<F: Fn() -> String>(f: F) -> String {
    f()
}

// Call `f` with 3.
fn apply_to_3<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    todo!()
}

fn counter() -> u32 {
    let mut calls = 0;
    run_twice(|| calls += 1);
    calls
}

fn farewell() -> String {
    let name = String::from("Ferris");
    // `move` + returning `name` by value: this closure can run only once.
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
