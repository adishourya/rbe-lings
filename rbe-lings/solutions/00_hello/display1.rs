use std::fmt;

#[derive(Debug)]
struct Point2D {
    x: f64,
    y: f64,
}

impl fmt::Display for Point2D {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug)]
struct Complex {
    real: f64,
    imag: f64,
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // `{:+}` always prints the sign, so "-7.2" and "+7.2" both come out right.
        write!(f, "{}{:+}i", self.real, self.imag)
    }
}

fn main() {
    println!("{}", Point2D { x: 3.3, y: 7.2 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point() {
        assert_eq!(Point2D { x: 3.3, y: 7.2 }.to_string(), "(3.3, 7.2)");
    }

    #[test]
    fn complex() {
        assert_eq!(
            Complex {
                real: 3.3,
                imag: 7.2
            }
            .to_string(),
            "3.3+7.2i"
        );
        assert_eq!(
            Complex {
                real: 3.3,
                imag: -7.2
            }
            .to_string(),
            "3.3-7.2i"
        );
    }
}
