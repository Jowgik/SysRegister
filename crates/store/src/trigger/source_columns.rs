//! States which columns each source case holds.

use crate::stored::Kind;
use crate::trigger::names::Column;
use trigger::source::SourceCase;

/// The source's columns, in the table's order with the kind each holds, and the one statement of which of them each source case
/// holds (`held`): the table's column definitions, its check of a case (`shape`), the writer (`source_cells`) and the reader
/// (`Reads for Row`) each read it, so no one of them states a case's columns again.
impl Column {
    /// The source's columns, in the table's order, each with the kind it holds.
    #[must_use]
    pub(super) fn source() -> [(Self, Kind); 7] {
        [
            (Self::ProofKey, Kind::Id),
            (Self::Proof, Kind::Bytes),
            (Self::CausedKind, Kind::Text),
            (Self::CausedVersion, Kind::Int),
            (Self::CausedTime, Kind::Time),
            (Self::CausedAct, Kind::Id),
            (Self::CausedNode, Kind::Id),
        ]
    }

    /// The one statement of which source columns each case holds, in the table's order.
    pub(super) const fn held(case: &SourceCase) -> &'static [Self] {
        match case {
            SourceCase::Signed => &[Self::ProofKey, Self::Proof],
            SourceCase::Time => &[Self::CausedKind, Self::CausedVersion, Self::CausedTime],
            SourceCase::Act => &[Self::CausedKind, Self::CausedVersion, Self::CausedAct],
            SourceCase::TimeOn => &[Self::CausedKind, Self::CausedVersion, Self::CausedTime, Self::CausedNode],
            SourceCase::ActOn => &[Self::CausedKind, Self::CausedVersion, Self::CausedAct, Self::CausedNode],
        }
    }
}
