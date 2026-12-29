// GOAL
//   Two cards share one bank account, and both can change it.
//
// DO
//   1. Write `Card::new(account)`: it takes a reference to the shared account
//      (`&Rc<RefCell<Account>>`), and gives back a card that shares it.
//   2. Write the method `pay(cents)` of `Card`: it takes the cents off the account and gives back
//      true. If there isn't enough, it changes nothing and gives back false. Paying exactly what's
//      left is allowed.
//   3. Write the method `text()` of `Reminder`: it gives back a String like "400 cents left", or
//      "account closed" if the account doesn't exist any more.
//
// RULES
//   - Leave the structs, `main` and the tests as they are. `Reminder` must not keep the account
//     alive.
//
// PRINTS, when it's right
//   true false 400 cents left
//
// `rbe` also runs the tests at the bottom of this file.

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
