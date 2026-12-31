//! The comparison operators of one type: `equal`, `not_equal`, `less_than`, `less_than_or_equal`, `greater_than`,
//! `greater_than_or_equal`, `between` and `implies`, each a method of the closed trait that names the types it is defined for,
//! so an operator has one home, its trait. Each is a pure function of its operands and returns an `Outcome`. The traits are
//! closed, so an operator a type does not take does not compile: a yes or no and a
//! span are equal or not, never below one another; a text is ordered by its UTF-8 bytes (no locale), bytes by their bytes, an
//! id by its 16 bytes (a version 7 id sorts by its time), a decimal by its value at any two scales (`Decimal::compare`: 1.50
//! equals 1.5, exact, with no float).

pub mod equatable;
pub mod logical;
pub mod ordered;

pub use equatable::Equatable;
pub use logical::Logical;
pub use ordered::Ordered;
