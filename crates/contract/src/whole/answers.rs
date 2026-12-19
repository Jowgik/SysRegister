//! Is the answers that show the parts of an act.

use crate::anchored::ProofAnswer;
use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// A version an act made of a unit, with the proof of its leaf among the leaves the act's commit wrote in the unit versions table.
    ChangedAnswer {
        unit: String => Kind::Id,
        version: i64 => Kind::Integer("the version's number, from 1"),
        leaf: String => Kind::Base64("the version's leaf, 32 bytes"),
        proof: ProofAnswer => Kind::Object(ProofAnswer::schema),
    }

    /// A fact an act stated or took back, as its row holds it.
    ActFactAnswer {
        unit: String => Kind::Id,
        attribute: String => Kind::Id,
        value_type as "valueType": i64 => Kind::Integer("the number of the value's type"),
        value: String => Kind::Base64("the value as the unit encodes it; a sensitive value is the sealed bytes its row holds, which the unit's versions open for the wall's own key"),
        stance: i64 => Kind::Integer("the stance's number: asserted or taken back"),
        line: i64 => Kind::Integer("the fact's line in its transaction, from 1"),
    }

    /// A member an act joined to a node or took out of it.
    JoinedAnswer {
        node: String => Kind::Id,
        member: String => Kind::Id,
        joined: bool => Kind::Flag("true when the act joined the member, false when it took it out"),
        count_after as "countAfter": i64 => Kind::Integer("how many members the node had after the row"),
    }

    /// One line of value an act moved: a unit's holding in one measure raised or lowered.
    MovedAnswer {
        unit: String => Kind::Id,
        measure: String => Kind::Id,
        amount: i64 => Kind::Integer("the line's amount in minor units: above zero when the holding rose, below when it fell"),
        balance: i64 => Kind::Integer("the holding's balance after the line, in minor units"),
    }

    /// One argument of a call.
    ArgumentAnswer {
        name: String => Kind::Text("the parameter's name"),
        shown: bool => Kind::Flag("true when the value is shown, false when it is personal data, or the wall holds no version in force that says it is not"),
        value_type as "valueType": Option<i64> => Kind::OptionalNumber("the number of the value's type; null when the value is not shown"),
        value: Option<String> => Kind::OptionalText("the value as the unit encodes it, base64; null when it is not shown"),
    }

    /// An existing unit a call handed in.
    HandedAnswer {
        name: String => Kind::Text("the unit parameter's name"),
        unit: String => Kind::Id,
    }

    /// What an act called, as its stored command says it.
    CallAnswer {
        case: String => Kind::Text("kind (an operation kind was called), generic (the act names unit primitives), unkept (no command is stored with the act) or unread (the stored command does not read back under the kinds the wall holds now)"),
        name: Option<String> => Kind::OptionalText("the operation kind's name; null unless the case is kind"),
        version: Option<i64> => Kind::OptionalNumber("the version called; null unless the case is kind"),
        code: Option<String> => Kind::OptionalText("the refusal's code; null unless the case is unread"),
        arguments: Vec<ArgumentAnswer> => Kind::List(ArgumentAnswer::schema),
        units: Vec<HandedAnswer> => Kind::List(HandedAnswer::schema),
    }
}
