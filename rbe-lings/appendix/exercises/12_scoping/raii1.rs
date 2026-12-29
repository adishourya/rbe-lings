// Practises: RAII: every value is dropped when its owner goes out of scope, and `Drop::drop` runs
// at that moment. Predict the order.
// RBE: Scoping rules → RAII
//
// `Noisy` writes its name into a shared log when it is dropped. Each `scenario_*` function
// creates some `Noisy` values; the tests check the order in which they were dropped.
//
// Don't change the scenarios. In the tests, replace each `vec![]` with the order you expect,
// *without running the code first*. Then submit and see whether you were right.

use std::cell::RefCell;

// Treat `Noisy` as given. (`&RefCell<...>` lets many values append to one `Vec`; `'a` is a
// lifetime, which this chapter explains in a few pages, and `RefCell` comes in chapter 14.)
struct Noisy<'a> {
    name: &'static str,
    log: &'a RefCell<Vec<&'static str>>,
}

impl<'a> Noisy<'a> {
    fn new(name: &'static str, log: &'a RefCell<Vec<&'static str>>) -> Self {
        Noisy { name, log }
    }
}

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

// Writes a plain entry into the log, to mark a point in time.
fn mark(log: &RefCell<Vec<&'static str>>, what: &'static str) {
    log.borrow_mut().push(what);
}

fn scenario_blocks(log: &RefCell<Vec<&'static str>>) {
    let _a = Noisy::new("a", log);
    let _b = Noisy::new("b", log);
    {
        let _c = Noisy::new("c", log);
        mark(log, "inner block ends");
    }
    let _d = Noisy::new("d", log);
    mark(log, "function ends");
}

fn scenario_containers(log: &RefCell<Vec<&'static str>>) {
    let _list = [Noisy::new("v0", log), Noisy::new("v1", log)];
    let _pair = (Noisy::new("left", log), Noisy::new("right", log));
    let _boxed = Box::new(Noisy::new("boxed", log));
}

fn scenario_underscore(log: &RefCell<Vec<&'static str>>) {
    // `_x` is a variable whose name starts with an underscore. `_` is not a variable at all.
    let _ = Noisy::new("underscore", log);
    let _kept = Noisy::new("kept", log);
    mark(log, "function ends");
}

fn main() {
    for scenario in [scenario_blocks, scenario_containers, scenario_underscore] {
        let log = RefCell::new(Vec::new());
        scenario(&log);
        println!("{:?}", log.borrow());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(scenario: fn(&RefCell<Vec<&'static str>>)) -> Vec<&'static str> {
        let log = RefCell::new(Vec::new());
        scenario(&log);
        log.into_inner()
    }

    // TODO: fill in the three expected orders.

    #[test]
    fn blocks() {
        let expected: Vec<&str> = vec![];
        assert_eq!(run(scenario_blocks), expected);
    }

    #[test]
    fn containers() {
        let expected: Vec<&str> = vec![];
        assert_eq!(run(scenario_containers), expected);
    }

    #[test]
    fn underscore() {
        let expected: Vec<&str> = vec![];
        assert_eq!(run(scenario_underscore), expected);
    }
}
