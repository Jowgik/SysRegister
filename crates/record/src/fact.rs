//! Fact (founder-rulings.md#value): an attribute and a value, asserted or retracted
//! by a transaction. The value is one typed variant of `FactValue`, each variant holding a value already parsed: no raw
//! text, bytes or number enters a fact. A fact is never a relation to another unit: "relation facts. no such thing in a
//! unit" (founder-rulings.md#place); units connect through nodes. A yes or no is a fact whose value is a flag. Which attributes a unit may take is its declaration, which is not in this crate (founder-rulings.md#fact-and-unit).

pub mod fact_row;
pub mod stance;
pub mod statement;

pub use fact_row::FactRow;
pub use stance::Stance;
pub use statement::Statement;
