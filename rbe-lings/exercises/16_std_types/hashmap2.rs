// Practises: any type that implements `Eq` and `Hash` can be a `HashMap` key; derive them on
// your own struct. A `String`-keyed map can be searched with a `&str`.
// RBE: Std library types → HashMap → Alternate/custom key types
//
// TODO (1): this doesn't compile: `Account` can't be a key yet. Make it one with a derive.
// TODO (2): fill in `score_of` without allocating a `String` for the lookup.

use std::collections::HashMap;

struct Account<'a> {
    username: &'a str,
    password: &'a str,
}

struct AccountInfo<'a> {
    name: &'a str,
    email: &'a str,
}

type Accounts<'a> = HashMap<Account<'a>, AccountInfo<'a>>;

// The account holder's name if the username and password match, `None` otherwise.
fn try_logon<'a>(accounts: &Accounts<'a>, username: &'a str, password: &'a str) -> Option<&'a str> {
    let logon = Account { username, password };
    accounts.get(&logon).map(|info| info.name)
}

fn accounts() -> Accounts<'static> {
    let mut accounts = HashMap::new();
    accounts.insert(
        Account {
            username: "j.everyman",
            password: "password123",
        },
        AccountInfo {
            name: "John Everyman",
            email: "j.everyman@email.com",
        },
    );
    accounts
}

// The score for `name`, or 0 if there is none.
fn score_of(scores: &HashMap<String, u32>, name: &str) -> u32 {
    todo!()
}

fn main() {
    let accounts = accounts();
    for info in accounts.values() {
        println!("{} <{}>", info.name, info.email);
    }
    println!("{:?}", try_logon(&accounts, "j.everyman", "psasword123"));
    println!("{:?}", try_logon(&accounts, "j.everyman", "password123"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logon() {
        let accounts = accounts();
        assert_eq!(try_logon(&accounts, "j.everyman", "psasword123"), None);
        assert_eq!(
            try_logon(&accounts, "j.everyman", "password123"),
            Some("John Everyman")
        );
    }

    #[test]
    fn scores() {
        let scores = HashMap::from([("ann".to_string(), 7), ("bob".to_string(), 3)]);
        assert_eq!(score_of(&scores, "ann"), 7);
        assert_eq!(score_of(&scores, "cat"), 0);
    }
}
