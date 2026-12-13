// Practises: integer literals in other bases, `_` separators, bitwise operators, overflow.
// RBE: Primitives → Literals and operators

// TODO: write these constants as literals in the base named by the constant, using
// `_` to group digits where it helps. All three equal 255.
const FROM_BINARY: u32 = todo!();
const FROM_OCTAL: u32 = todo!();
const FROM_HEX: u32 = todo!();

fn low_nibble(x: u8) -> u8 {
    // Keep only the lowest 4 bits (use `&`).
    todo!()
}

fn set_bit(x: u8, bit: u32) -> u8 {
    // Turn on bit number `bit` (use `|` and `<<`).
    todo!()
}

fn add_or_none(a: u8, b: u8) -> Option<u8> {
    // `a + b` panics on overflow in debug builds. Use `checked_add` instead.
    todo!()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases() {
        assert_eq!(FROM_BINARY, 255);
        assert_eq!(FROM_OCTAL, 255);
        assert_eq!(FROM_HEX, 255);
    }

    #[test]
    fn bits() {
        assert_eq!(low_nibble(0b1010_1111), 0b1111);
        assert_eq!(set_bit(0, 3), 8);
        assert_eq!(set_bit(1, 0), 1);
    }

    #[test]
    fn overflow() {
        assert_eq!(add_or_none(200, 55), Some(255));
        assert_eq!(add_or_none(200, 56), None);
    }
}
