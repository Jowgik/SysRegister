//! What the verify route carries on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The body of `POST /v1/walls/{wall}/verify`.
    VerifyBody {
        kind: String => Kind::Text("record or act"),
        id: String => Kind::Id,
    }

    /// `POST /v1/walls/{wall}/verify`: a record or an act checked against the wall's sealed head.
    VerifyAnswer {
        kind: String => Kind::Text("record or act"),
        id: String => Kind::Id,
        head_sealed_at as "headSealedAt": String => Kind::Text("ISO 8601 UTC time of the act the head sealed"),
        head_root as "headRoot": String => Kind::Base64("the signed head's 32 bytes"),
        holds: bool => Kind::Flag("true when the wall's seal holds and the subject is under the head"),
        words: String => Kind::Text("what the check found"),
    }
}
