//! What the routes of a product's keys carry on the wire.

use contract::wire::{FactorBody, Kind};
use contract::wire_types;
use zeroize::Zeroizing;

wire_types! {
    /// The body of `POST /v1/platform/products/{product}/keys`: a new secret key of the product's keyholder.
    NewKeyBody {
        developer: String => Kind::Id,
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        /// The name of the key's actor: a named person or service the key is made for.
        name: Option<String> => Kind::OptionalText("the key's name: its actor's name; required for a key made after keys carried metadata"),
        /// Why the key is made.
        reason: Option<String> => Kind::OptionalText("why the key is made; required for a key made after keys carried metadata"),
        /// What the key's actor is: person, agent, background work, service, or a tag of the developer's own.
        tag: Option<String> => Kind::OptionalText("the key's actor tag: person, agent, background work, service, or one of the developer's own"),
        /// What the key's agent may do: read, write, read-write, deploy, admin, erase (never alone), or a role of the developer's own.
        role: Option<String> => Kind::OptionalText("the key's role: read, write, read-write, deploy, admin, erase (never alone), or one of the developer's own"),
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
        name: String => Kind::Text("the key's name: the actor's name"),
        key_name: String => Kind::Text("the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters"),
        reason: String => Kind::Text("why the key was made"),
        developer: String => Kind::Id,
        tag: String => Kind::Text("the key's actor tag"),
        role: String => Kind::Text("the key's role"),
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        secret: Zeroizing<String> =>Kind::Text("the secret, shown in this answer and no other"),
    }

    /// One key of a product as its project wall holds it: no secret is in it.
    KeyAnswer {
        key: String => Kind::Id,
        name: Option<String> => Kind::OptionalText("the key's name: its actor's name, left out for a key begun before keys carried metadata"),
        key_name: String => Kind::Text("the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters"),
        reason: Option<String> => Kind::OptionalText("why the key was made, left out for a key begun before keys carried metadata"),
        developer: Option<String> => Kind::OptionalId("the developer who ordered the key, left out for a key begun before keys carried metadata"),
        tag: Option<String> => Kind::OptionalText("the key's actor tag, left out for a key begun before keys carried metadata"),
        role: Option<String> => Kind::OptionalText("the key's role, left out for a key begun before keys carried metadata"),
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
