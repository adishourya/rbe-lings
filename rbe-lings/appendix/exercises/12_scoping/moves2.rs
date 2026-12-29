// Practises: when ownership moves, the new owner decides whether the data is mutable; and what a
// mutable owner does with its old value when you assign a new one.
// RBE: Scoping rules → Ownership and moves → Mutability

use std::cell::RefCell;

// TODO (1): doesn't compile: "cannot borrow `s` as mutable". The caller gave up ownership, so the
// function may mutate `s`, but it must say so. Fix it by adding one word to the signature.
fn exclaim(s: String) -> String {
    s.push('!');
    s
}

fn louder() -> String {
    // An immutable binding...
    let quiet = String::from("hi");
    // ...moved into a mutable one. Allowed: the new owner chooses.
    let mut loud = quiet;
    loud.push_str(" there");
    exclaim(loud)
}

// `Noisy` logs its name when dropped (the same helper as in raii1).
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
    // `drop` is an ordinary function that takes ownership of its argument and does nothing with it.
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
        // TODO (2): predict the log. Moving `first` into `slot`: does it drop anything? What happens
        // to the old value when `slot` is assigned a new one?
        let expected: Vec<&str> = vec![];
        assert_eq!(*log.borrow(), expected);
    }
}
