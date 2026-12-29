// Practises: literal suffixes (`7u8`, `7.0f32`) and the types unsuffixed literals default to.
// RBE: Types → Literals
//
// `std::mem::size_of_val(&x)` tells you how many bytes `x` takes up.

fn sizes() -> [usize; 4] {
    // TODO: add a suffix to each literal so the sizes match the test (1, 8, 4 and 16 bytes).
    // Don't add type annotations to the `let`s: the suffix alone has to do it.
    let a = 7;
    let b = 7;
    let c = 7.0;
    let d = 7;
    [
        std::mem::size_of_val(&a),
        std::mem::size_of_val(&b),
        std::mem::size_of_val(&c),
        std::mem::size_of_val(&d),
    ]
}

// No suffixes and nothing else to infer from: the defaults apply.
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
        // TODO: how many bytes do an unsuffixed integer and an unsuffixed float take?
        assert_eq!(defaults(), (0, 0));
    }
}
