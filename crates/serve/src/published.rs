//! A limit as a published text states it, and the file the docs take their limits from.

use base::Code;
use base::limits::{ACT_FACTS, ACT_MEMBERSHIPS, ACT_PATHS, ACT_STARTS, CLAIM_TIME_WINDOW, CUSTOM_KEY_BYTES, FRONT_BODY_BYTES, PAGE_ENTRIES, SERVER_READ_DEADLINE};
use contract::graph::{DEPTH, HOP_ROWS, ROWS};
use contract::grouped::grouped;
use serde_json::{Value, json};
use std::fmt::Display;

/// What a page's `limit` holds: `words`, the sizes a page may have, and `unnamed`, its size when the request names none.
pub(crate) fn page_limit(words: &str, unnamed: impl Display) -> String {
    format!("{words}, 1 to {PAGE_ENTRIES}, {unnamed} when left out")
}

/// The file of the published limits, from the repository's root: the one place the docs' pages take a limit's number from.
pub const LIMITS_FILE: &str = "docs/dev/reference/limits.json";

/// One published limit: the name a page asks it by, what it bounds, its value as a page writes it, and the refusal of what is beyond it.
fn published(name: &str, bounds: &str, value: &str, beyond: &Code) -> Value {
    json!({"name": name, "bounds": bounds, "value": value, "code": beyond.text()})
}

/// The text of `LIMITS_FILE`, which the program `published_limits` (`src/bin/published_limits.rs`) writes: every limit the docs state whose
/// one owner is `base::limits` or the graph's read ceiling, in the order of the docs' table.
#[must_use]
pub fn limits_file() -> String {
    let limits = Value::Array(vec![
        published("act_facts", "facts stated in one act", &grouped(ACT_FACTS), &Code::FactsOverCeiling),
        published("act_starts", "units started in one act", &grouped(ACT_STARTS), &Code::StartsOverCeiling),
        published("act_memberships", "memberships in one act", &grouped(ACT_MEMBERSHIPS), &Code::MembershipsOverCeiling),
        published("act_paths", "value paths in one act", &grouped(ACT_PATHS), &Code::PathsOverCeiling),
        published("custom_key", "an idempotency key", &format!("1 to {CUSTOM_KEY_BYTES} bytes"), &Code::CustomKeyLength),
        published("request_body", "a request body", &format!("{} bytes", grouped(FRONT_BODY_BYTES)), &Code::BodyTooLong),
        published("claim_age", "a claim's age", &format!("{} seconds", CLAIM_TIME_WINDOW.as_secs()), &Code::ClaimOutsideWindow),
        published("request_time", "the time to send a request whole", &format!("{} seconds", SERVER_READ_DEADLINE.as_secs()), &Code::BodySlow),
        published("graph_read", "one graph read", &format!("{DEPTH} hops, {HOP_ROWS} rows a hop, {} rows", grouped(ROWS)), &Code::GraphOverCeiling),
        published("page", "one page of units", &format!("1 to {PAGE_ENTRIES}"), &Code::QueryLimitOutside),
    ]);
    format!("{limits:#}\n")
}
