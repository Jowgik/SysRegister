//! One readiness run as its service file holds it.

use super::readiness_bodies::CheckAnswer;

/// The service file that holds a product's readiness runs, one `StoredRun` a line.
pub(super) const READINESS_FILE: &str = "readiness-runs.jsonl";

/// One typed line of `readiness-runs.jsonl`.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoredRun {
    pub(super) wall: String,
    pub(super) id: String,
    pub(super) version: i64,
    pub(super) opened_at: String,
    pub(super) closed_at: Option<String>,
    pub(super) checks: Vec<CheckAnswer>,
}
