//! What the deploy history answers on the wire.

use contract::updates::UpdateAnswer;
use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The kind version an act of a deploy carries.
    CarriedAnswer {
        act: String => Kind::Text("declare_kind or move"),
        kind: String => Kind::Text("the kind the act declares or moves to"),
        version: i64 => Kind::Integer("the version of the kind the act declares or moves to"),
    }

    /// One act of a deploy, as `GET /v1/walls/{wall}/deploys` lists it.
    DeployRowAnswer {
        transaction: String => Kind::Id,
        at: String => Kind::Text("ISO 8601 UTC time of the act"),
        agent: String => Kind::Id,
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String> => Kind::OptionalId("the key that signed the act; left out for an act a kind of the wall caused, which no key signs"),
        #[serde(skip_serializing_if = "Option::is_none")]
        carried: Option<CarriedAnswer> => Kind::Optional(CarriedAnswer::schema),
        updates: Vec<UpdateAnswer> => Kind::List(UpdateAnswer::schema),
        outcome: String => Kind::Text("applied or refused"),
        code: Option<String> => Kind::OptionalText("the refusal's code, null for an applied act"),
        says: Option<String> => Kind::OptionalText("what the refusal says; null for an applied act and for a code whose unit writes no words"),
        next: Option<String> => Kind::OptionalText("the refusal's next step; null for an applied act and for a code whose unit writes no words"),
    }

    /// A kind of the wall that retired: no act retires it, so it is shown beside the act that recorded its end.
    RetiredAnswer {
        transaction: String => Kind::Id,
        update: UpdateAnswer => Kind::Object(UpdateAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/deploys`: the wall's acts that update its kinds, in sealed order, and the kinds that retired.
    DeploysAnswer {
        wall: String => Kind::Id,
        deploys: Vec<DeployRowAnswer> => Kind::List(DeployRowAnswer::schema),
        retired: Vec<RetiredAnswer> => Kind::List(RetiredAnswer::schema),
    }
}
