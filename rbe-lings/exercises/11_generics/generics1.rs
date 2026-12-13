// Practises: generic type parameters on structs (`struct Name<T>(T)`) vs concrete structs.
// RBE: Generics
//
// `Pair` should hold two values of the same, arbitrary type, and `Labelled` a label plus a value
// of any type. Right now the compiler reads `T` as a concrete type called `T`, which doesn't exist.
//
// TODO: make `Pair` and `Labelled` generic so everything compiles. Don't change `main` or the tests.

#[derive(Debug, PartialEq)]
struct Pair(T, T);

#[derive(Debug, PartialEq)]
struct Labelled {
    label: &'static str,
    value: T,
}

// A concrete type: no `<T>`, so a `Meters` always wraps an `f64`.
#[derive(Debug, PartialEq)]
struct Meters(f64);

fn main() {
    let p = Pair('a', 'b');
    let m = Labelled {
        label: "distance",
        value: Meters(3.5),
    };
    println!("{p:?} {m:?}");
    // Try it: `Pair(1, "one")` is an error. Both fields are the same `T`.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs() {
        // The type parameter can be written out...
        let ints: Pair<i32> = Pair(1, 2);
        assert_eq!(ints.0 + ints.1, 3);
        // ...or inferred.
        let words = Pair("hi", "there");
        assert_eq!(words.1, "there");
    }

    #[test]
    fn labelled() {
        let n = Labelled {
            label: "n",
            value: 5u8,
        };
        assert_eq!(n.value, 5);
        let d: Labelled<Meters> = Labelled {
            label: "d",
            value: Meters(2.0),
        };
        assert_eq!(d.value, Meters(2.0));
        assert_eq!(d.label, "d");
    }
}
