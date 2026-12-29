fn grow(v: &mut Vec<i32>) -> i32 {
    // Copying the `i32` out means no borrow of `v` is held across `push`.
    let first = v[0];
    v.push(first * 10);
    first
}

struct Point {
    x: i32,
    y: i32,
}

fn alias() -> (i32, i32) {
    let mut point = Point { x: 1, y: 2 };
    let borrowed = &point;
    let another = &point;
    // The last use of the shared borrows comes first, so they have ended before `&mut point`.
    let before = borrowed.x + another.y;
    let mutable = &mut point;
    mutable.x = 5;
    mutable.y = 7;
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
