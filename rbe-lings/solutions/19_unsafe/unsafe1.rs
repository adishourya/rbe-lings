use std::slice;

union FloatBits {
    float: f32,
    integer: u32,
}

fn read_through_pointer() -> u32 {
    let x: u32 = 10;
    let raw_p: *const u32 = &x;
    // SAFETY: `raw_p` was made from a reference to `x`, which is still alive.
    unsafe { *raw_p }
}

fn add_one_through_pointer(x: &mut i32) {
    let p: *mut i32 = x;
    // SAFETY: `p` comes from a `&mut`, so it is valid and nothing else can touch `*x` meanwhile.
    unsafe { *p += 1 };
}

fn sum_from_raw_parts(v: &[u32]) -> u32 {
    let pointer = v.as_ptr();
    let length = v.len();
    // SAFETY: pointer and length come from one live slice of `u32`s, so they describe valid,
    // initialised memory of the right type for as long as `v` is borrowed.
    let rebuilt: &[u32] = unsafe { slice::from_raw_parts(pointer, length) };
    rebuilt.iter().sum()
}

fn bits_of(f: f32) -> u32 {
    let u = FloatBits { float: f };
    // SAFETY: every bit pattern is a valid `u32`, so reading the other field is fine.
    // (In real code, `f.to_bits()` does this without `unsafe`.)
    unsafe { u.integer }
}

fn float_from_bits(bits: u32) -> f32 {
    let u = FloatBits { integer: bits };
    // SAFETY: every 32-bit pattern is a valid `f32` (possibly a NaN).
    unsafe { u.float }
}

fn main() {
    let mut n = 41;
    add_one_through_pointer(&mut n);
    println!(
        "{} {} {}",
        read_through_pointer(),
        n,
        sum_from_raw_parts(&[1, 2, 3])
    );
    println!("1.0f32 is {:#010x}", bits_of(1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointers() {
        assert_eq!(read_through_pointer(), 10);
        let mut n = 41;
        add_one_through_pointer(&mut n);
        assert_eq!(n, 42);
    }

    #[test]
    fn raw_parts() {
        assert_eq!(sum_from_raw_parts(&[1, 2, 3, 4]), 10);
        assert_eq!(sum_from_raw_parts(&[]), 0);
    }

    #[test]
    fn unions() {
        assert_eq!(bits_of(1.0), 0x3f80_0000);
        assert_eq!(bits_of(-2.5), (-2.5f32).to_bits());
        assert_eq!(float_from_bits(0x3f80_0000), 1.0);
    }
}
