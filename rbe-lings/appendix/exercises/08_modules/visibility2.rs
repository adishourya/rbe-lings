// Practises: struct fields are private by default, even in a `pub struct`; constructors and
// getters give controlled access.
// RBE: Modules → Struct visibility

mod my {
    // A public struct with a public field: anyone can build it and read it.
    pub struct OpenBox {
        pub contents: &'static str,
    }

    // A public struct with a private field: outside `my`, nobody can build it with a struct
    // literal or read `contents` directly.
    pub struct ClosedBox {
        contents: &'static str,
    }

    impl ClosedBox {
        // TODO: add a public constructor `new(contents: &'static str) -> ClosedBox` and a public
        // method `peek(&self) -> &'static str` that returns the contents.
    }

    // Tuple structs work the same: the field is private unless it is marked `pub`.
    // TODO: let code outside `my` read `.0`.
    pub struct Meters(f64);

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
    // TODO: these two lines break the rules. Use your constructor and `peek` instead.
    let closed_box = my::ClosedBox {
        contents: "classified information",
    };
    closed_box.contents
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
