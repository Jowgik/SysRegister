//! The level an act entered by.

use crate::refusal::Refusal;

/// The level an act entered by (docs/design.md, section 4.4: "The act records its entry level"). The levels above the unit
/// are not built at the atoms, so the unit level is the only case.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// The act called a unit primitive directly.
    Unit,
}

base::numbered!(Level, number, Refusal::LevelUnknown, Unit = 1);
