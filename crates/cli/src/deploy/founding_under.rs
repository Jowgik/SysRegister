//! Founds a wall under a project.

use crate::Failure;
use crate::args::Claimed;
use crate::http::Front;
use crate::http::unanswered::Served;
use crate::key::KeyFile;
use crate::key_file_cli::KeyFileCli;
use base::id::Uuid;
use contract::anchored::DeclaringAnswer;
use contract::founding::{AGENT, Founder};
use contract::place::Place;
use contract::wire::{self, Asked};
use engine::kind_rules::declaring::Declaring;
use engine::refusal::Refusal as EngineRefusal;
use serde_json::Value;
use serve::route::Route;
use std::path::Path;

/// `found-under`: the founding of `wall` (issued by `POST /v1/walls`) under the project of `place`, where `key` is placed, whose sealed
/// declaring act of its Agent kind is read from the front: the wall's first agent is of the project's Agent kind and its founding moves
/// to it. The key is placed on the wall and written back to its file `path`.
///
/// # Errors
/// The key's failures; `FrontRefused` (the project's chain is not signed by the sealer yet:
/// ask again shortly); the engine's refusal of the founding.
pub(crate) fn found_under(path: &Path, mut key: KeyFile, wall: Uuid, place: &Place, front: &Front) -> Result<Value, Failure> {
    let project = place.wall();
    let proof = key.proof(place, Claimed::Issued, Asked::Declaring.named(project, AGENT).map_err(Failure::refused)?)?;
    let on = project.to_string();
    let answer: DeclaringAnswer = front.asked(&Route::KindDeclaring { wall: &on, kind: AGENT }, Some(&proof), None)?.taken(Served::Front)?;
    let declaring = Declaring::decode(&wire::bytes(&answer.encoded).map_err(Failure::refused)?).map_err(|rule| Failure::refused(EngineRefusal::from(rule)))?;
    let founder = Founder::under(wall, project, declaring).map_err(Failure::refused)?;
    key.founded_by(path, wall, founder)
}
