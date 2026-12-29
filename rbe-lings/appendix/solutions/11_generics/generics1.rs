// `<T>` right after the name declares the type parameter; only then can the fields use it.
#[derive(Debug, PartialEq)]
struct Pair<T>(T, T);

#[derive(Debug, PartialEq)]
struct Labelled<T> {
    label: &'static str,
    value: T,
}

#[derive(Debug, PartialEq)]
struct Meters(f64);

fn main() {
    let p = Pair('a', 'b');
    let m = Labelled {
        label: "distance",
        value: Meters(3.5),
    };
    println!("{p:?} {m:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs() {
        let ints: Pair<i32> = Pair(1, 2);
        assert_eq!(ints.0 + ints.1, 3);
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
