// Practises: freezing: shadowing a mutable binding with an immutable one of the same name.
// RBE: Variable Bindings → Freezing

fn build() -> i32 {
    let mut score = 7;

    {
        // Freeze `score`: inside this block the name refers to an immutable copy.
        let score = score;
        // TODO: this line is an error. Move it so the final result is still 10.
        score += 1;
    }

    // Out of the block, `score` is the mutable binding again.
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
