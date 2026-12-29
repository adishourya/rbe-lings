fn sizes() -> [usize; 4] {
    // The suffix fixes the literal's type, and the binding takes the literal's type.
    let a = 7u8;
    let b = 7i64;
    let c = 7.0f32;
    let d = 7u128;
    [
        std::mem::size_of_val(&a),
        std::mem::size_of_val(&b),
        std::mem::size_of_val(&c),
        std::mem::size_of_val(&d),
    ]
}

fn defaults() -> (usize, usize) {
    let int = 1;
    let float = 1.0;
    (std::mem::size_of_val(&int), std::mem::size_of_val(&float))
}

fn main() {
    println!("{:?} {:?}", sizes(), defaults());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suffixed() {
        assert_eq!(sizes(), [1, 8, 4, 16]);
    }

    #[test]
    fn unsuffixed() {
        // With nothing to infer from, integers default to i32 and floats to f64.
        assert_eq!(defaults(), (4, 8));
    }
}
