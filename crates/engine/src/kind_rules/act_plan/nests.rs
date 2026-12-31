//! Says whether the nodes of one kind are nested in another.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use record::start::Under;

impl ActPlan {
    /// Whether the nodes held under `outer` are of a kind nested in the kind named `inner` (design.md section 3: "the special member
    /// sits in the outer node, the rest in a node nested inside it"), read from the kind `outer` resolves to: a change of an inner node
    /// is then a change of the direction of the outer node that holds it.
    ///
    /// # Errors
    /// The refusal of `WallKinds::resolved`.
    pub(super) fn nests(kinds: &WallKinds, outer: &Under, inner: &str) -> Result<bool, Rule> {
        match &*kinds.resolved(outer)? {
            Held::Membership(kind) => Ok(kind.body().direction().inner() == Some(inner)),
            Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Ok(false),
        }
    }
}
