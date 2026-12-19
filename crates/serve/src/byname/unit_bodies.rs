//! What the route of a unit by names carries on the wire.

use contract::wire::{Kind, ProofBody};
use contract::wire_types;

wire_types! {
    /// `POST /v1/walls/{wall}/units/{unit}/named`: the project whose fact names are asked, the names, and the proof.
    NamedReadBody {
        project: String => Kind::Id,
        names: Vec<String> => Kind::TextList("a fact's name"),
        proof: ProofBody => Kind::Object(ProofBody::schema),
    }

    /// One fact asked by its name: whether the unit states it now, and its value as the unit encodes it.
    NamedFactAnswer {
        name: String => Kind::Text("the fact's name as it was asked"),
        stated: bool => Kind::Flag("true when the unit states the fact now"),
        value_type: i64 => Kind::Integer("the number of the value's type, 0 when the fact is not stated"),
        value: String => Kind::Base64("the value as the unit encodes it, empty when the fact is not stated"),
        transaction: String => Kind::Text("the transaction that stated the fact, empty when the fact is not stated"),
    }

    /// One fact a version of the unit states or takes back, by the name it was asked as.
    NamedVersionFactAnswer {
        name: String => Kind::Text("the fact's name as it was asked"),
        value_type: i64 => Kind::Integer("the number of the value's type"),
        value: String => Kind::Base64("the value as the unit encodes it"),
        stance: i64 => Kind::Integer("the stance's number: asserted or taken back"),
        line: i64 => Kind::Integer("the fact's line in its transaction, from 1"),
    }

    /// One version of the unit: its number, the transaction that made it, its time and the facts of the names asked it states.
    NamedVersionAnswer {
        version: i64 => Kind::Integer("the version's number, from 1"),
        transaction: String => Kind::Id,
        time: i64 => Kind::Integer("microseconds, the time the version was made"),
        facts: Vec<NamedVersionFactAnswer> => Kind::List(NamedVersionFactAnswer::schema),
    }

    /// What a unit holds in one measure now: its balance after the last transaction that moved value in it.
    HoldingAnswer {
        measure: String => Kind::Id,
        balance: i64 => Kind::Integer("the unit's balance in the measure, whole minor units, after the last transaction that moved value in it"),
        transaction: String => Kind::Id,
    }

    /// A unit the asked unit is linked to, by the link's field (founder-rulings.md#place, 2026-12-01): the node that joins the two is the
    /// only record of the link.
    LinkedUnitAnswer {
        field: String => Kind::Text("the name of the link the kind declares"),
        unit: String => Kind::Id,
        node: String => Kind::Id,
    }

    /// `POST /v1/walls/{wall}/units/{unit}/named`: the unit, its kind and version, each name asked, every version of the unit and what it
    /// holds in each measure it has held value in, and the units it is linked to by the links its kind declares.
    NamedUnitAnswer {
        links: Vec<LinkedUnitAnswer> => Kind::List(LinkedUnitAnswer::schema),
        unit: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind the unit is realized under"),
        kind_version: i64 => Kind::Integer("the version of that kind the unit is pinned to"),
        facts: Vec<NamedFactAnswer> => Kind::List(NamedFactAnswer::schema),
        versions: Vec<NamedVersionAnswer> => Kind::List(NamedVersionAnswer::schema),
        holdings: Vec<HoldingAnswer> => Kind::List(HoldingAnswer::schema),
    }
}
