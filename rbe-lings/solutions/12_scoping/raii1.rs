use std::cell::RefCell;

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

    #[test]
    fn blocks() {
        // Locals drop in reverse order of declaration, each at the end of its own block.
        let expected: Vec<&str> = vec!["inner block ends", "c", "function ends", "d", "b", "a"];
        assert_eq!(run(scenario_blocks), expected);
    }

    #[test]
    fn containers() {
        // Reverse declaration order again: `_boxed`, then `_pair`, then `_list`. Inside an array, a
        // tuple, a struct or a `Vec`, though, the parts drop front to back, and a `Box` drops what it
        // points to.
        let expected: Vec<&str> = vec!["boxed", "left", "right", "v0", "v1"];
        assert_eq!(run(scenario_containers), expected);
    }

    #[test]
    fn underscore() {
        // `let _ = value` binds nothing, so the value has no owner and is dropped immediately.
        let expected: Vec<&str> = vec!["underscore", "function ends", "kept"];
        assert_eq!(run(scenario_underscore), expected);
    }
}
