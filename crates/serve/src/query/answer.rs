//! What the query route answers on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// `GET /v1/walls/{wall}/units?kind={name}&query={json}`: one page of the units of the kind that meet the query, in its order.
    QueriedAnswer {
        kind: String => Kind::Text("the name of the kind asked for"),
        units: Vec<contract::answer::UnitAnswer> => Kind::List(contract::answer::UnitAnswer::schema),
        next: String => Kind::Text("the cursor to send as `after` for the next page, empty on the last page"),
    }
}
