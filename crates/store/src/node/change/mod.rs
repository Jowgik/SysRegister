//! The memberships table: the store holds the shape and no text. The member's atom is the column its id is written in (one
//! reference column for each atom, a check that exactly one is set, a reference of each column to the table of its atom);
//! join or leave is a typed flag.

pub mod names;
mod row;

pub use names::{Column, Constraint};
