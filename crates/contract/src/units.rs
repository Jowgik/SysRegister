//! The answers of a wall's units counted by kind and listed a page at a time (ADR 0005 section 5; founder, 2026-12-17: "think what
//! happens when we have 1000 users and orgs. it will become bloated"): each declared once here, as the contract shows it.

use crate::answer::UnitAnswer;
use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// How many units of one kind the reader's read grant reaches.
    KindCountAnswer {
        kind: String => Kind::Text("the kind's name"),
        units: i64 => Kind::Integer("how many units of the kind the read grant reaches"),
    }

    /// `GET /v1/walls/{wall}/units/count`: how many units of each kind, or of the one kind `kind` names, the read grant reaches, and
    /// their sum, with no unit listed; a kind none of whose units the grant reaches is not listed (contract 20).
    UnitCountsAnswer {
        kinds: Vec<KindCountAnswer> => Kind::List(KindCountAnswer::schema),
        total: i64 => Kind::Integer("how many units of the kinds listed the read grant reaches"),
    }

    /// `GET /v1/walls/{wall}/units?kind={name}&limit={n}&after={cursor}`: one page of the kind's units, in the order of their ids
    /// (contract 20).
    UnitsPageAnswer {
        kind: String => Kind::Text("the name of the kind asked for"),
        units: Vec<UnitAnswer> => Kind::List(UnitAnswer::schema),
        next: String => Kind::Text("the cursor to send as `after` for the next page, empty on the last page"),
    }
}
