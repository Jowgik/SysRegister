//! A membership kind grown by the optional rules a developer declares.

use crate::membership::duplicates::Duplicates;
use crate::membership::kind::Membership;
use crate::membership::member_kinds::MemberKinds;
use crate::membership::pairs::Pairs;
use crate::membership::states_named::named;
use crate::refusal::Refusal;

impl Membership {
    /// The kind with pair uniqueness: a pair of members joins once, so no two members are in two nodes together. A developer's
    /// declaration; Jowgik asks for none.
    #[must_use]
    pub fn pairs_once(mut self) -> Self {
        self.pairs = Pairs::Once;
        self
    }

    /// The kind with its member kinds declared (design.md section 3: a Membership kind declares its member kinds): only a unit of
    /// one of `kinds` may join a node of it, judged by `admits_kind` wherever a node changes.
    ///
    /// # Errors
    /// `StatesNone` for no kind named, `StateRepeated` for a kind named twice, or the abstract unit's refusal of a name a text column
    /// does not hold.
    pub fn of_member_kinds(mut self, kinds: &[&str]) -> Result<Self, Refusal> {
        self.member_kinds = MemberKinds::Declared(named(kinds)?);
        Ok(self)
    }

    /// The kind that refuses duplicate nodes: no two nodes hold exactly the same members. A developer's declaration; Jowgik asks
    /// for none. Judged at every join, leave and in the held design.
    #[must_use]
    pub fn no_duplicate_nodes(mut self) -> Self {
        self.duplicates = Duplicates::Refused;
        self
    }
}
