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
    // A literal in a field pattern must match; `..` ignores the fields you don't mention.
    match p {
        Point { x: 0, y: 0 } => "origin",
        Point { x: 0, .. } => "on the y axis",
        Point { y: 0, .. } => "on the x axis",
        _ => "elsewhere",
    }
}

fn area(rect: &Rect) -> u32 {
    let Rect { width, height, .. } = rect;
    width * height
}

fn bottom_right(rect: &Rect) -> (i32, i32) {
    // Patterns nest, and `field: name` renames a field as it is bound.
    let Rect {
        top_left: Point { x: left, y: top },
        width,
        height,
    } = rect;
    (left + *width as i32, top + *height as i32)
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
