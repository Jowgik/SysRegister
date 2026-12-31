//! What the readiness routes carry on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// The body of `POST /v1/walls/{wall}/readiness-runs`, and from contract 19 the exit status of the product's own suite, which
    /// check 6 reads (ADR 0005 section 7; founder-rulings.md 2026-12-17 "4. ok").
    ReadinessBody {
        version: i64 => Kind::Integer("the kind version measured, from 1"),
        #[serde(skip_serializing_if = "Option::is_none")]
        suite_exit as "suiteExit": Option<i64> => Kind::OptionalInteger("the exit status of the product's own suite run against the sandbox, 0 when it passed (contract 19, readiness check 6); left out by a contract 18 body, and check 6 then fails as not measured"),
    }

    /// One readiness check: its number from 1 to 6, its outcome and its words.
    #[derive(Clone)]
    CheckAnswer {
        number: i64 => Kind::Integer("the check's number, from 1 to 6"),
        outcome: String => Kind::Text("passed or failed"),
        words: String => Kind::Text("what the check measured or why it is not measured"),
    }

    /// `POST /v1/walls/{wall}/readiness-runs`: one run measured from the sandbox wall's sealed record.
    ReadinessRunAnswer {
        id: String => Kind::Id,
        version: i64 => Kind::Integer("the kind version measured"),
        opened_at as "openedAt": String => Kind::Text("ISO 8601 UTC time the run opened"),
        closed_at as "closedAt": Option<String> => Kind::OptionalText("ISO 8601 UTC time the run closed, null while open"),
        checks: Vec<CheckAnswer> => Kind::List(CheckAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/readiness-runs`: the wall's runs, in the order recorded.
    ReadinessRunsAnswer {
        runs: Vec<ReadinessRunAnswer> => Kind::List(ReadinessRunAnswer::schema),
    }
}
