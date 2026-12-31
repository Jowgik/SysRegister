//! Deploys a definitions file with a developer's own secret key (ADR 0021, point 4).

use crate::Failure;
use crate::args::Claimed;
use crate::deploy::deploying::deploy;
use crate::deploy::request::Request;
use crate::http::unanswered::{How, Illegible, Served};
use crate::http::{Front, Under};
use crate::signs::Signs as _;
use crate::unplaced::Unplaced;
use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody};
use serde_json::Value;
use serve::deploy::Target;
use serve::keys::{HomeAnswer, PlaceAnswer, Secret};
use serve::route::Route;
use std::path::Path;

/// The id `text` writes.
fn id_of(text: &str) -> Result<Uuid, Failure> {
    id::parse(text).map_err(Failure::refused)
}

/// Where `secret` signs on the wall of `home`.
fn place_of(secret: &Secret, home: &HomeAnswer) -> Result<Place, Failure> {
    Ok(Place::new(id_of(&home.wall)?, KeyIds::new(secret.origin(), secret.key(), id_of(&home.agent)?), id::issue()))
}

/// Where the front says `secret` signs (`GET /v1/keys/{key}/place`), held to the secret that asked: an answer for another key, origin or
/// project wall is never used. The secret does not hold its agent, which is what the front answers, so the claim names the key in its
/// place, as both SDKs do.
///
/// # Errors
/// The trigger unit's refusal of the secret; the front's refusals; `FrontReplyUnread` for an answer that is not this key's.
fn placed(secret: &Secret, front: &Front) -> Result<PlaceAnswer, Failure> {
    let asks = Place::new(secret.wall(), KeyIds::new(secret.origin(), secret.key(), secret.key()), id::issue());
    let hash = Asked::Place.hash(secret.key()).map_err(Failure::refused)?;
    let proof = ProofBody::shown(&secret.received(&asks, Claimed::Issued, hash).map_err(Failure::refused)?);
    let key = secret.key().to_string();
    let reply = front.asked(&Route::Place { key: &key }, Some(&proof), None)?;
    let status = reply.status();
    let answer: PlaceAnswer = reply.taken(Served::Front)?;
    if id_of(&answer.key)? == secret.key() && id_of(&answer.origin)? == secret.origin() && id_of(&answer.project.wall)? == secret.wall() {
        Ok(answer)
    } else {
        Err(Failure::FrontReplyUnread(Illegible { served: Served::Front, how: How::OfNoRoute(status) }))
    }
}

/// `sreg deploy`: the file moved to the wall of the secret key's environment, on the product's own path of `front`, every step signed by
/// the key.
///
/// # Errors
/// As `placed` and `deploy`; `KeyWallUnknown` when the key's environment has no wall yet.
pub(crate) fn by_secret(secret: &Secret, front: Front, definitions: &Path) -> Result<Value, Failure> {
    let answer = placed(secret, &front)?;
    let to = Target::of(&answer.environment).map_err(Failure::refused)?;
    let Some(home) = &answer.environment_wall else { return Err(Failure::KeyWallUnknown(Unplaced::NotFounded(to))) };
    let (project, wall) = (place_of(secret, &answer.project)?, place_of(secret, home)?);
    let front = front.reached(Under::Product(id_of(&answer.product)?));
    deploy(secret, &Request::of(definitions, to, &front, &project, &wall))
}
