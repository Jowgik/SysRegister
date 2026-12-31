//! A difference a re-run found, as the wire shows it.

use crate::reply::Reply;
use contract::wire;
use engine::recorded::Difference;
use serde_json::{Value, json};

/// A difference a re-run found, as the wire shows it: its case by name and what it carries, each leaf and hash in base64, a refusal
/// by its code and an answer as an act's outcome is shown; never the value's debug text.
pub(crate) fn shown_difference(difference: &Difference) -> Value {
    let nodes = |path: &[(i64, u128, [u8; 32])]| -> Vec<Value> { path.iter().map(|(level, place, hash)| json!({"level": level, "place": place.to_string(), "hash": wire::base64(hash)})).collect() };
    let leaves = |rows: &[[u8; 32]]| -> Vec<String> { rows.iter().map(|leaf| wire::base64(leaf)).collect() };
    match difference {
        Difference::CommandMissing => json!({"case": "command_missing"}),
        Difference::Unreadable(refusal) => json!({"case": "unreadable", "code": refusal.code()}),
        Difference::Answered(outcome) => json!({"case": "answered", "answer": Reply::of_outcome(outcome).body}),
        Difference::NoAct => json!({"case": "no_act"}),
        Difference::Block { stored, made } => json!({"case": "block", "stored": wire::base64(stored), "made": wire::base64(made)}),
        Difference::Path { stored, made } => json!({"case": "path", "stored": nodes(stored), "made": nodes(made)}),
        Difference::Units { stored, made } => json!({"case": "units", "stored": leaves(stored), "made": leaves(made)}),
        Difference::UnitsSeal { stored, made } => json!({"case": "units_seal", "stored": stored.map(|head| wire::base64(&head)), "made": made.map(|head| wire::base64(&head))}),
        Difference::Version { unit, stored, made } => json!({"case": "version", "unit": unit.to_string(), "stored": wire::base64(stored), "made": wire::base64(made)}),
        Difference::VersionMissing { unit, stored } => json!({"case": "version_missing", "unit": unit.to_string(), "stored": wire::base64(stored)}),
    }
}
