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
    /// environment's wall is where its acts are signed, left out until the wall is founded.
    PlaceAnswer {
        key: String => Kind::Id,
        name: String => Kind::Text("the key's name: sreg_key_test_ or sreg_key_prod_ and 24 letters"),
        environment: String => Kind::Text("the key's environment: sandbox or production"),
        origin: String => Kind::Id,
        project: HomeAnswer => Kind::Object(HomeAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        environment_wall: Option<HomeAnswer> => Kind::Optional(HomeAnswer::schema),
    }
}
