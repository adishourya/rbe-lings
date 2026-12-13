use std::alloc::Layout;

// Rounds `n` up to the next multiple of `align` (a power of two).
fn align_up(n: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    // `align - 1` is a mask of the low bits; adding it and clearing them rounds up. Works only
    // because `align` is a power of two.
    (n + align - 1) & !(align - 1)
}

fn repr_c_layout(fields: &[Layout]) -> (Layout, Vec<usize>) {
    let mut offset = 0;
    let mut align = 1;
    let mut offsets = Vec::with_capacity(fields.len());
    for f in fields {
        offset = align_up(offset, f.align());
        offsets.push(offset);
        offset += f.size();
        align = align.max(f.align());
    }
    // Trailing padding: in an array of these structs, element 1 must start aligned too.
    // (`Layout::extend` + `pad_to_align` do the same thing in std.)
    let size = align_up(offset, align);
    (Layout::from_size_align(size, align).unwrap(), offsets)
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
        assert_eq!(sa::<u16>(), (2, 2));
        // Arrays have no padding between elements: the element size already includes it.
        assert_eq!(sa::<[u16; 3]>(), (6, 2));
        assert_eq!(sa::<(u8, u32)>(), (8, 4));
        // tag at 0, 3 bytes padding, len at 4, flag at 8, 3 bytes padding to a multiple of 4.
        assert_eq!(sa::<Header>(), (12, 4));
        // Rust is free to reorder fields: big ones first, then the two bytes, then padding.
        assert_eq!(sa::<Unordered>(), (16, 8));
        // The null-pointer niche: `None` is stored as null, so no extra tag.
        assert_eq!(sa::<Option<Box<u8>>>(), (8, 8));
        assert_eq!(sa::<()>(), (0, 1));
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
