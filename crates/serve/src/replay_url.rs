//! The URL of a replay's database.

use base::id::Uuid;
use contract::refusal::Refusal;
use engine::logins::Closed;

/// The URL of `replay`'s fresh database on the server of `sandbox`.
pub(crate) fn replay_url(sandbox: &str, replay: Uuid) -> Result<String, Refusal> {
    let (server, _database) = sandbox.rsplit_once('/').ok_or(Refusal::ReplayUnmade)?;
    Ok(format!("{server}/{}", Closed::Replay { replay }.name()))
}
