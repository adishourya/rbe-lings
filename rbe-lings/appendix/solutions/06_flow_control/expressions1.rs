fn fence_length(width: u32, height: u32) -> u32 {
    let sides = {
        let top_and_bottom = 2 * width;
        let left_and_right = 2 * height;
        // No semicolon: this expression is the value of the block.
        top_and_bottom + left_and_right
    };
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
        // y = 125 + 25 + 5 = 155. Inside the second block, `y` is shadowed by 155 / 5 = 31,
        // so z = 31 - 5 = 26; outside the block `y` is 155 again.
        assert_eq!(mystery(5), 181);
    }
}
