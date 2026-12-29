// Practises: `ref` and `ref mut` in patterns: borrow part of a value while destructuring it,
// instead of moving or copying it out.
// RBE: Scoping rules → Borrowing → The ref pattern

fn set_last(mut pair: (Box<u32>, u32)) -> (Box<u32>, u32) {
    {
        // TODO (1): this compiles, but the test fails. `mut last` binds a *copy* of the `u32`
        // (it's `Copy`), so the assignment changes the copy and `pair` is untouched. Bind a
        // mutable reference into `pair` instead, and assign through it.
        let (_, mut last) = pair;
        last = 2;
    }
    pair
}

fn name_len(maybe_name: Option<String>) -> (usize, Option<String>) {
    // TODO (2): doesn't compile: the pattern `Some(name)` moves the `String` out of
    // `maybe_name`, so `maybe_name` can't be returned afterwards. Borrow it in the pattern instead.
    let len = match maybe_name {
        Some(name) => name.len(),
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
    // TODO (3): fill in the pattern so that `y` is a `&mut i32` pointing at `p.y`, and the
    // assignment below flips its sign. Ignore `x` with `x: _`.
    let Point { .. } = p;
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
