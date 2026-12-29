// Practises: phantom type parameters with `PhantomData<T>`: a type parameter that takes no space
// at runtime but is still checked at compile time.
// RBE: Generics → Phantom type parameters
//
// A database has a `users` table and an `orders` table, and both use plain `u32` ids. An
// `Id<User>` and an `Id<Order>` should be different types, so you can't pass one for the other.

use std::marker::PhantomData;

// Marker types: enums with no variants can never be created; they only exist to be named.
#[derive(Debug, Clone, Copy, PartialEq)]
enum User {}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {}

// TODO: "parameter `T` is never used". Rust rejects a type parameter that no field mentions.
// Add a field `table: PhantomData<T>` (`new` already fills it in).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Id<T> {
    raw: u32,
}

impl<T> Id<T> {
    fn new(raw: u32) -> Self {
        Id {
            raw,
            table: PhantomData,
        }
    }
}

// Order 4217 was placed by user 42: the owner id is the order id without its last two digits.
fn owner_of(order: Id<Order>) -> Id<User> {
    Id::new(order.raw / 100)
}

fn main() {
    let order: Id<Order> = Id::new(4217);
    let user = owner_of(order);
    println!("{order:?} belongs to {user:?}");
    // Try it: `owner_of(user)` and `order == user` are both compile errors.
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
        // `PhantomData` has size 0, so an `Id` is exactly as big as its `u32`.
        assert_eq!(std::mem::size_of::<Id<User>>(), std::mem::size_of::<u32>());
    }
}
