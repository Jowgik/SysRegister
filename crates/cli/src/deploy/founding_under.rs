//! Founds a wall under a project.

use crate::Failure;
use crate::args::Claimed;
use crate::http::Front;
use crate::key::KeyFile;
use crate::key_file_cli::KeyFileCli;
use base::id::Uuid;
use contract::founding::Founder;
use contract::wire::{self, Asked};
use engine::kind_rules::declaring::Declaring;
use engine::refusal::Refusal as EngineRefusal;
use serde_json::Value;
use std::path::Path;

    /// `found-under`: the founding of `wall` (issued by `POST /v1/walls`) under `project`, whose sealed declaring act of its Agent kind is
    /// read from the front: the wall's first agent is of the project's Agent kind and its founding moves to it. The key is placed on the wall.
    ///
    /// # Errors
    /// The key's failures (the key must be placed on the project); `FrontRefused` (the project's chain is not signed by the sealer yet:
    /// ask again shortly); the engine's refusal of the founding.
pub(crate) fn found_under(file: &str, wall: Uuid, project: Uuid, front: &str) -> Result<Value, Failure> {
        let path = Path::new(file);
        let mut key = KeyFile::read(path)?;
        let place = key.place(project)?;
        let proof = key.proof(&place, Claimed::Issued, Asked::Declaring.named(project, "Agent").map_err(Failure::refused)?)?;
        let reply = Front::at(front)?.send("GET", &format!("/v1/walls/{project}/kinds/Agent/declaring"), Some(&proof), None)?;
        if reply.status() != 200 {
            return Err(Failure::FrontRefused(reply.into_body()));
        }
        let encoded = reply.body().get("encoded").and_then(Value::as_str).ok_or(Failure::FrontReplyUnread)?;
        let declaring = Declaring::decode(&wire::bytes(encoded).map_err(Failure::refused)?).map_err(|rule| Failure::refused(EngineRefusal::from(rule)))?;
        let founder = Founder::under(wall, project, declaring).map_err(Failure::refused)?;
        key.founded_by(path, wall, founder)
    }
