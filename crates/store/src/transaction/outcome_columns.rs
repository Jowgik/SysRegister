//! States which columns each outcome holds.

use crate::stored::Kind;
use crate::transaction::names::Column;
use transaction::outcome::Tag;

/// The outcome's columns, `Refusal` and `RefusalPath`, in the table's order with the kind each holds, and the one statement of
/// which of them each case holds (`held`): the table's check, the writer and the reader each read it, so no one of them states
/// the shape again.
impl Column {
    /// The outcome's columns, in the table's order, each with the kind it holds.
    #[must_use]
    pub(super) fn outcome() -> [(Self, Kind); 2] {
        [(Self::Refusal, Kind::Int), (Self::RefusalPath, Kind::Bytes)]
    }

    /// The one statement of which outcome columns each case holds: an applied transaction none, a refused one its cause's
    /// number and its pass path.
    pub(super) const fn held(case: &Tag) -> &'static [Self] {
        match case {
            Tag::Applied => &[],
            Tag::Refused => &[Self::Refusal, Self::RefusalPath],
        }
    }
}
