//! Format (founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."): the classes a text may be made
//! of, at least one. A format is the set of its typed classes (`Class`): a declaration states it by its classes (`of`,
//! `every`), and the bits exist only where a declaration is stored or encoded, read back by `parse` and written by
//! `bits`, so no caller states a format by a raw number.

mod admits;
mod bits;
mod classes;
mod every_bit;

pub use admits::{admits, admits_text};
pub use bits::bits;
pub(crate) use bits::parse;
pub use classes::{every, first, of};
