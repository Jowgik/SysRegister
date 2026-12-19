//! Is the answer that shows a node's members.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// One row of a node's memberships: a join or a leave, the transaction that made it and the node's count after it.
    ChangeAnswer {
        transaction: String => Kind::Id,
        time: i64 => Kind::Integer("microseconds, the transaction's time"),
        line: i64 => Kind::Integer("the row's line in its transaction, from 1"),
        joined: bool => Kind::Flag("true for a join row, false for a leave row"),
        sequence: i64 => Kind::Integer("the row's place among the rows of its node and member, from 1"),
        place: i64 => Kind::Integer("the row's place among the rows of its node, from 1"),
        count_after: i64 => Kind::Integer("how many members the node has after the row"),
    }

    /// One member of a node: the unit it is, whether it is a member now and every row that joined or left it.
    MemberAnswer {
        atom: String => Kind::Text("the member's atom: record, trigger, action, transaction or node"),
        member: String => Kind::Id,
        current: bool => Kind::Flag("true when the member's last row is a join"),
        changes: Vec<ChangeAnswer> => Kind::List(ChangeAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/nodes/{node}/members`: the node, the kind it is realized under and its members.
    MembersAnswer {
        node: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind the node is realized under"),
        version: i64 => Kind::Integer("the version of that kind"),
        members: Vec<MemberAnswer> => Kind::List(MemberAnswer::schema),
    }
}
