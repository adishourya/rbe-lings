#[derive(Debug)]
struct Account {
    owner: String,
    cents: i32,
}

impl Account {
    fn deposit(&mut self, cents: i32) {
        self.cents += cents;
    }

    fn withdraw(&mut self, cents: i32) -> bool {
        if cents > self.cents {
            return false;
        }
        self.cents -= cents;
        true
    }

    fn is_empty(&self) -> bool {
        self.cents == 0
    }

    fn close(self) -> i32 {
        self.cents
    }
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
