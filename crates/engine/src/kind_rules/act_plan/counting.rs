//! Counts the members of a node, and the nodes of a member, by reading each.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use operators::rule::Headcount;
use std::collections::BTreeSet;

impl ActPlan {
    /// The name of the kind `id`, a unit or a node, is pinned to and the state it stands in now: what it is counted by.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for an id that holds no kind, or a state never stated, taken back, sealed and not opened, or stated in a
    /// value that is no text; the refusal of `WallKinds::resolved`.
    pub(crate) fn stands(standing: &impl Standing, kinds: &WallKinds, id: Uuid) -> Result<(String, String), Rule> {
        let pin = match standing.pin_of(id) {
            Pinning::Under(pin) => pin,
            Pinning::GrantNode | Pinning::UnknownUnit => return Err(Rule::NodeStateUnreadable),
        };
        let state = Self::state_now(standing, id, Self::state_attribute(kinds, &pin)?)?;
        Ok((pin.name().to_owned(), state))
    }

    /// The members of `node`, those of `without` left out, counted by reading each: the answer of a standing that keeps no count, and of
    /// the writer's memory for an act judged under other kinds than its count is kept under.
    ///
    /// # Errors
    /// The refusal of `stands`; `CountOverflows`, as the kinds pass it up.
    pub(crate) fn members_read(standing: &impl Standing, kinds: &WallKinds, node: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        let mut heads = Headcount::none();
        for member in standing.members_of(node, kind).difference(without) {
            let (named, state) = Self::stands(standing, kinds, *member)?;
            heads.join(&named, &state)?;
        }
        Ok(heads)
    }

    /// The nodes of the kind named `kind` that hold `member`, those of `without` left out, counted by reading each: as `members_read`.
    ///
    /// # Errors
    /// As `members_read`.
    pub(crate) fn nodes_read(standing: &impl Standing, kinds: &WallKinds, member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        let mut heads = Headcount::none();
        for node in standing.nodes_holding(member).difference(without) {
            if standing.pin_of(*node).names(kind) {
                let (named, state) = Self::stands(standing, kinds, *node)?;
                heads.join(&named, &state)?;
            }
        }
        Ok(heads)
    }
}
