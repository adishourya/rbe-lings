use std::fmt::Display;

fn smallest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    let mut best = list.first()?;
    for item in list {
        if item < best {
            best = item;
        }
    }
    Some(best)
}

fn count<T: PartialEq>(list: &[T], wanted: &T) -> usize {
    let mut n = 0;
    for item in list {
        if item == wanted {
            n += 1;
        }
    }
    n
}

fn list_all<T: Display>(items: &[T]) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(", ");
        }
        text.push_str(&item.to_string());
    }
    text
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
