//! Is the answer that shows a unit's versions.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// One fact a version of a unit states or takes back, as the unit's fact row holds it.
    VersionFactAnswer {
        attribute: String => Kind::Id,
        name: Option<String> => Kind::OptionalText("the fact's name as the declaring act stated it; null for a fact declared before names were stated, never a guess"),
        value_type: i64 => Kind::Integer("the number of the value's type"),
        value: String => Kind::Base64("the value as the unit encodes it"),
        stance: i64 => Kind::Integer("the stance's number: asserted or taken back"),
        line: i64 => Kind::Integer("the fact's line in its transaction, from 1"),
    }

    /// One version of a unit: its number, the transaction that made it, its time and the facts that transaction stated of the unit.
    VersionAnswer {
        version: i64 => Kind::Integer("the version's number, from 1"),
        transaction: String => Kind::Id,
        time: i64 => Kind::Integer("microseconds, the time the version was made"),
        facts: Vec<VersionFactAnswer> => Kind::List(VersionFactAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/units/{unit}/versions`: the unit, the kind and version it is pinned to, and every version it has had.
    VersionsAnswer {
        unit: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind the unit is realized under"),
        kind_version: i64 => Kind::Integer("the version of that kind the unit is pinned to"),
        versions: Vec<VersionAnswer> => Kind::List(VersionAnswer::schema),
    }
}
