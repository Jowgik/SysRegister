//! Shapes one request the front answered, from its line in the wall's request log or from the front's memory.

use super::answers::RequestAnswer;
use super::entry::Entry;
use super::latency::micros;
use base::mark::Read;
use contract::refusal::Refusal;
use store::request_log::RequestLine;

impl From<&RequestLine<Read>> for RequestAnswer {
    /// One line of the request log as the wire shows it: a request a proof proved.
    fn from(line: &RequestLine<Read>) -> Self {
        let (request, head) = (line.request(), line.request().head());
        Self {
            id: request.id().to_string(),
            at: line.at(),
            method: head.method().to_owned(),
            route: head.route().map(str::to_owned),
            status: i64::from(request.status()),
            took: request.took(),
            agent: Some(request.agent().to_string()),
            key: Some(request.key().to_string()),
            sent: String::from(head.client().sent()),
            client: head.client().name(),
        }
    }
}

impl TryFrom<&Entry> for RequestAnswer {
    type Error = Refusal;

    /// One request the front's memory keeps as the wire shows it: `ClockBeforeEpoch` for a time before 1970, `CountBeyondRange` for a time
    /// or a latency the wire cannot show.
    fn try_from(entry: &Entry) -> Result<Self, Refusal> {
        Ok(Self {
            id: entry.id.to_string(),
            at: micros(entry.at.duration_since(std::time::UNIX_EPOCH).map_err(|_before_1970| Refusal::ClockBeforeEpoch)?)?,
            method: entry.method.clone(),
            route: entry.route.clone(),
            status: i64::from(entry.status),
            took: micros(entry.took)?,
            agent: entry.of.as_ref().map(|caller| caller.agent().to_string()),
            key: entry.of.as_ref().map(|caller| caller.key().to_string()),
            sent: String::from(entry.client.sent()),
            client: entry.client.name(),
        })
    }
}
