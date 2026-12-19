//! Is a second factor on the wire.

use crate::wire::field::Kind;
use crate::wire::proof::ProofBody;
use crate::wire_types;

wire_types! {
    /// The portal's word that a second factor was passed at `at` (microseconds), for a live key's act on `wall`: a proof signed by the
    /// portal's key on the platform wall over the factor's hash (ADR 0005 section 2: the portal sends the time the factor was passed).
    FactorBody {
        at: i64 => Kind::Integer("microseconds"),
        proof: ProofBody => Kind::Object(ProofBody::schema),
    }
}
