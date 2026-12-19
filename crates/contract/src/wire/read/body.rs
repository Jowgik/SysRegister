//! Is the body that reads a unit's facts.

use crate::wire::field::Kind;
use crate::wire::proof::ProofBody;
use crate::wire_types;

wire_types! {
    /// `POST /v1/walls/{wall}/reads`: the unit whose facts are read, and the proof.
    ReadBody {
        unit: String => Kind::Id,
        proof: ProofBody => Kind::Object(ProofBody::schema),
    }
}
