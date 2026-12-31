//! The answers of a wall's acts read in pages and counted over a window (ADR 0005 section 5; founder, 2026-12-17: "think what
//! happens when we have 1000 users and orgs. it will become bloated"): each declared once here, as the contract shows it.

use crate::updates::UpdateAnswer;
use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// One act of `GET /v1/walls/{wall}/acts`.
    ActRowAnswer {
        id: String => Kind::Id,
        at: String => Kind::Text("ISO 8601 UTC time of the act"),
        agent: String => Kind::Id,
        outcome: String => Kind::Text("accepted or refused"),
        code: Option<String> => Kind::OptionalText("the refusal code, null for an accepted act"),
        words: String => Kind::Text("what the refusal says, empty for an accepted act"),
        next: String => Kind::Text("the next step of the refusal, empty for an accepted act"),
        operation: Option<String> => Kind::OptionalText("the operation the act called, such as start, state, join or move; null when its content was not one operation"),
        operations: Vec<String> => Kind::TextList("every unit operation the act called, in ascending order; empty when it called none"),
        called: Option<String> => Kind::OptionalText("the name of the operation kind the act called; null when it called none or its stored command does not read back, which the act's outcome tells apart"),
        updates: Vec<UpdateAnswer> => Kind::List(UpdateAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/acts`: one page of the wall's acts, newest first, held to the query's filters (contract 20).
    ActsAnswer {
        acts: Vec<ActRowAnswer> => Kind::List(ActRowAnswer::schema),
        next: String => Kind::Text("the cursor to send as `after` for the next page, empty on the last page"),
    }

    /// How many refused acts of a window one refusal code holds.
    CodeCountAnswer {
        code: String => Kind::Text("the refusal code"),
        acts: i64 => Kind::Integer("how many refused acts of the window hold the code"),
    }

    /// `GET /v1/walls/{wall}/acts/count?from={time}&to={time}`: how many acts of the window were accepted and refused, and the refused
    /// by their code, with no act listed (contract 20).
    ActsCountAnswer {
        from: String => Kind::Text("ISO 8601 UTC second the window starts at, included"),
        to: String => Kind::Text("ISO 8601 UTC second the window ends at, included"),
        accepted: i64 => Kind::Integer("how many acts of the window were accepted"),
        refused: i64 => Kind::Integer("how many acts of the window were refused"),
        codes: Vec<CodeCountAnswer> => Kind::List(CodeCountAnswer::schema),
    }
}
