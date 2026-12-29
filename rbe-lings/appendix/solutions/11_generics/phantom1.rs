use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq)]
enum User {}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {}

// `PhantomData<T>` "uses" `T` for the type checker without storing a `T`. Now `Id<User>` and
// `Id<Order>` are different types with the same runtime layout.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Id<T> {
    raw: u32,
    table: PhantomData<T>,
}

impl<T> Id<T> {
    fn new(raw: u32) -> Self {
        Id {
            raw,
            table: PhantomData,
        }
    }
}

fn owner_of(order: Id<Order>) -> Id<User> {
    Id::new(order.raw / 100)
}

fn main() {
    let order: Id<Order> = Id::new(4217);
    let user = owner_of(order);
    println!("{order:?} belongs to {user:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners() {
        assert_eq!(owner_of(Id::new(4217)), Id::<User>::new(42));
        assert_eq!(owner_of(Id::new(99)).raw, 0);
    }

    #[test]
    fn costs_nothing() {
        assert_eq!(std::mem::size_of::<Id<User>>(), std::mem::size_of::<u32>());
    }
}
