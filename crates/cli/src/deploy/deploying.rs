//! Moves a definitions file to a wall.

use crate::Failure;
use crate::args::Claimed;
use crate::deploy::request::Request;
use crate::http::unanswered::Served;
use crate::signs::Signs;
use base::limits::DEPLOY_CALLS;
use contract::definitions::Definitions;
use contract::names::Names;
use contract::place::Place;
use contract::refusal::Refusal;
use serde_json::{Value, json};
use serve::deploy::{Deploy, DeployAnswer};
use serve::route::Route;

/// `deploy`: the file moved to the wall, every act signed by `key` on the project and on the wall. Each call carries the acts signed so
/// far; the answer's `next` alone is signed and sent again, and a refused step ends the deploy with its code, its words and its units.
///
/// # Errors
/// `DefinitionsUnread`; the file's refusals (`Definitions`); the key's failures; `FrontRefused` for a refusal of the front;
/// `FrontReplyUnread` for a body that is neither a refusal nor a deploy's answer; `DeployRefused` for an act the engine refused; `DeployUnfinished` when the calls made were not enough.
pub(crate) fn deploy(key: &impl Signs, request: &Request<'_>) -> Result<Value, Failure> {
    let text = std::fs::read_to_string(request.definitions).map_err(|unread| Failure::DefinitionsUnread(unread.kind()))?;
    let (project, wall) = (request.project.wall(), request.wall.wall());
    let compiled = Definitions::parse(&text).and_then(|parsed| parsed.compile(&Names::of(project), &text)).map_err(|refused| Failure::refused(Refusal::Definitions(refused)))?;
    let named = project.to_string();
    let route = Route::Deploy { wall: &named };
    let proven = |place: &Place| key.received(place, Claimed::Issued, Deploy::asked(place.wall(), &request.to)?);
    let mut acts = Vec::new();
    let mut applied: Vec<Value> = Vec::new();
    for call in 1..=DEPLOY_CALLS {
        let (project_proof, wall_proof) = (proven(request.project).map_err(Failure::refused)?, proven(request.wall).map_err(Failure::refused)?);
        let body = Deploy::request(&text, &request.to, wall, &project_proof, &wall_proof, &acts).map_err(Failure::refused)?;
        let reply = request.front.asked(&route, None, Some(&body))?;
        // The front answers a step the engine refused with the deploy's answer, under the status of the step's own code; a refusal of the
        // request itself is the body with a `code` at its top. The body tells them apart, never the status.
        if reply.body().get("code").is_some() {
            return Err(reply.refusing(Served::Front));
        }
        let answer: DeployAnswer = reply.read(Served::Front)?;
        applied.extend(answer.applied().iter().map(|each| json!(each)));
        if let Some(refused) = answer.refused() {
            return Err(Failure::DeployRefused(json!({"refused": refused, "applied": applied})));
        }
        if answer.done() || answer.next().is_empty() {
            return Ok(json!({
                "project": named,
                "wall": wall.to_string(),
                "environment": request.to.word(),
                "applied": applied,
                "sealing": answer.sealing(),
                "done": answer.done(),
                "calls": call,
            }));
        }
        // A step for any wall but the project and the wall moved is signed for none.
        acts = answer
            .signed(&compiled, |on| {
                let place = if on == project {
                    request.project
                } else if on == wall {
                    request.wall
                } else {
                    return Err(Refusal::DeployWallForeign);
                };
                key.signer(place, Claimed::Issued)
            })
            .map_err(Failure::refused)?;
    }
    Err(Failure::DeployUnfinished)
}
