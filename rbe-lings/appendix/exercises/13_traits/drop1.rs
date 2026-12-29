// Practises: implementing `Drop`, and the order in which values are dropped.
// RBE: Traits → Drop
//
// `log` and `take_log` record messages for the tests. They use `thread_local!` and `RefCell`,
// which come later in the book; you only need to call them.

use std::cell::RefCell;

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(msg: String) {
    LOG.with(|l| l.borrow_mut().push(msg));
}

fn take_log() -> Vec<String> {
    LOG.with(|l| l.take())
}

struct Noisy {
    name: &'static str,
}

// TODO: implement `Drop` for `Noisy` so that dropping one calls `log` with "drop <name>".

struct Pair {
    first: Noisy,
    second: Noisy,
}

impl Drop for Pair {
    fn drop(&mut self) {
        // The fields are still alive here: they are dropped only after this method returns.
        log(format!("drop pair {}+{}", self.first.name, self.second.name));
    }
}

fn scenario() {
    let _a = Noisy { name: "a" };
    let b = Noisy { name: "b" };
    {
        let _c = Noisy { name: "c" };
    }
    drop(b);
    let _d = Noisy { name: "d" };
}

fn pair_scenario() {
    let _p = Pair {
        first: Noisy { name: "first" },
        second: Noisy { name: "second" },
    };
}

fn main() {
    scenario();
    println!("{:?}", take_log());
    pair_scenario();
    println!("{:?}", take_log());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noisy_logs_on_drop() {
        drop(Noisy { name: "x" });
        assert_eq!(take_log(), ["drop x"]);
    }

    // TODO: predict the order of the drops, and replace each "?" below. Then submit to check.

    #[test]
    fn drop_order() {
        scenario();
        assert_eq!(take_log(), ["?", "?", "?", "?"]);
    }

    #[test]
    fn struct_then_fields() {
        pair_scenario();
        assert_eq!(take_log(), ["?", "?", "?"]);
    }
}
