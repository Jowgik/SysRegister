//! An outcome as fields of a leaf.

use super::came_to::Outcome;
use super::cause::Cause;
use super::tag::Tag;
use base::leaf::Field;

impl<C: Cause> Outcome<C> {
    /// The outcome and its cause as three fields of a leaf, in the one form the store holds it too: a cause is its number
    /// (`Cause::number`) and its pass path (`Passed::passage_bytes`), both absent for an applied transaction.
    pub(crate) fn fields(&self) -> [Field<'static>; 3] {
        match self {
            Self::Applied => [Field::Int(Tag::Applied.number()), Field::Absent, Field::Absent],
            Self::Refused(cause) => [Field::Int(Tag::Refused.number()), Field::Int(cause.number()), Field::Bytes(cause.passage_bytes().into())],
        }
    }
}
