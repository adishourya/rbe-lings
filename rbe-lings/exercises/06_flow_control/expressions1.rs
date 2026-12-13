// Practises: blocks are expressions; the last expression is the block's value, and a trailing
// semicolon turns it into a statement (the block's value becomes `()`).
// RBE: Expressions

fn fence_length(width: u32, height: u32) -> u32 {
    let sides = {
        let top_and_bottom = 2 * width;
        let left_and_right = 2 * height;
        // TODO: this doesn't compile: `sides` ends up as `()`. Change one character.
        top_and_bottom + left_and_right;
    };
    // One post at each corner adds a metre.
    sides + 4
}

fn mystery(x: i32) -> i32 {
    let y = {
        let square = x * x;
        let cube = square * x;
        cube + square + x
    };
    let z = {
        let y = y / 5;
        y - x
    };
    y + z
}

fn main() {
    println!("{} {}", fence_length(3, 2), mystery(2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fence() {
        assert_eq!(fence_length(3, 2), 14);
        assert_eq!(fence_length(0, 0), 4);
    }

    #[test]
    fn predict() {
        // TODO: work out `mystery(5)` by hand, then put it here.
        assert_eq!(mystery(5), 0);
    }
}
