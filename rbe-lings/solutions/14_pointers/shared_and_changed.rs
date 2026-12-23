use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Account {
    cents: i32,
}

struct Card {
    account: Rc<RefCell<Account>>,
}

struct Reminder {
    account: Weak<RefCell<Account>>,
}

impl Card {
    fn new(account: &Rc<RefCell<Account>>) -> Self {
        Card {
            account: Rc::clone(account),
        }
    }

    fn pay(&self, cents: i32) -> bool {
        let mut account = self.account.borrow_mut();
        if account.cents < cents {
            return false;
        }
        account.cents -= cents;
        true
    }
}

impl Reminder {
    fn text(&self) -> String {
        match self.account.upgrade() {
            Some(account) => format!("{} cents left", account.borrow().cents),
            None => String::from("account closed"),
        }
    }
}

fn main() {
    let account = Rc::new(RefCell::new(Account { cents: 1000 }));
    let (ann, ben) = (Card::new(&account), Card::new(&account));
    let reminder = Reminder {
        account: Rc::downgrade(&account),
    };
    println!("{} {} {}", ann.pay(600), ben.pay(600), reminder.text());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let account = Rc::new(RefCell::new(Account { cents: 1000 }));
        let (ann, ben) = (Card::new(&account), Card::new(&account));
        let reminder = Reminder {
            account: Rc::downgrade(&account),
        };
        assert!(ann.pay(600));
        assert!(!ben.pay(600));
        assert!(ben.pay(400));
        assert_eq!(account.borrow().cents, 0);
        drop(account);
        assert_eq!(reminder.text(), "0 cents left"); // the cards still have it
        drop(ann);
        drop(ben);
        assert_eq!(reminder.text(), "account closed");
    }
}
