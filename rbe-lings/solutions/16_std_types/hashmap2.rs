use std::collections::HashMap;

// Two accounts are the same key when all their fields are equal; `Hash` must agree with that,
// which deriving both guarantees.
#[derive(PartialEq, Eq, Hash)]
struct Account<'a> {
    username: &'a str,
    password: &'a str,
}

struct AccountInfo<'a> {
    name: &'a str,
    email: &'a str,
}

type Accounts<'a> = HashMap<Account<'a>, AccountInfo<'a>>;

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

fn score_of(scores: &HashMap<String, u32>, name: &str) -> u32 {
    // `String: Borrow<str>`, so `get` accepts a `&str` and hashes it the same way.
    scores.get(name).copied().unwrap_or(0)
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
