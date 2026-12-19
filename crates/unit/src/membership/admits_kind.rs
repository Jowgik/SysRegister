//! A member judged by its unit kind.

use crate::membership::kind::Membership;
use crate::membership::member_kinds::MemberKinds;
use crate::refusal::Refusal;

impl Membership {
    /// Whether a unit of the kind `kind` may be a member of a node of this kind.
    ///
    /// # Errors
    /// `MemberKindNotDeclared` when the kind declares its member kinds and `kind` is not one of them.
    pub fn admits_kind(&self, kind: &str) -> Result<(), Refusal> {
        match &self.member_kinds {
            MemberKinds::Undeclared => Ok(()),
            MemberKinds::Declared(kinds) if kinds.contains(kind) => Ok(()),
            MemberKinds::Declared(_other) => Err(Refusal::MemberKindNotDeclared),
        }
    }
}
