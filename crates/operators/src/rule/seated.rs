//! The member as a context holds it.

use super::keyed::keyed;
use super::member::Member;
use base::fact::Fact;
use base::id::Uuid;
use std::collections::BTreeMap;

/// One member as a context holds it: absent, or its id and its facts keyed by attribute, so a fact is read by its key and
/// never searched for.
#[derive(Debug, Clone)]
pub enum Seated<'a> {
    /// No member.
    Absent,
    /// A member, by its id and its facts keyed by attribute.
    Present {
        /// The member's id.
        id: Uuid,
        /// The member's facts, keyed by attribute.
        facts: BTreeMap<Uuid, &'a Fact>,
    },
}

impl<'a> Seated<'a> {
    /// The member as the context holds it.
    pub(super) fn of(member: &Member<'a>) -> Self {
        match *member {
            Member::Absent => Self::Absent,
            Member::Present { id, facts } => Self::Present { id, facts: keyed(facts) },
        }
    }
}
