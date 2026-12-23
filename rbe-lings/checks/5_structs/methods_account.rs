// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/5_structs/methods_account.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let mut a = Account { owner: String::from("Eve"), cents: 100 };
        assert_eq!(a.is_empty(), false, "is_empty() with 100 cents");
        a.deposit(50);
        assert_eq!(a.cents, 150, "the cents after deposit(50)");
        assert_eq!(a.withdraw(151), false, "withdraw(151) from 150");
        assert_eq!(a.cents, 150, "the cents after a withdrawal that failed");
        assert_eq!(a.withdraw(150), true, "withdraw(150) from 150");
        assert_eq!(a.is_empty(), true, "is_empty() with 0 cents");
        assert_eq!(a.close(), 0, "close() of an empty account");
    }
}
