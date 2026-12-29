// Practises: calling a method that two traits both define, with fully qualified syntax.
// RBE: Traits → Disambiguating overlapping traits

trait UsernameWidget {
    fn get(&self) -> String;
}

trait AgeWidget {
    fn get(&self) -> u8;
}

struct Form {
    username: String,
    age: u8,
}

impl UsernameWidget for Form {
    fn get(&self) -> String {
        self.username.clone()
    }
}

impl AgeWidget for Form {
    fn get(&self) -> u8 {
        self.age
    }
}

fn describe(form: &Form) -> String {
    // TODO: both traits have a `get`, so the compiler can't tell which one you mean.
    // Say which trait each call is from.
    let username = form.get();
    let age = form.get();
    format!("{username} is {age}")
}

fn main() {
    let form = Form {
        username: "rustacean".to_owned(),
        age: 28,
    };
    println!("{}", describe(&form));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes() {
        let form = Form {
            username: "rustacean".to_owned(),
            age: 28,
        };
        assert_eq!(describe(&form), "rustacean is 28");
    }
}
