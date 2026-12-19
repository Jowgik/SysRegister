//! A content as the wall writer expands it.

use crate::command::content::Content;
use crate::command::realized::Realized;
use crate::kind_rules::kinds::WallKinds;

impl Content {
    /// The content as the wall writer expands it (docs/design.md 4.2: "the change set is the operation's own expansion"): a content that
    /// calls no operation kind is itself; one that calls a kind is the kind's expansion of the call's arguments and no other change set
    /// (`Naming::expand`), made at `time`. A caller hands in no part of a change set for a call: a start, a change, a path, a membership,
    /// a declaration, an ending or a key beside the call is refused, so the call's content is the expansion and nothing a caller wrote.
    ///
    /// # Errors
    /// `OperationNotOne` of the node atom for a call that carries a change set of the caller's; the kind refusals of `Naming::expand`.
    pub(crate) fn expanded(&self, kinds: &WallKinds, time: i64) -> Result<Self, crate::cause::Cause> {
        let naming = match &self.calling {
            Realized::Kind(naming) => naming,
            Realized::Generic => return Ok(self.clone()),
        };
        let handed = !self.starts.is_empty()
            || !self.changes.is_empty()
            || !self.moves.is_empty()
            || !self.links.is_empty()
            || !self.declarations.is_empty()
            || !self.endings.is_empty()
            || !self.keyings.is_empty()
            || !self.erasures().is_empty()
            || self.carries_kind();
        if handed {
            return Err(crate::cause::Cause::of_node(node::refusal::Refusal::OperationNotOne));
        }
        naming.expand(self.clone(), kinds, time).map_err(crate::cause::Cause::Kind)
    }
}
