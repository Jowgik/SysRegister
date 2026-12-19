//! Says what a node begun for a link is realized under.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::held_kind::HeldKind;
use crate::kind_rules::kinds::held_state::HeldState;
use crate::kind_rules::kinds::state_of::StateOf;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use record::start::Under;

impl WallKinds {
    /// What a node begun for a link of the node kind named `name` is realized under, and the attribute it states its state by: the
    /// membership kind in force.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a name no version of which is in force, or a kind that is no membership kind; the record atom's
    /// refusal of the name or the version.
    pub(crate) fn node_kind(&self, name: &str) -> Result<(Under, Uuid), Rule> {
        let held = self.in_force(name).ok_or(Rule::UnitOfNoKindInForce)?;
        match (held, held.state()) {
            (Held::Membership(_), StateOf::By(attribute)) => Ok((held.under()?, attribute)),
            (Held::Membership(_), StateOf::Stateless) | (Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_), StateOf::By(_) | StateOf::Stateless) => Err(Rule::UnitOfNoKindInForce),
        }
    }
}
