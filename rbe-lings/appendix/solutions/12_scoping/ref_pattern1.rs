fn set_last(mut pair: (Box<u32>, u32)) -> (Box<u32>, u32) {
    {
        // `ref mut` borrows the field in place; `mut last` would have copied it.
        let (_, ref mut last) = pair;
        *last = 2;
    }
    pair
}

fn name_len(maybe_name: Option<String>) -> (usize, Option<String>) {
    // `ref name` is a `&String` into `maybe_name`, which therefore stays whole.
    // (`match &maybe_name { Some(name) => ... }` does the same via match ergonomics.)
    let len = match maybe_name {
        Some(ref name) => name.len(),
        None => 0,
    };
    (len, maybe_name)
}

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn mirror_y(mut p: Point) -> Point {
    let Point { x: _, ref mut y } = p;
    *y = -*y;
    p
}

fn main() {
    println!("{:?}", set_last((Box::new(5), 3)));
    println!("{:?}", name_len(Some(String::from("Ferris"))));
    println!("{:?}", mirror_y(Point { x: 1, y: 2 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last() {
        let (boxed, last) = set_last((Box::new(5), 3));
        assert_eq!((*boxed, last), (5, 2));
    }

    #[test]
    fn names() {
        assert_eq!(
            name_len(Some(String::from("Ferris"))),
            (6, Some(String::from("Ferris")))
        );
        assert_eq!(name_len(None), (0, None));
    }

    #[test]
    fn mirror() {
        assert_eq!(mirror_y(Point { x: 1, y: 2 }), Point { x: 1, y: -2 });
    }
}
