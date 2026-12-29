fn build() -> i32 {
    let mut score = 7;
    score += 1;

    {
        let score = score;
        // Frozen: only reading is allowed here.
        assert_eq!(score, 8);
    }

    score += 2;
    score
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built() {
        assert_eq!(build(), 10);
    }
}
