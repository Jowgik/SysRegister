//! What the place route answers on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// A wall and the first agent of it, which a key's claims name there.
    HomeAnswer {
        wall: String => Kind::Id,
        agent: String => Kind::Id,
    }

    /// `GET /v1/keys/{key}/place`: where the developer's key signs. The project wall is where a deploy's claims name the project; the
    /// environment's wall is where its acts are signed, left out until the wall is founded. Both are asked for under `product` (contract 28).
    PlaceAnswer {
        key: String => Kind::Id,
        name: Option<String> => Kind::OptionalText("the key's name: its actor's name, left out for a key begun before keys carried metadata"),
        key_name: String => Kind::Text("the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters"),
        reason: Option<String> => Kind::OptionalText("why the key was made; null for a key begun before keys carried metadata"),
        developer: Option<String> => Kind::OptionalId("the developer who ordered the key; null for a key begun before keys carried metadata"),
        tag: Option<String> => Kind::OptionalText("the key's actor tag; null for a key begun before keys carried metadata"),
        role: Option<String> => Kind::OptionalText("the key's role; null for a key begun before keys carried metadata"),
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        origin: String => Kind::Id,
        product: String => Kind::Id,
        project: HomeAnswer => Kind::Object(HomeAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        environment_wall: Option<HomeAnswer> => Kind::Optional(HomeAnswer::schema),
    }
}
