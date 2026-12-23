use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

trait Listener {
    fn price_changed(&self, item: &str, cents: i32);
}

struct History {
    lines: Rc<RefCell<Vec<String>>>,
}

struct Alarm {
    limit: i32,
    count: Rc<RefCell<i32>>,
}

impl Listener for History {
    fn price_changed(&self, item: &str, cents: i32) {
        self.lines.borrow_mut().push(format!("{item} {cents}"));
    }
}

impl Listener for Alarm {
    fn price_changed(&self, _item: &str, cents: i32) {
        if cents < self.limit {
            *self.count.borrow_mut() += 1;
        }
    }
}

struct Shop {
    prices: HashMap<String, i32>,
    listeners: Vec<Box<dyn Listener>>,
}

impl Shop {
    fn new() -> Self {
        Shop {
            prices: HashMap::new(),
            listeners: Vec::new(),
        }
    }

    fn listen(&mut self, listener: Box<dyn Listener>) {
        self.listeners.push(listener);
    }

    fn set_price(&mut self, item: &str, cents: i32) {
        // `insert` gives back the old value, if there was one.
        if self.prices.insert(item.to_string(), cents) != Some(cents) {
            for listener in &self.listeners {
                listener.price_changed(item, cents);
            }
        }
    }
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
