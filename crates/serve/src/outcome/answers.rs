//! What the outcome route answers on the wire.

use crate::grants::GrantAnswer;
use contract::anchored::BlockAnswer;
use contract::whole::{ActFactAnswer, CallAnswer, ChangedAnswer, JoinedAnswer, MovedAnswer};
use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// `GET /v1/walls/{wall}/outcomes/{transaction}`: a transaction's outcome as the record holds it, whole.
    OutcomeAnswer {
        transaction: String => Kind::Id,
        outcome: String => Kind::Text("applied or refused"),
        code: Option<String> => Kind::OptionalText("the refusal's code; null for an applied act"),
        reason: String => Kind::Text("the reason the act states"),
        time: i64 => Kind::Integer("microseconds, the time of the act"),
        trigger: String => Kind::Id,
        agent: String => Kind::Id,
        action: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind the transaction is realized under"),
        kind_version as "kindVersion": i64 => Kind::Integer("the version of that kind the act ran under"),
        operation: Option<String> => Kind::OptionalText("the operation the act called, such as start, state, join or move; null when its content was not one operation"),
        operations: Vec<String> => Kind::TextList("every unit operation the act called, in ascending order; empty when it called none"),
        level: Option<String> => Kind::OptionalText("the level the act entered by; null when it wrote no act node"),
        leaf: String => Kind::Base64("the transaction's leaf, 32 bytes"),
        #[serde(skip_serializing_if = "Option::is_none")]
        block: Option<BlockAnswer> => Kind::Optional(BlockAnswer::schema),
        changed: Vec<ChangedAnswer> => Kind::List(ChangedAnswer::schema),
        facts: Vec<ActFactAnswer> => Kind::List(ActFactAnswer::schema),
        memberships: Vec<JoinedAnswer> => Kind::List(JoinedAnswer::schema),
        moved: Vec<MovedAnswer> => Kind::List(MovedAnswer::schema),
        narrowed: bool => Kind::Flag("true when the reader's read grant does not reach the whole wall: call and grants are left out, and changed, facts, memberships and moved hold only what the grant reaches"),
        #[serde(skip_serializing_if = "Option::is_none")]
        call: Option<CallAnswer> => Kind::Optional(CallAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        grant: Option<GrantAnswer> => Kind::Optional(GrantAnswer::schema),
        grants: Vec<GrantAnswer> => Kind::List(GrantAnswer::schema),
    }
}
