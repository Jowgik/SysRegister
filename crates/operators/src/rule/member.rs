//! The member a context is given.

use base::fact::Fact;
use base::id::Uuid;

/// One member of a node, when a rule reads one.
#[derive(Debug, Clone)]
pub enum Member<'a> {
    /// No member: an operand of the member is a missing fact.
    Absent,
    /// A member, by its id and its facts.
    Present {
        /// The member's id.
        id: Uuid,
        /// The member's facts.
        facts: &'a [Fact],
    },
}
