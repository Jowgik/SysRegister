//! Is a wall's first key on the wire.

use crate::wire::field::Kind;
use crate::wire_types;

wire_types! {
    /// A wall's first key on the wire: its origin, id, agent and public bytes.
    KeyBody {
        origin: String => Kind::Id,
        id: String => Kind::Id,
        agent: String => Kind::Id,
        public: String => Kind::Base64("the key's 32 public bytes"),
    }
}
