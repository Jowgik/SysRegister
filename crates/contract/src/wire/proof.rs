//! Is the proof of a request on the wire.

mod platform;
mod receiving;
mod showing;
mod signing;

use crate::wire::field::Kind;
use crate::wire_types;

wire_types! {
    /// A read's proof on the wire: the claim's ids, the key, the signature and the claim's custom key when it names one. Its wall is the
    /// path's, its hash the read's own.
    ProofBody {
        id: String => Kind::Id,
        origin: String => Kind::Id,
        agent: String => Kind::Id,
        action: String => Kind::Id,
        key: String => Kind::Id,
        signature: String => Kind::Base64("the key's signature over the claim"),
        #[serde(skip_serializing_if = "Option::is_none")]
        custom: Option<String> => Kind::OptionalText("the claim's custom key, the idempotency key of an act; left out when the claim names none"),
    }
}
