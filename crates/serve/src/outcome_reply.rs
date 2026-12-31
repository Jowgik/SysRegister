//! An act's outcome shown as a reply.

use crate::act_answer::ActAnswer;
use crate::reply::Reply;
use contract::refusal::Answered;
use engine::outcome::Outcome;
use serde_json::json;

impl Reply {
    /// The outcome of an act as the wire shows it (`ActAnswer`), under the status the contract gives it (`Answered::of_outcome`).
    pub(crate) fn of_outcome(outcome: &Outcome) -> Self {
        Self { answered: Answered::of_outcome(outcome), body: json!(ActAnswer::of(outcome)) }
    }
}
