//! A member of a node: a unit of any of the five atoms, named by its issued id (many to many, founder-rulings.md#place).
//!
//! The atom a member is of is a case of `Atom`, stored by the shape of the membership row (one reference column for each atom,
//! the column that holds the id is the atom) and never as text read back by matching ("matching text is not allowed. we don't
//! do mapper guesser.").

pub mod atom;
pub mod meets;
mod member_bytes;

pub use atom::Atom;
pub use meets::Member;
