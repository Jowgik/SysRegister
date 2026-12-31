//! The comparison a unique text fact is held by (design.md 4.3; founder-rulings.md, 2026-11-29, his word "B"): the closed operator
//! set is exact or ignoring case, and a kind version seals the comparison it uses for each of its unique facts. An ignoring-case
//! comparison names a folding table, and the table is sealed with the version, so one version compares identically on every engine
//! that reads it: no `to_lowercase` whose data a later engine release could change is called, and every mapping here is written
//! once as the pinned table it is. Exact, the default, reads the value's own bytes.
//!
//! A comparison is data held in a kind's body (`records::Facets`), written and read back by this file's codec. It is not a rule
//! operator: the rule operators of `operators` compare stated values, and this one decides when two units of a kind hold one value
//! the kind declares unique (JG1213).

mod bytes;
mod compared;
pub mod comparison;
pub mod fold_table;
pub mod key;

pub use comparison::{Comparison, ComparisonCase};
pub use fold_table::FoldTable;
pub use key::{UniqueDeclaration, UniqueKey, UniquePart, UniqueValue};
