// Practises: macros as a small domain-specific language (DSL) with your own syntax.
// RBE: macro_rules! → DSL (Domain Specific Languages)

// The unit after the number picks the rule; to the caller it reads like a sentence.
macro_rules! meters {
    ($n:literal km) => {
        f64::from($n) * 1000.0
    };
    ($n:literal m) => {
        f64::from($n)
    };
    ($n:literal cm) => {
        f64::from($n) / 100.0
    };
}

macro_rules! check {
    ($x:ident between $lo:literal and $hi:literal) => {
        ($lo..=$hi).contains(&$x)
    };
}

fn main() {
    println!("{} m", meters!(3 km) + meters!(20 m) + meters!(50 cm));
    let speed = 42;
    println!("{}", check!(speed between 30 and 50));
}

#[cfg(test)]
mod tests {
    #[test]
    fn distances() {
        assert_eq!(meters!(3 km), 3000.0);
        assert_eq!(meters!(2.5 km), 2500.0);
        assert_eq!(meters!(20 m), 20.0);
        assert_eq!(meters!(50 cm), 0.5);
        assert_eq!(meters!(1 km) + meters!(1 m) + meters!(100 cm), 1002.0);
    }

    #[test]
    fn ranges() {
        let speed = 42;
        assert!(check!(speed between 30 and 50));
        assert!(!check!(speed between 0 and 41));
        assert!(check!(speed between 42 and 42));
    }
}
