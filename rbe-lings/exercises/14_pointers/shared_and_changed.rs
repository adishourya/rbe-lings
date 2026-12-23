use std::cell::RefCell;
use std::rc::{Rc, Weak};

// Two cards for one bank account.
//
// TODO:
// - `Card::new(account)`: the card shares the account.
// - `pay(cents)`: takes it off the account. False, and no change, if there isn't enough.
// - `Reminder` only watches the account: it must not keep it alive. `text()` gives "755 cents
//   left", or "account closed" if the account is gone.

struct Account {
    cents: i32,
}

struct Card {
    account: Rc<RefCell<Account>>,
}

struct Reminder {
    account: Weak<RefCell<Account>>,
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
