//! What the routes of a product's keys carry on the wire.

use contract::wire::{FactorBody, Kind};
use contract::wire_types;

wire_types! {
    /// The body of `POST /v1/platform/products/{product}/keys`: a new secret key of the product's keyholder.
    NewKeyBody {
        developer: String => Kind::Id,
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        /// The portal's word that a second factor was passed for the project wall, when the person has one.
        #[serde(skip_serializing_if = "Option::is_none")]
        second_factor: Option<FactorBody> => Kind::Optional(FactorBody::schema),
    }

    /// The body of `POST /v1/platform/products/{product}/keys/{key}/end`.
    EndKeyBody {
        developer: String => Kind::Id,
    }

    /// The answer of `POST /v1/platform/products/{product}/keys`, the one place the new key's secret is shown.
    NewKeyAnswer {
        key: String => Kind::Id,
        name: String => Kind::Text("the key's name: sreg_key_test_ or sreg_key_prod_ and 24 letters"),
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        secret: String => Kind::Text("the secret, shown in this answer and no other"),
    }

    /// One key of a product as its project wall holds it: no secret is in it.
    KeyAnswer {
        key: String => Kind::Id,
        name: String => Kind::Text("the key's name: sreg_key_test_ or sreg_key_prod_ and 24 letters"),
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        began: i64 => Kind::Integer("microseconds since 1970 at which the key began"),
        #[serde(skip_serializing_if = "Option::is_none")]
        ended: Option<i64> => Kind::OptionalInteger("microseconds since 1970 at which the key ended, left out while it stands"),
    }

    /// The answer of `GET /v1/platform/products/{product}/keys`.
    KeysAnswer {
        product: String => Kind::Id,
        keys: Vec<KeyAnswer> => Kind::List(KeyAnswer::schema),
    }
}
