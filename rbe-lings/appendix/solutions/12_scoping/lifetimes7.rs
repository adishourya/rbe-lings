use std::fmt::Debug;

#[derive(Debug)]
struct Ref<'a, T: 'a>(&'a T);

// `T: 'a` rules out a `T` holding references shorter than `'a`, which is exactly what the closure
// (valid for `'a`) needs from the `t` it owns. Owned types like `Vec<i32>` satisfy it for any `'a`.
fn make_printer<'a, T: Debug + 'a>(t: T) -> impl Fn() -> String + 'a {
    move || format!("<{t:?}>")
}

fn show_all<'a, T>(items: &[Ref<'a, T>]) -> String
where
    T: Debug + 'a,
{
    let mut out = String::new();
    for (i, Ref(value)) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!("{value:?}"));
    }
    out
}

fn main() {
    let x = 7;
    let printer = make_printer(Ref(&x));
    println!("{}", printer());
    println!("{}", show_all(&[Ref(&1), Ref(&2)]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printers() {
        let owned = make_printer(vec![1, 2]);
        assert_eq!(owned(), "<[1, 2]>");
        let word = String::from("hi");
        let borrowed = make_printer(Ref(&word));
        assert_eq!(borrowed(), "<Ref(\"hi\")>");
    }

    #[test]
    fn all() {
        let (a, b) = ('a', 'b');
        assert_eq!(show_all(&[Ref(&a), Ref(&b)]), "'a', 'b'");
        assert_eq!(show_all::<u8>(&[]), "");
    }
}
