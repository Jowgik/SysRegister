//! One change of a wall's origin keys a command makes.

use base::id::Uuid;
use trigger::key::PublicKey;

/// One change of a wall's origin keys an act makes (design.md E1): a public key begins, or the key of an id ends. The row it
/// writes is new and is sealed with the act; no key row is ever changed.
#[derive(Debug, Clone)]
pub enum Keying {
    /// A public key begins at the act's time.
    Begin(Box<PublicKey>),
    /// The key of this id ends at the act's time.
    End(Uuid),
}
