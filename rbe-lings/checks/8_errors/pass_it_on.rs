// Tries out the learner's functions. Kept apart from the exercise, because tests come later.

include!("../../exercises/8_errors/pass_it_on.rs");

#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod check {
    use super::*;

    #[test]
    fn the_checks() {
        let tea = Expense { name: String::from("Tea"), cents: 350 };
        assert_eq!(parse_line("Tea,350"), Ok(tea), "parse_line(\"Tea,350\")");
        assert_eq!(parse_line("Tea"), Err(String::from("no comma: Tea")), "parse_line(\"Tea\")");
        assert_eq!(parse_line("Tea,x"), Err(String::from("not a number: x")), "parse_line(\"Tea,x\")");
        assert_eq!(parse_all("a,1\nb,2"), Ok(vec![parse_line("a,1").unwrap(), parse_line("b,2").unwrap()]), "parse_all(\"a,1\\nb,2\")");
        assert_eq!(parse_all("a,1\nb"), Err(String::from("no comma: b")), "parse_all(\"a,1\\nb\")");
    }
}
