use std::cell::RefCell;

// `mut` on a parameter is a property of this function's binding, not of the caller's data: the
// caller has given the value away, so it can't observe the change.
fn exclaim(mut s: String) -> String {
    s.push('!');
    s
}

fn louder() -> String {
    let quiet = String::from("hi");
    let mut loud = quiet;
    loud.push_str(" there");
    exclaim(loud)
}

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

fn mark(log: &RefCell<Vec<&'static str>>, what: &'static str) {
    log.borrow_mut().push(what);
}

fn scenario(log: &RefCell<Vec<&'static str>>) {
    let first = Noisy::new("first", log);
    let mut slot = first;
    println!("slot holds {}", slot.name);
    mark(log, "moved");
    slot = Noisy::new("second", log);
    mark(log, "reassigned");
    drop(slot);
    mark(log, "end");
}

fn main() {
    println!("{}", louder());
    let log = RefCell::new(Vec::new());
    scenario(&log);
    println!("{:?}", log.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutable_after_move() {
        assert_eq!(louder(), "hi there!");
    }

    #[test]
    fn drop_order() {
        let log = RefCell::new(Vec::new());
        scenario(&log);
        // A move transfers ownership and drops nothing. Assigning to `slot` drops the value it
        // owned ("first") right there; `drop(slot)` moves "second" into a function that ends at once.
        // Nothing is left to drop when `scenario` returns.
        let expected: Vec<&str> = vec!["moved", "first", "reassigned", "second", "end"];
        assert_eq!(*log.borrow(), expected);
    }
}
