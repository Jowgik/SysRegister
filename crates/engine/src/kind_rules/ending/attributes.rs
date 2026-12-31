//! Names the attributes an act that takes a step of a kind's end states.

use base::id::Uuid;

/// The attribute that says which step the act takes, by its number (`EndStep::number`).
pub(super) const STEP: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0108);
/// The kind's name.
pub(super) const KIND: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0109);
/// The time the kind ends at, stated by an act that moves the end and by no other.
pub(super) const ENDS: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_010a);
