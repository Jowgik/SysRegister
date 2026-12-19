//! What the units' own functions made of one stored row.

use crate::refusal::Refusal;

/// What the units' own functions made of a stored row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recomputed {
    /// The leaf the row's fields give: the row's own when the row is honest.
    To([u8; 32]),
    /// The row's fields are refused, by the unit's own function or by the verifier: the engine's one typed refusal, with
    /// its code.
    Refused(Refusal),
    /// The unit's own check found the row states another leaf than its fields give, so the fields give no leaf of it.
    Differs,
    /// A later version whose predecessor row is gone: its leaf cannot be recomputed, so the seal names it unverifiable,
    /// beside the removal of its predecessor, which the commit that made it names.
    Unanchored,
}
