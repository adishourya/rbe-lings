use std::cell::RefCell;
use std::rc::Rc;

// A shop tells everybody who's interested when a price changes. Who's interested, it doesn't know:
// that's what `dyn` is for.
//
// TODO:
// - the trait `Listener` with `price_changed(&self, item: &str, cents: i32)`
// - `History` writes "tea 350" into a shared list of texts.
// - `Alarm` adds one to a shared counter if the price is below its limit.
// - `Shop::new()`, `listen(listener)`, which takes any boxed listener, and
//   `set_price(item, cents)`, which tells all of them, but only if the price is really a new one.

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
