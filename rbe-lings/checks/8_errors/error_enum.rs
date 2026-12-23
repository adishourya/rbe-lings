// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/8_errors/error_enum.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        assert_eq!(buy(1, 300), Ok(50), "buy(1, 300)");
        assert_eq!(buy(9, 300), Err(TicketError::UnknownZone(9)), "buy(9, 300)");
        assert_eq!(buy(2, 350), Err(TicketError::TooLittle { missing: 50 }), "buy(2, 350)");
        assert_eq!(message(&TicketError::UnknownZone(9)), "There is no zone 9", "message(&UnknownZone(9))");
        assert_eq!(message(&TicketError::TooLittle { missing: 50 }), "Please add 50 cents", "the message for 50 cents missing");
    }
}
