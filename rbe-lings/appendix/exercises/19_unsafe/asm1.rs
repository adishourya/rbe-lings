// Practises: inline assembly with `std::arch::asm!`: `in`, `out`, `inout` and `lateout`
// operands, named operands, a scratch register (`out(reg) _`), and explicit registers.
// RBE: Unsafe Operations → Inline assembly
//
// x86_64 only (the default Intel syntax: `add dst, src` means dst = dst + src).
// `five` is done as an example. Fill in the three `todo!()`s; each is one `asm!` call.

#[cfg(target_arch = "x86_64")]
use std::arch::asm;

#[cfg(target_arch = "x86_64")]
fn five() -> u64 {
    let x: u64;
    // SAFETY: only writes a register the compiler picked for `x`.
    unsafe {
        asm!("mov {}, 5", out(reg) x);
    }
    x
}

// TODO: `a + b` with a single `add` instruction: `a` is `inout(reg)`, `b` is `in(reg)`.
// (Overflow wraps, as it does in the CPU.)
#[cfg(target_arch = "x86_64")]
fn add(a: u64, b: u64) -> u64 {
    todo!()
}

// TODO: `x * 6` without `mul`, as on the page: copy x to a scratch register `tmp`, shift `tmp`
// left by 1 (x2) and `x` left by 2 (x4), then add them. Use named operands:
//     x = inout(reg) x, tmp = out(reg) _,
#[cfg(target_arch = "x86_64")]
fn times6(x: u64) -> u64 {
    todo!()
}

// TODO: the full 128-bit product. `mul {}` multiplies its operand by `rax` and puts the
// result in `rdx:rax` (high half in rdx). So pass `b` in `rax` and read `lo` back from it
// with `inlateout("rax") b => lo`, and read `hi` with `lateout("rdx") hi`.
#[cfg(target_arch = "x86_64")]
fn mul_wide(a: u64, b: u64) -> u128 {
    todo!()
}

fn main() {
    #[cfg(target_arch = "x86_64")]
    println!(
        "{} {} {} {}",
        five(),
        add(2, 3),
        times6(7),
        mul_wide(u64::MAX, 2)
    );
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(five(), 5);
    }

    #[test]
    fn adding() {
        assert_eq!(add(3, 5), 8);
        assert_eq!(add(u64::MAX, 2), 1);
    }

    #[test]
    fn shifting() {
        assert_eq!(times6(4), 24);
        assert_eq!(times6(0), 0);
    }

    #[test]
    fn wide() {
        assert_eq!(mul_wide(6, 7), 42);
        assert_eq!(mul_wide(u64::MAX, u64::MAX), u128::from(u64::MAX) * u128::from(u64::MAX));
    }
}
