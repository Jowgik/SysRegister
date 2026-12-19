//! One structural node as a command finds it.

use base::id::Uuid;
use base::mark::Read;
use node::Last as NodeLast;
use record::effect::Held;
use std::collections::BTreeMap;

/// One structural node as a command that changes its facts finds it: its row, its last version and its last statement of
/// each attribute.
#[derive(Debug)]
pub struct NodeHeld {
    pub(super) header: node::Header<Read>,
    pub(super) last: NodeLast,
    pub(super) facts: BTreeMap<Uuid, Held>,
}

impl NodeHeld {
    /// What the node's last statement of `attribute` says: never stated, asserted with a value, or taken back.
    pub(super) fn held(&self, attribute: Uuid) -> Held {
        match self.facts.get(&attribute) {
            Some(held) => held.clone(),
            None => Held::Never,
        }
    }
}
