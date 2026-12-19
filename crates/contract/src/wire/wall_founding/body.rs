//! Is an issued wall with its founding, on the wire.

use crate::wire::field::Kind;
use crate::wire::founding::key_body::KeyBody;
use crate::wire_types;

wire_types! {
    /// A wall the engine issued and its founding, on the wire. A developer who signs the founding sends its command and its first key;
    /// one who sends neither has the front found the wall with the product's keeper and begin the developer's keys there (`keeper`). Only
    /// one of the two is refused.
    WallBody {
        wall: String => Kind::Id,
        #[serde(skip_serializing_if = "Option::is_none")]
        command: Option<String> => Kind::OptionalBase64("the signed founding command's stored bytes; left out when the front founds the wall"),
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<KeyBody> => Kind::Optional(KeyBody::schema),
    }
}
