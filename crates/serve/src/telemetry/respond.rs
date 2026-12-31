//! The one place a request the front reads is answered.

use super::entry::Entry;
use super::seen::Seen;
use super::stamp::stamped;
use crate::{Front, Reply};
use contract::refusal::Refusal;
use hyper::Response;

impl Front {
    /// The answer to one request, its reply decided: written as the wire shows it, counted in the product's usage table, each proof
    /// that held given its line in the request log of the database, counted in the telemetry and stamped with its id. The one place a
    /// request the front reads is answered; neither count nor line changes the reply.
    pub(crate) async fn respond(&self, seen: Seen, reply: Result<Reply, Refusal>) -> Response<String> {
        let id = base::id::issue();
        let response = crate::shown(reply);
        self.count_answered(&seen, response.status()).await;
        let entry = Entry::answered(id, &seen, response.status());
        self.logged_lines(&entry, &seen).await;
        self.telemetry.record(entry, &seen).await;
        stamped(response, id)
    }
}
