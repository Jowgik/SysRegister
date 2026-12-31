//! One change of a wall's origin keys a command makes.

use base::id::Uuid;
use trigger::key::{KeyMeta, PublicKey};

/// One change of a wall's origin keys an act makes (design.md E1): a public key begins, or the key of an id ends. The row it
/// writes is new and is sealed with the act; no key row is ever changed.
#[derive(Debug, Clone)]
pub enum Keying {
    /// A public key begins at the act's time, as a build before keys carried metadata began it.
    Begin(Box<PublicKey>),
    /// The key of this id ends at the act's time.
    End(Uuid),
    /// A public key begins at the act's time with the metadata its begin act records: who ordered it, its name, its reason, its
    /// tag and its role (design.md section 8; founder, 2026-12-29).
    Named {
        /// The public key begun.
        public: Box<PublicKey>,
        /// The metadata the begin act records.
        meta: Box<KeyMeta>,
    },
}
