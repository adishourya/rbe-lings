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

#[cfg(target_arch = "x86_64")]
fn add(mut a: u64, b: u64) -> u64 {
    // `inout` uses one register for both reading `a` and writing the sum back into it.
    // SAFETY: plain register arithmetic; no memory or stack is touched.
    unsafe {
        asm!("add {0}, {1}", inout(reg) a, in(reg) b, options(pure, nomem, nostack));
    }
    a
}

#[cfg(target_arch = "x86_64")]
fn times6(mut x: u64) -> u64 {
    // `out(reg) _` asks for a scratch register whose final value we throw away.
    // SAFETY: plain register arithmetic; no memory or stack is touched.
    unsafe {
        asm!(
            "mov {tmp}, {x}",
            "shl {tmp}, 1",
            "shl {x}, 2",
            "add {x}, {tmp}",
            x = inout(reg) x,
            tmp = out(reg) _,
            options(pure, nomem, nostack),
        );
    }
    x
}

#[cfg(target_arch = "x86_64")]
fn mul_wide(a: u64, b: u64) -> u128 {
    let lo: u64;
    let hi: u64;
    // `mul` always uses rax and rdx, so those can't be left to the register allocator.
    // `late` means the output is written only after all inputs are read, so the compiler may
    // reuse an input's register for it.
    // SAFETY: plain register arithmetic; no memory or stack is touched.
    unsafe {
        asm!(
            "mul {}",
            in(reg) a,
            inlateout("rax") b => lo,
            lateout("rdx") hi,
            options(pure, nomem, nostack),
        );
    }
    (u128::from(hi) << 64) | u128::from(lo)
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
        assert_eq!(
            mul_wide(u64::MAX, u64::MAX),
            u128::from(u64::MAX) * u128::from(u64::MAX)
        );
    }
}
