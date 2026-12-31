//! A project's declaring act of a kind, read from the front: the act a business wall's founding or move carries (design.md 4.7). It asks the
//! front for nothing but one request, so a harness that seals its project's chain by its own means (`restart`) includes this file and not
//! `sealed.rs`, which seals.

use super::common::key_of;
use base::id;
use engine::kind_rules::declaring::Declaring;
use contract::place::Place;
use contract::wire::{Asked, ProofBody};
use serde_json::Value;
use support::failure::Failure;
use trigger::claim::{Claim, Custom, Received};

/// What a harness's server gives the reading: one request.
pub(crate) trait Exchange {
    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON. The status and the JSON.
    fn ask(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), Failure>;
}

/// The claim over `hash` at `place`, signed now by the key `secret` makes.
fn proved(place: &Place, secret: &[u8], hash: [u8; 32]) -> Result<Received, Failure> {
    let key = key_of(place, secret)?;
    let made = id::issue();
    Ok(Claim::new(&key, |name| place.named(made, &name), hash, Custom::Absent)?.sign(&key)?)
}

/// The declaring act of the kind named `kind` of the project wall at `place`, read from the front (`GET /v1/walls/{wall}/kinds/{kind}/declaring`)
/// under the key `secret` makes, for a project whose chain is already sealed: the act of the version in force.
///
/// # Errors
/// The front's refusal, shown; an answer with no declaring act or one that does not decode.
pub(crate) fn declaring_read(front: &impl Exchange, place: &Place, secret: &[u8], kind: &str) -> Result<Declaring, Failure> {
    let wall = place.wall();
    let proof = ProofBody::shown(&proved(place, secret, Asked::Declaring.named(wall, kind)?)?);
    let (status, read) = front.ask("GET", &format!("/v1/walls/{wall}/kinds/{kind}/declaring"), Some(&proof), None)?;
    let encoded = read.get("encoded").and_then(Value::as_str).ok_or_else(|| Failure::missing("encoded declaring act", &(status, &read)))?;
    Ok(Declaring::decode(&contract::wire::bytes(encoded)?)?)
}
