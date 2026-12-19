//! What the route of an act by names carries on the wire.

use contract::wire::{Kind, ProofBody};
use contract::wire_types;

wire_types! {
    /// `POST /v1/walls/{wall}/acts/named`: the project whose fact names the body uses, the act's body written with names, and the proof.
    NamedActBody {
        project: String => Kind::Id,
        body: String => Kind::Text("the act's JSON body as the developer writes it: a fact names its attribute by `name`, and a start may leave out the version of its kind"),
        proof: ProofBody => Kind::Object(ProofBody::schema),
    }

    /// The act's body as the engine reads it, and the hash its claim signs.
    NamedActAnswer {
        body: String => Kind::Text("the body with every name an attribute and every start's version stated, as the exact text to sign and post to the acts route"),
        hash: String => Kind::Base64("the 32 bytes the act's claim signs: the hash of the body's exact bytes"),
    }
}
