//! An act's outcome shown as a reply.

use crate::came::Came;
use crate::reply::Reply;
use engine::outcome::Outcome;
use hyper::StatusCode;
use serde_json::json;

impl Reply {
    /// The outcome of an act as the wire shows it: applied 200, refused and recorded 409, unproven 403.
    pub(crate) fn of_outcome(outcome: &Outcome) -> Self {
        match outcome {
            // The units the act made a version of, so a developer whose body started a unit (its id is the engine's, ADR 0004) is told it.
            Outcome::Applied(done) => Self::ok(json!({
                "outcome": Came::Applied.word(),
                "transaction": done.transaction().to_string(),
                "time": done.time(),
                "units": done.versions().iter().map(|version| version.unit().to_string()).collect::<Vec<_>>(),
            })),
            Outcome::Refused(done) => Self {
                status: StatusCode::CONFLICT,
                body: json!({"outcome": Came::Refused.word(), "code": done.cause().code(), "transaction": done.transaction().to_string(), "time": done.time()}),
            },
            Outcome::Repeated(done) => Self {
                status: StatusCode::CONFLICT,
                body: json!({"outcome": Came::Repeated.word(), "code": done.cause().code(), "transaction": done.first().to_string(), "time": done.time()}),
            },
            Outcome::Unproven(refusal) => Self { status: StatusCode::FORBIDDEN, body: json!({"outcome": Came::Unproven.word(), "code": refusal.code()}) },
        }
    }
}
