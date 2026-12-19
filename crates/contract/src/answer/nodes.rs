//! Is the answer that shows the nodes a unit is in.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// One node a unit has joined or left: its last row for the unit.
    NodeStandingAnswer {
        node: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind the node is realized under"),
        version: i64 => Kind::Integer("the version of that kind"),
        joined: bool => Kind::Flag("true when the unit is a member of the node now, its last row a join"),
        transaction: String => Kind::Id,
        time: i64 => Kind::Integer("microseconds, the time of that row's transaction"),
        sequence: i64 => Kind::Integer("the row's place among the rows of the node and the unit, from 1"),
    }

    /// `GET /v1/walls/{wall}/units/{unit}/nodes?limit={n}&after={node}`: one page of the nodes the unit has joined or left, in the order
    /// of their ids, each by its last row for the unit (contract 21).
    UnitNodesAnswer {
        unit: String => Kind::Id,
        nodes: Vec<NodeStandingAnswer> => Kind::List(NodeStandingAnswer::schema),
        next: String => Kind::Text("the node to send as `after` for the next page, empty on the last page"),
    }
}
