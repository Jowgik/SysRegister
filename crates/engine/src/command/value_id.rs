//! The identity a stated value is sealed under.

use crate::command::changing::Changed;
use base::id::Uuid;

impl Changed {
    /// The value of the fact `attribute` that `tx` of `wall` states of this unit or structural node: the one identity every
    /// stored copy of that value is sealed under, the fact row's, the command's and a repeat's, so destroying its one key closes
    /// every copy (design.md section 10: "stored only as ciphertext under its own key; and it is erased by destroying that key").
    #[must_use]
    pub const fn value_id(&self, wall: Uuid, tx: Uuid, attribute: Uuid) -> crate::keys::ValueId {
        match self {
            Self::Unit(unit) => crate::keys::ValueId::fact(wall, tx, *unit, attribute),
            Self::Node(node) => crate::keys::ValueId::node(wall, tx, *node, attribute),
        }
    }
}
