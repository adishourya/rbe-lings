// Practises: aliasing: at any moment, either any number of `&T` or exactly one `&mut T`, never
// both. A borrow lasts until its last use, so reordering code is often the fix.
// RBE: Scoping rules → Borrowing → Aliasing
//
// TODO: neither function compiles. For each, read which borrow is still alive when the
// conflicting one starts. Fix with the smallest change: no `.clone()`, and no new variables.

// Appends ten times the first element, and returns that first element.
fn grow(v: &mut Vec<i32>) -> i32 {
    // (1) `first` is a *reference into* the vector. `push` may reallocate the buffer, which
    // would leave `first` pointing at freed memory. We only need the number, not a reference.
    let first = &v[0];
    v.push(*first * 10);
    *first
}

struct Point {
    x: i32,
    y: i32,
}

fn alias() -> (i32, i32) {
    let mut point = Point { x: 1, y: 2 };
    let borrowed = &point;
    let another = &point;
    // (2) Two immutable borrows are fine. But they are still used below (in `before`), so they're
    // alive when `mutable` is created. Move one line so that they're not.
    let mutable = &mut point;
    mutable.x = 5;
    mutable.y = 7;
    let before = borrowed.x + another.y;
    (before, point.x + point.y)
}

fn main() {
    let mut v = vec![4, 2];
    println!("{} {:?}", grow(&mut v), v);
    println!("{:?}", alias());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows() {
        let mut v = vec![4, 2];
        assert_eq!(grow(&mut v), 4);
        assert_eq!(v, [4, 2, 40]);
    }

    #[test]
    fn aliasing() {
        assert_eq!(alias(), (3, 12));
    }
}
