use std::fmt::Display;

// TODO: make each function work for more than one type.
// - `smallest`: for everything that can be compared
// - `count(list, wanted)`: how often is it there? For everything that has ==.
// - `list_all(items)`: "a, b, c", for everything that has {}

fn smallest(list: &[i32]) -> Option<&i32> {
    let mut best = list.first()?;
    for item in list {
        if item < best {
            best = item;
        }
    }
    Some(best)
}

fn main() {
    println!("{:?} {:?}", smallest(&[3, 1, 2]), smallest(&["b", "a"]));
    println!("{}", count(&['a', 'b', 'a'], &'a'));
    println!("{}", list_all(&[1.5, 2.5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(smallest(&[3, 1, 2]), Some(&1));
        assert_eq!(smallest(&["b", "a"]), Some(&"a"));
        assert_eq!(count(&['a', 'b', 'a'], &'a'), 2);
        assert_eq!(count(&[1, 2], &3), 0);
        assert_eq!(list_all(&["x", "y"]), "x, y");
        assert_eq!(list_all(&[7]), "7");
    }
}
