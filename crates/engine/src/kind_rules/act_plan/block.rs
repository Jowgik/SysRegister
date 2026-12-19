//! Holds the nodes of one membership kind as they stand after the act.

use crate::kind_rules::act_plan::seen::Seen;
use base::id::Uuid;
use record::start::Under;
use std::collections::BTreeMap;
use unit::membership::Node;

/// The nodes of one membership kind as they stand after the act: each node as the kind judges it (`Node`: its state and its
/// members, each with its own state), and, for the nodes the act touches, what the kind's node rules read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pin: Under,
    held: BTreeMap<Uuid, Node>,
    seen: BTreeMap<Uuid, Seen>,
}

impl Block {
    /// The nodes of the kind `pin` names after the act, and those of them the act touches as the rules read them.
    #[must_use]
    pub const fn of(pin: Under, held: BTreeMap<Uuid, Node>, seen: BTreeMap<Uuid, Seen>) -> Self {
        Self { pin, held, seen }
    }

    /// The kind and version the nodes are pinned to.
    #[must_use]
    pub const fn pin(&self) -> &Under {
        &self.pin
    }

    /// Each node after the act, as the kind judges it.
    #[must_use]
    pub const fn held(&self) -> &BTreeMap<Uuid, Node> {
        &self.held
    }

    /// The nodes the act touches, as the node rules read them.
    #[must_use]
    pub const fn seen(&self) -> &BTreeMap<Uuid, Seen> {
        &self.seen
    }
}
