// Practises: lifetime bounds: `T: 'a` ("every reference inside `T` outlives `'a`"), alone and
// combined with trait bounds as `T: Trait + 'a`.
// RBE: Scoping rules → Lifetimes → Bounds

use std::fmt::Debug;

// A wrapper around a borrowed `T`. The `T: 'a` says what the RBE page says; today the compiler
// would also infer it from the `&'a T` field.
#[derive(Debug)]
struct Ref<'a, T: 'a>(&'a T);

// Returns a closure that prints `t`. The closure *owns* `t`, and the return type promises the
// closure stays valid for `'a`. That's only true if `t` itself stays valid for `'a`: if `T` were
// a `Ref<'short, ...>`, the closure would hold a reference that dies too early.
//
// TODO (1): "the parameter type `T` may not live long enough". Add the missing lifetime bound
// to `T` (keep `Debug`, join the two with `+`).
fn make_printer<'a, T: Debug>(t: T) -> impl Fn() -> String + 'a {
    move || format!("<{t:?}>")
}

// TODO (2): render every wrapped value with `{:?}`, separated by ", ". The `where` clause is
// the RBE page's `T: Debug + 'a`.
fn show_all<'a, T>(items: &[Ref<'a, T>]) -> String
where
    T: Debug + 'a,
{
    todo!()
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
