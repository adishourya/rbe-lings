const FROM_BINARY: u32 = 0b1111_1111;
const FROM_OCTAL: u32 = 0o377;
const FROM_HEX: u32 = 0xff;

fn low_nibble(x: u8) -> u8 {
    x & 0x0f
}

fn set_bit(x: u8, bit: u32) -> u8 {
    x | (1 << bit)
}

fn add_or_none(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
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
