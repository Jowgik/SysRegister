//! What the grants route answers on the wire.

use crate::kinds::RuleAnswer;
use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// One clause of a grant's scope: one limit on what the holder may do with it.
    ClauseAnswer {
        clause: String => Kind::Text("kind (every unit the act touches is of the kind), fields (a write states no other fact, a read opens no other), holds (the rule holds for every unit the act starts or changes) or moves (the act moves at most an amount of a measure)"),
        kind: Option<String> => Kind::OptionalText("the kind's name; null unless the clause is kind"),
        fields: Vec<String> => Kind::IdList("a fact's attribute, whose name GET /v1/walls/{wall}/kinds shows; none unless the clause is fields"),
        #[serde(skip_serializing_if = "Option::is_none")]
        rule: Option<RuleAnswer> => Kind::Optional(RuleAnswer::schema),
        measure: Option<String> => Kind::OptionalText("the measure's id; null unless the clause is moves"),
        at_most as "atMost": Option<i64> => Kind::OptionalNumber("the most the act moves, in minor units; null unless the clause is moves"),
    }

    /// A grant: the operation it grants and its scope.
    GrantAnswer {
        grant: String => Kind::Id,
        operation: String => Kind::Text("the operation the grant grants, such as start, state, join, move or read"),
        open: bool => Kind::Flag("true when the scope has no clause and limits nothing, false when every clause listed must hold"),
        scope: Vec<ClauseAnswer> => Kind::List(ClauseAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/grants?limit={n}&after={grant}`: one page of the wall's grants, in the order of their ids (contract 21).
    GrantsAnswer {
        wall: String => Kind::Id,
        grants: Vec<GrantAnswer> => Kind::List(GrantAnswer::schema),
        next: String => Kind::Text("the grant to send as `after` for the next page, empty on the last page"),
    }
}
