// Practises: destructuring structs, including nested ones, renaming fields and ignoring the rest
// with `..`.
// RBE: match → Destructuring → structs

struct Point {
    x: i32,
    y: i32,
}

struct Rect {
    top_left: Point,
    width: u32,
    height: u32,
}

fn where_is(p: &Point) -> &'static str {
    // TODO: match on `p`. `Point { x: 0, y: 0 }` is "origin", a point with x == 0 is
    // "on the y axis", with y == 0 is "on the x axis", anything else is "elsewhere".
    // Use `..` for the field you don't care about.
    todo!()
}

fn area(rect: &Rect) -> u32 {
    // TODO: pull `width` and `height` out with one `let Rect { ... } = rect;`, ignoring the rest.
    todo!()
}

// The bottom-right corner (y grows downwards).
fn bottom_right(rect: &Rect) -> (i32, i32) {
    // TODO: destructure the nested `top_left` point too, renaming its fields:
    // `let Rect { top_left: Point { x: left, y: top }, width, height } = rect;`
    todo!()
}

fn main() {
    let r = Rect {
        top_left: Point { x: 1, y: 2 },
        width: 3,
        height: 4,
    };
    println!(
        "{} {} {:?}",
        where_is(&r.top_left),
        area(&r),
        bottom_right(&r)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places() {
        assert_eq!(where_is(&Point { x: 0, y: 0 }), "origin");
        assert_eq!(where_is(&Point { x: 0, y: 5 }), "on the y axis");
        assert_eq!(where_is(&Point { x: -2, y: 0 }), "on the x axis");
        assert_eq!(where_is(&Point { x: 1, y: 1 }), "elsewhere");
    }

    #[test]
    fn rects() {
        let r = Rect {
            top_left: Point { x: -1, y: 2 },
            width: 3,
            height: 4,
        };
        assert_eq!(area(&r), 12);
        assert_eq!(bottom_right(&r), (2, 6));
    }
}
