//! Is the proof of a request on the wire.

mod platform;
mod receiving;
mod showing;
mod signing;

use crate::wire::field::Kind;
use crate::wire_types;

/// The header a request carries its proof in, the one home of its name: the front and the gate read it, every client sends it.
pub const PROOF_HEADER: &str = "jowgik-proof";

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
        custom: Option<String> => Kind::OptionalText("the claim's operation key, the engine operation identity of an act (independent of the trigger id `id`); left out when the claim names none"),
    }
}
