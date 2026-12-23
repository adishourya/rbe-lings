#[derive(Debug)]
struct Account {
    owner: String,
    cents: i32,
}

// TODO: write the methods in an `impl` block. Choose &self, &mut self or self.
// - `deposit(cents)` adds money.
// - `withdraw(cents)` gives back a bool: false, and nothing changes, if there isn't enough.
// - `is_empty()`
// - `close()` ends the account, and gives back what was left in it.

fn main() {
    let mut account = Account {
        owner: String::from("Ann"),
        cents: 0,
    };
    account.deposit(5000);
    println!("{}", account.withdraw(8000));
    println!("{}", account.withdraw(2000));
    println!("{:?} {}", account, account.is_empty());
    println!("paid out: {}", account.close());
}
