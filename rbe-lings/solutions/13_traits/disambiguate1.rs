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
    // `form.get()` is ambiguous. `<Type as Trait>::method(receiver)` names the trait explicitly;
    // `Trait::method(receiver)` is enough when the receiver's type is clear.
    let username = <Form as UsernameWidget>::get(form);
    let age = AgeWidget::get(form);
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
