//! Names a kind version as the engine holds it.

/// A kind version held, of whichever class it is: the unit crate's one enum of the classes (`unit::shelf::Stored`), named here as the
/// engine holds it, so a class added to the unit crate is a build error in every match over it and no second enum restates its
/// cases. What the engine reads of it is `HeldKind`'s.
pub use unit::shelf::Stored as Held;
