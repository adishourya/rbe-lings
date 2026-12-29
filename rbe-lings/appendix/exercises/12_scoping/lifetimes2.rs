// Practises: explicit lifetime parameters `<'a, 'b>`: the signature says which input a returned
// reference may borrow from, and the caller is checked against the signature, not the body.
// RBE: Scoping rules → Lifetimes → Explicit annotation
//
// `pick_first` always returns `x`, never `y`. But its signature puts both inputs and the output
// under one lifetime `'a`, which tells callers "the result may borrow from either input". So in
// `run`, the result must not outlive `inner`, and `run` fails to compile.
//
// TODO: fix the *signature* of `pick_first` so that it promises only what it does: `y` needs a
// lifetime of its own, unrelated to `'a`. Don't change `run` or the body.

fn pick_first<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
    println!("ignoring {y}");
    x
}

fn run() -> i32 {
    let outer = 10;
    let result;
    {
        let inner = 20;
        result = pick_first(&outer, &inner);
    }
    *result
}

fn main() {
    println!("{}", run());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_first() {
        assert_eq!(run(), 10);
    }
}
