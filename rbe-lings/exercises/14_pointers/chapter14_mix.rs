// GOAL
//   A shop tells everybody who's interested when a price changes, without knowing who they are.
//
// DO
//   1. Make a trait `Listener` with the method `price_changed(&self, item: &str, cents: i32)`.
//   2. Implement it for `History`: it adds a text like "tea 350" to the shared `lines`.
//   3. Implement it for `Alarm`: it adds 1 to the shared `count` if `cents` is below `limit`.
//   4. Make a struct `Shop` with `Shop::new()` and `listen(listener)`, which takes any
//      `Box<dyn Listener>` and keeps it.
//   5. Write the method `set_price(item, cents)` of `Shop`: it remembers the price, and tells all
//      listeners. If the item already has exactly this price, it tells nobody.
//
// RULES
//   - Leave `History`, `Alarm`, `main` and the tests as they are.
//
// PRINTS, when it's right
//   ["tea 350", "tea 290"], alarms: 1
//
// `rbe` also runs the tests at the bottom of this file.

use std::cell::RefCell;
use std::rc::Rc;

struct History {
    lines: Rc<RefCell<Vec<String>>>,
}

struct Alarm {
    limit: i32,
    count: Rc<RefCell<i32>>,
}

fn main() {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let count = Rc::new(RefCell::new(0));
    let mut shop = Shop::new();
    shop.listen(Box::new(History {
        lines: Rc::clone(&lines),
    }));
    shop.listen(Box::new(Alarm {
        limit: 300,
        count: Rc::clone(&count),
    }));
    shop.set_price("tea", 350);
    shop.set_price("tea", 290);
    println!("{:?}, alarms: {}", lines.borrow(), count.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let lines = Rc::new(RefCell::new(Vec::new()));
        let count = Rc::new(RefCell::new(0));
        let mut shop = Shop::new();
        shop.set_price("early", 1); // nobody listens yet
        shop.listen(Box::new(History {
            lines: Rc::clone(&lines),
        }));
        shop.listen(Box::new(Alarm {
            limit: 300,
            count: Rc::clone(&count),
        }));
        shop.set_price("tea", 350);
        shop.set_price("tea", 350); // not new
        shop.set_price("tea", 290);
        shop.set_price("cake", 299);
        assert_eq!(*lines.borrow(), vec!["tea 350", "tea 290", "cake 299"]);
        assert_eq!(*count.borrow(), 2);
    }
}
