//! Is the answer that shows the units of a kind.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// One unit of a kind: the kind and the version of it the unit is pinned to, and the transaction that started it.
    UnitAnswer {
        unit: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind the unit is realized under"),
        version: i64 => Kind::Integer("the version of that kind the unit is pinned to"),
        transaction: String => Kind::Id,
        started_at as "startedAt": i64 => Kind::Integer("microseconds, the time of the act that started the unit"),
    }

    /// `GET /v1/walls/{wall}/units?kind={name}`: the kind asked for and every unit realized under it, in the order they were started.
    UnitsAnswer {
        kind: String => Kind::Text("the name of the kind asked for"),
        units: Vec<UnitAnswer> => Kind::List(UnitAnswer::schema),
    }
}
