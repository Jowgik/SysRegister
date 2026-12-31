//! Holds the nodes of one membership kind as they stand after the act.

use crate::kind_rules::act_plan::laid::Laid;
use crate::kind_rules::act_plan::seen::Seen;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use operators::rule::Headcount;
use record::start::Under;
use std::borrow::Cow;
use std::collections::BTreeMap;
use unit::membership::{Node, Settling};
use unit::refusal::Refusal as KindRefusal;

/// The nodes of one membership kind as they stand after the act, as the kind judges them (`Laid`), and, for the nodes the act touches,
/// what the kind's node rules read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pin: Under,
    laid: Laid,
    seen: BTreeMap<Uuid, Seen>,
}

impl Block {
    /// The nodes of the kind `pin` names after the act, each whole, and those of them the act touches as the rules read them.
    #[must_use]
    pub const fn of(pin: Under, held: BTreeMap<Uuid, Node>, seen: BTreeMap<Uuid, Seen>) -> Self {
        Self { pin, laid: Laid::Whole(held), seen }
    }

    /// What the act changes of the nodes of the kind `pin` names, counted, and the nodes it touches as the rules read them.
    pub(super) const fn settling(pin: Under, after: Settling, seen: BTreeMap<Uuid, Seen>) -> Self {
        Self { pin, laid: Laid::Settling(after), seen }
    }

    /// The kind and version the nodes are pinned to.
    #[must_use]
    pub const fn pin(&self) -> &Under {
        &self.pin
    }

    /// The nodes after the act, as the kind judges them.
    #[must_use]
    pub const fn laid(&self) -> &Laid {
        &self.laid
    }

    /// The nodes the act touches, as the node rules read them.
    #[must_use]
    pub const fn seen(&self) -> &BTreeMap<Uuid, Seen> {
        &self.seen
    }

    /// How many members `node` holds after the act, of each kind, in each state.
    ///
    /// # Errors
    /// `NodeUnknown` for a node the block does not hold; `CountOverflows`, as the kinds pass it up.
    pub fn heads_of(&self, node: Uuid) -> Result<Cow<'_, Headcount>, Rule> {
        match &self.laid {
            Laid::Whole(held) => held.get(&node).ok_or(KindRefusal::NodeUnknown).and_then(Node::heads).map(Cow::Owned),
            Laid::Settling(after) => after.heads_of(node).ok_or(KindRefusal::NodeUnknown).map(Cow::Borrowed),
        }
        .map_err(Rule::Unit)
    }
}
