// Practises: destructuring enum variants: unit, tuple-like and struct-like.
// RBE: match → Destructuring → enums

enum Command {
    Stay,
    Jump(i32),
    Move { dx: i32, dy: i32 },
    Teleport(i32, i32),
}

// Applies one command to a position.
fn apply(pos: (i32, i32), cmd: &Command) -> (i32, i32) {
    let (x, y) = pos;
    // TODO: `Stay` keeps the position, `Jump(h)` adds h to y, `Move { dx, dy }` adds both,
    // and `Teleport(x, y)` goes straight to (x, y).
    todo!()
}

fn main() {
    let program = [
        Command::Move { dx: 2, dy: 0 },
        Command::Jump(3),
        Command::Stay,
        Command::Teleport(10, 10),
    ];
    let mut pos = (0, 0);
    for cmd in &program {
        pos = apply(pos, cmd);
        println!("{pos:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands() {
        assert_eq!(apply((1, 1), &Command::Stay), (1, 1));
        assert_eq!(apply((1, 1), &Command::Jump(4)), (1, 5));
        assert_eq!(apply((1, 1), &Command::Move { dx: -1, dy: 2 }), (0, 3));
        assert_eq!(apply((1, 1), &Command::Teleport(7, -7)), (7, -7));
    }
}
