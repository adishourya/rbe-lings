mod my {
    pub struct OpenBox {
        pub contents: &'static str,
    }

    pub struct ClosedBox {
        contents: &'static str,
    }

    // Code inside `my` may touch the private field, so the module decides how outsiders create
    // and inspect a `ClosedBox`. It could validate input here, or later change the field.
    impl ClosedBox {
        pub fn new(contents: &'static str) -> ClosedBox {
            ClosedBox { contents }
        }

        pub fn peek(&self) -> &'static str {
            self.contents
        }
    }

    pub struct Meters(pub f64);

    pub fn meters(value: f64) -> Meters {
        Meters(value)
    }
}

fn open_contents() -> &'static str {
    let open_box = my::OpenBox {
        contents: "public information",
    };
    open_box.contents
}

fn closed_contents() -> &'static str {
    let closed_box = my::ClosedBox::new("classified information");
    closed_box.peek()
}

fn main() {
    println!("{}", open_contents());
    println!("{}", closed_contents());
    println!("{} m", my::meters(3.5).0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes() {
        assert_eq!(open_contents(), "public information");
        assert_eq!(closed_contents(), "classified information");
        assert_eq!(my::ClosedBox::new("x").peek(), "x");
    }

    #[test]
    fn tuple_field() {
        assert_eq!(my::meters(2.0).0, 2.0);
    }
}
