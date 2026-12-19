//! An action's own fields.

use base::id::Uuid;
use record::start::Under;

/// An action's own fields, all but its facts and its leaf: what its leaf is the one formula of (`Action::leaf_of`), and what a row
/// read back from the store states (`Row::stored`). Plain data: every check of it is the leaf's and the parsers'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fields {
    /// The wall.
    pub(crate) wall: Uuid,
    /// The action's id.
    pub(crate) id: Uuid,
    /// The trigger that started it.
    pub(crate) trigger: Uuid,
    /// The act's node.
    pub(crate) node: Uuid,
    /// The writer's time.
    pub(crate) time: i64,
    /// The act's transaction.
    pub(crate) transaction: Uuid,
    /// What the action is realized under.
    pub(crate) under: Under,
}

impl Fields {
    /// The fields of an action, each given: a field left out is not a program, and the kind it is realized under is one of them.
    #[must_use]
    pub const fn new(wall: Uuid, id: Uuid, trigger: Uuid, node: Uuid, time: i64, transaction: Uuid, under: Under) -> Self {
        Self { wall, id, trigger, node, time, transaction, under }
    }
}
