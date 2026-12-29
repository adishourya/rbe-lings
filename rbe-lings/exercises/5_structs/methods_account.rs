// GOAL
//   Give a bank account its methods. For each one, choose `&self`, `&mut self` or `self`.
//
// DO
//   1. Write an `impl Account` block with the four methods below.
//   2. `deposit(cents)` adds the cents to the account, and gives nothing back.
//   3. `withdraw(cents)` takes the cents off the account and gives back true. If there isn't
//      enough, it changes nothing and gives back false. Taking everything is allowed.
//   4. `is_empty()` gives back whether there are 0 cents left.
//   5. `close()` uses up the account, so that nobody can use it afterwards, and gives back the
//      cents that were left.
//
// RULES
//   - Leave the struct and `main` as they are.
//
// PRINTS, when it's right
//   false
//   true
//   Account { owner: "Ann", cents: 3000 } false
//   paid out: 3000
//
// `rbe` also calls your functions with other values than `main` does.

#[derive(Debug)]
struct Account {
    owner: String,
    cents: i32,
}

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
