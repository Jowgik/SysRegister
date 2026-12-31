//! The request log's lines of one answered request, written to the database before its reply.

use super::entry::Entry;
use super::latency::micros;
use super::proof::Proof;
use super::seen::Seen;
use super::used::Used;
use crate::Front;
use crate::caller::Caller;
use crate::error_stream::named;
use contract::refusal::Refusal;
use store::request_log::{Head, Request};

impl Front {
    /// Each proof that held on the request `entry` answers, its line appended to the request log of the wall it proved
    /// (`Walls::log_request`), with the use of its key's limit, before the reply is sent: the log is kept in the database alone, so a
    /// front started again reads it back. A request no proof proved has no line. A line the engine refuses is written to the error
    /// stream and the reply stands, as no telemetry changes a reply.
    pub(super) async fn logged_lines(&self, entry: &Entry, seen: &Seen) {
        for proof in &seen.proofs {
            match proof {
                Proof::Proven { caller, used } => {
                    if let Err(refused) = self.line_logged(caller, entry, used).await {
                        // Non-fatal: the request is answered already, and its act, when it made one, stands in the wall's record.
                        named(format_args!("telemetry: the request {} has no line in the log of the wall {}: {refused:?}", entry.id, caller.wall()));
                    }
                }
                Proof::Refused { .. } => {}
            }
        }
    }

    /// The line of the request `entry` answers, proven for `caller`, appended to the log of the caller's wall.
    async fn line_logged(&self, caller: &Caller, entry: &Entry, used: &Used) -> Result<(), Refusal> {
        let opened = self.opened(caller.wall()).await?;
        let head = Head::of(entry.method.clone(), entry.route.clone(), entry.client.clone());
        let request = Request::of(entry.id, head, entry.status, micros(entry.took)?, caller.agent(), caller.key(), used.clone());
        Ok(self.walls(&opened.environment).log_request(&opened.writer, request).await?)
    }
}

#[cfg(test)]
#[path = "../../tests/doors/caller.rs"]
mod doors;
