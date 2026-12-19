//! The reading of a query from its request.

use super::body::QueryBody;
use super::read::QueryRead;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Asked, ProofBody};

/// The query pair that carries the query's JSON, after the kind's.
pub(crate) const QUERY: &str = "query";

/// The kind's name and the query's text of a query of the units route: `kind={name}&query={json}`, each percent-decoded.
fn split(text: &str) -> Result<(String, String), Refusal> {
    let (first, second) = text.split_once('&').ok_or(Refusal::KindUnnamed)?;
    let kind = first.strip_prefix(contract::wire::KIND).and_then(|rest| rest.strip_prefix('=')).ok_or(Refusal::KindUnnamed)?;
    let query = second.strip_prefix(QUERY).and_then(|rest| rest.strip_prefix('=')).ok_or(Refusal::KindUnnamed)?;
    Ok((wire::unescaped(kind)?, wire::unescaped(query)?))
}

impl QueryRead {
    /// The read of `GET /v1/walls/{wall}/units?kind={name}&query={json}`: the proof in the `jowgik-proof` header, over the wall, the name and
    /// the query's exact text.
    ///
    /// # Errors
    /// `KindUnnamed` for a query that is not those two pairs; `BodyNotJson` for a query that is not the query's JSON; as `Read::facts` for
    /// the proof.
    pub fn parse(header: &[u8], wall: Uuid, text: &str) -> Result<Self, Refusal> {
        let (kind, query) = split(text)?;
        let body: QueryBody = wire::json(query.as_bytes())?;
        let parsed: ProofBody = wire::json(header)?;
        let received = parsed.received(wall, Asked::Query.listing(wall, &[kind.clone(), query])?)?;
        Ok(Self { kind, body, received })
    }
}
