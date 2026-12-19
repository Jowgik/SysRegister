//! Moves a definitions file to a wall.

use crate::Failure;
use crate::args::Claimed;
use crate::deploy::request::Request;
use crate::http::Front;
use crate::key::KeyFile;
use crate::key_file_cli::KeyFileCli;
use base::id::Uuid;
use contract::definitions::Definitions;
use contract::names::Names;
use contract::refusal::Refusal;
use serde_json::{Value, json};
use serve::deploy::{Deploy, DeployAnswer, Target};

/// How many calls of the deploy route one run makes: the steps of one deploy are a project's facts, its kinds, the wall's facts and its
/// moves, each asked by the answer before it.
const CALLS: usize = 8;

    /// `deploy`: the file moved to the wall, every act signed by this key on the project and on the wall.
    ///
    /// # Errors
    /// `DefinitionsUnread`; the file's refusals (`Definitions`); the key's failures; `FrontRefused` for a refusal of the front;
    /// `DeployRefused` for an act the engine refused; `DeployUnfinished` when the calls made were not enough.
pub(crate) fn deploy(key: &KeyFile, request: &Request<'_>) -> Result<Value, Failure> {
        let target = Target::of(request.to).map_err(Failure::refused)?;
        let text = std::fs::read_to_string(request.definitions).map_err(|_unread| Failure::DefinitionsUnread)?;
        let (project, wall) = (request.project, request.wall);
        let compiled = Definitions::parse(&text).and_then(|parsed| parsed.compile(&Names::of(project), &text)).map_err(|refused| Failure::refused(Refusal::Definitions(refused)))?;
        let (project_place, wall_place) = (key.place(project)?, key.place(wall)?);
        let front = Front::at(request.front)?;
        let mut acts = Vec::new();
        let mut applied: Vec<Value> = Vec::new();
        for call in 1..=CALLS {
            let asked = |on: Uuid| Deploy::asked(on, target.clone()).map_err(Failure::refused);
            let proofs = (key.received(&project_place, Claimed::Issued, asked(project)?)?, key.received(&wall_place, Claimed::Issued, asked(wall)?)?);
            let body = Deploy::request(&text, target.clone(), wall, &proofs.0, &proofs.1, &acts).map_err(Failure::refused)?;
            let reply = front.send("POST", &format!("/v1/walls/{project}/deploy"), None, Some(&body))?;
            if reply.body().get("code").is_some() || (reply.status() != 200 && reply.status() != 409) {
                return Err(Failure::FrontRefused(reply.into_body()));
            }
            let answer: DeployAnswer = serde_json::from_value(reply.into_body()).map_err(|_not_an_answer| Failure::FrontReplyUnread)?;
            applied.extend(answer.applied().iter().map(|each| json!(each)));
            if let Some(refused) = answer.refused() {
                return Err(Failure::DeployRefused(json!({"refused": refused, "applied": applied})));
            }
            if answer.done() || answer.next().is_empty() {
                return Ok(json!({
                    "project": project.to_string(),
                    "wall": wall.to_string(),
                    "environment": request.to,
                    "applied": applied,
                    "sealing": answer.sealing(),
                    "done": answer.done(),
                    "calls": call,
                }));
            }
            // A key of this file is placed on both walls (checked above), so the signer of a step is never refused here.
            acts = answer
                .signed(&compiled, |on| {
                    let place = if on == project { project_place.clone() } else { wall_place.clone() };
                    key.signer(&place, Claimed::Issued).map_err(|_unplaced| Refusal::StepUnknown)
                })
                .map_err(Failure::refused)?;
        }
        Err(Failure::DeployUnfinished)
    }
