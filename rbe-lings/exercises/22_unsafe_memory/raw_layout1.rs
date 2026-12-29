// GOAL
//   Practise size, alignment and padding: predicting `size_of`/`align_of`, rounding up to an
//   alignment, and computing a `#[repr(C)]` struct layout by hand.
//
// DO
//   1. Predict the (size, align) pairs in the test `predict` (replace the (0, 0)s). Assume a
//      64-bit target.
//   2. Fill in `align_up`.
//   3. Fill in `repr_c_layout`: lay the fields out in order, each at the next offset that is a
//      multiple of its alignment; the struct's alignment is the largest field alignment, and its
//      size is rounded up to a multiple of that. Return the overall `Layout` and each field's
//      offset.
//
// RULES
//   - Leave `main` as it is. In the tests, change only what the steps say.
//
// PRINTS, when it's right
//   Layout { size: 8, align: 4 (1 << 2) } [0, 4]
//
// `rbe` also runs the tests at the bottom of this file.

use std::alloc::Layout;

// Rounds `n` up to the next multiple of `align` (a power of two).
fn align_up(n: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    todo!()
}

fn repr_c_layout(fields: &[Layout]) -> (Layout, Vec<usize>) {
    todo!()
}

#[allow(dead_code)]
#[repr(C)]
struct Header {
    tag: u8,
    len: u32,
    flag: bool,
}

#[allow(dead_code)]
struct Unordered {
    tag: u8,
    len: u64,
    flag: bool,
}

fn main() {
    let (layout, offsets) = repr_c_layout(&[Layout::new::<u8>(), Layout::new::<u32>()]);
    println!("{layout:?} {offsets:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sa<T>() -> (usize, usize) {
        (size_of::<T>(), align_of::<T>())
    }

    #[test]
    fn predict() {
        assert_eq!(sa::<u16>(), (0, 0));
        assert_eq!(sa::<[u16; 3]>(), (0, 0));
        assert_eq!(sa::<(u8, u32)>(), (0, 0));
        assert_eq!(sa::<Header>(), (0, 0));
        // Rust is free to reorder fields: big ones first, then the two bytes, then padding.
        assert_eq!(sa::<Unordered>(), (0, 0));
        assert_eq!(sa::<Option<Box<u8>>>(), (0, 0));
        assert_eq!(sa::<()>(), (0, 0));
    }

    #[test]
    fn aligns() {
        assert_eq!(align_up(0, 8), 0);
        assert_eq!(align_up(1, 8), 8);
        assert_eq!(align_up(8, 8), 8);
        assert_eq!(align_up(13, 4), 16);
        assert_eq!(align_up(13, 1), 13);
        assert_eq!(align_up(65, 64), 128);
    }

    #[test]
    fn repr_c() {
        let fields = [
            Layout::new::<u8>(),
            Layout::new::<u32>(),
            Layout::new::<bool>(),
        ];
        let (layout, offsets) = repr_c_layout(&fields);
        assert_eq!(offsets, [0, 4, 8]);
        assert_eq!(layout, Layout::new::<Header>());

        let fields = [
            Layout::new::<u16>(),
            Layout::new::<u64>(),
            Layout::new::<[u8; 3]>(),
        ];
        let (layout, offsets) = repr_c_layout(&fields);
        assert_eq!(offsets, [0, 8, 16]);
        assert_eq!((layout.size(), layout.align()), (24, 8));

        let (layout, offsets) = repr_c_layout(&[]);
        assert!(offsets.is_empty());
        assert_eq!((layout.size(), layout.align()), (0, 1));
    }
}
