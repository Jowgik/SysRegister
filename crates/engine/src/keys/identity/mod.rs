//! Names one personal value, so that its key is found again by the same name.

mod bytes;
pub mod owner;

use base::id::Uuid;

/// The identity of one personal value: the isolation unit it belongs to (a wall today), the transaction that wrote it, the unit
/// or node it is a fact of, its attribute, and which of an act's writes it is. Every part is decided once, at the write, so a
/// replay over the same key service seals the same value to the same stored key and bytes (core-rules.md bar 2), and erasure
/// names the same value again to delete its key. Made by `fact`, `node` or `command`, never by a caller (design.md section 10).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ValueId {
    wall: Uuid,
    tx: Uuid,
    holder: Uuid,
    attribute: Uuid,
    slot: u64,
}

impl ValueId {
    /// The value of the fact `attribute` that transaction `tx` states about `unit` in `wall`.
    #[must_use]
    pub const fn fact(wall: Uuid, tx: Uuid, unit: Uuid, attribute: Uuid) -> Self {
        Self { wall, tx, holder: unit, attribute, slot: 0 }
    }

    /// The value of the fact `attribute` a node of `wall` states in `tx`, for the node `node`.
    #[must_use]
    pub const fn node(wall: Uuid, tx: Uuid, node: Uuid, attribute: Uuid) -> Self {
        Self { wall, tx, holder: node, attribute, slot: 1 }
    }

    /// The value of the fact `attribute` of an act's own trigger, action or transaction in `tx` of `wall`: owned by the wall, so
    /// an erasure naming the wall and the fact destroys it, with its command copies.
    #[must_use]
    pub const fn command_fact(wall: Uuid, tx: Uuid, attribute: Uuid) -> Self {
        Self { wall, tx, holder: wall, attribute, slot: 0 }
    }

    /// The `slot`th personal value a command of `tx` in `wall` stores whole that no fact row holds sealed: a call's argument, or a
    /// fact of the act's own trigger, action, transaction or node. No fact's key is its key, so an erasure, which names a unit's
    /// facts, does not name it (a point left for the founder, ADR 0012).
    #[must_use]
    pub const fn command(wall: Uuid, tx: Uuid, slot: u64) -> Self {
        Self { wall, tx, holder: Uuid::nil(), attribute: Uuid::nil(), slot }
    }

    /// The wall the value belongs to: the isolation unit whose wrapping key seals it.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction that stored the value.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The unit or node the value belongs to, or nil for a command value with no fact row.
    #[must_use]
    pub const fn holder(&self) -> Uuid {
        self.holder
    }

    /// The attribute of the value, or nil for a command value with no attribute.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.attribute
    }
}
