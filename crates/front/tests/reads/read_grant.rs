//! A read asks the grant gate the way a write does: facts the agent's read grant does not cover are not returned, and a read by
//! an agent holding no read grant is refused with the node unit's `NotGranted` (JG1032) at 403, naming nothing it may not read
//! (docs/defects.md row 7; founder-rulings.md, the 2026-11-29 lines, his "yes to three").

use crate::setup::{Client, Server};
use serde_json::Value;
use support::failure::Failure;

/// The first agent founded with every operation but `Read` holds no read grant: its read of its own unit is refused JG1032.
#[test]
fn enforced_a_read_with_no_read_grant_is_refused_jg1032() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found_without_read(&server)?;
    client.facts(&server, client.agent)?.refused(403, "JG1032", "a read with no read grant")
}

/// The same route under the founding read grant is answered: the first agent's root read covers its own unit's facts.
#[test]
fn correct_a_read_with_the_founding_read_grant_is_answered() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let answer = client.facts(&server, client.agent)?;
    let facts = answer.answered("a read with the founding read grant")?.get("facts").and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", &answer))?;
    if facts.is_empty() {
        return Err(Failure::missing("state fact the agent's founding stated", &answer));
    }
    Ok(())
}
