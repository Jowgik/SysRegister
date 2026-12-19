//! Is the body that founds a wall.

use crate::wire::field::Kind;
use crate::wire::founding::key_body::KeyBody;
use crate::wire_types;

wire_types! {
    /// The body of `POST /v1/walls/{wall}/founding`: the founding act with the wall's first key, and from contract 13 the environment the
    /// wall was issued in, so a front that started after the issue takes the wall up in it.
    FoundingBody {
        command: String => Kind::Base64("the signed founding command's stored bytes"),
        key: KeyBody => Kind::Object(KeyBody::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        environment: Option<String> => Kind::OptionalText("the environment the wall was issued in, sandbox or live (contract 13); left out by a contract 12 body"),
    }
}
