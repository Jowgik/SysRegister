//! Makes the body of a membership kind.

use crate::definitions::Fault;
use crate::definitions::kind_file::KindFile;
use crate::definitions::whole_file::Definitions;
use crate::names::Names;
use base::id::Uuid;
use unit::records::Sensitivity;
use unit::shelf::Class as KindClass;

impl Definitions {
    /// The body of a membership kind and its class, made by the membership atom's own door (`membership_def::MembershipFile::compile`):
    /// the file's membership part states the node's states, its member states, its member kinds, a count rule per pair and its pair
    /// rules, and the node's other facts are the kind's facts beside its state.
    ///
    /// # Errors
    /// `ShapeWrong` when a membership kind states no membership part; `FactNameMalformed` for a fact's name; the unit crate's own
    /// refusal, passed whole.
    pub(super) fn membership(kind: &KindFile, names: &Names, state: Uuid, marked: Sensitivity) -> Result<(KindClass, Vec<u8>), Fault> {
        let part = kind.membership.as_ref().ok_or(Fault::ShapeWrong)?;
        let mut facts: Vec<(Uuid, Sensitivity)> = Vec::new();
        for fact in kind.facts.iter().filter(|fact| fact.name != kind.state) {
            facts.push((names.attribute(&fact.name).map_err(|refused| refused.fault())?, fact.mark()));
        }
        let body = part.compile(state, marked, kind.access.access(), &facts).map_err(Fault::Kind)?;
        Ok((KindClass::Membership, body))
    }
}
