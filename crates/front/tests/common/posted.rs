//! The founding of a wall sent to its own route (`POST /v1/walls/{wall}/founding`), by the harnesses that found a wall as a test does and
//! not as a product's creation does: the wall is issued by the front, its founding is drawn by `common::draw`, and the reply is read here.
//! A harness that hands the founding to a product's route draws it and sends nothing from here. It stands on `sealed.rs`'s `Front`.

use super::common::{Founded, Placing, draw, open};
use super::sealed::Front;
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::command::Founding;
use contract::wire::Environment;
use serde_json::{Value, json};
use support::failure::Failure;
use support::project::Portal;

/// The portal of `front`, read from the platform wall it shows: the proof every issue and founding carries.
///
/// # Errors
/// The platform wall's answer, or a field of it that is missing or is no id, shown.
fn portal_of(front: &impl Front) -> Result<Portal, Failure> {
    let (_status, platform) = front.exchange("GET", "/v1/platform", None, None)?;
    Portal::of(&platform, front.portal())
}

/// A wall issued by the front in `environment`, on the portal's proof.
///
/// # Errors
/// An answer that names no wall, shown.
pub(crate) fn issue(front: &impl Front, environment: &Environment) -> Result<Uuid, Failure> {
    let asked = json!({"environment": environment});
    let proof = portal_of(front)?.proof("POST", "/v1/walls", Some(&asked))?;
    let (_status, issued) = front.exchange("POST", "/v1/walls", Some(&proof), Some(&asked))?;
    Ok(id::parse(issued.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?)
}

/// A wall issued in `environment` and its founding sent, as `placing` says: the wall, the status and the JSON the front answered, whatever
/// they are. The first key the founding registers is the signer's, or one made from `another` when that is given.
///
/// # Errors
/// The issue of the wall, or a founding act the engine's types refuse, shown.
pub(crate) fn post(front: &impl Front, environment: &Environment, state: Uuid, placing: &Placing<'_>, another: Option<&[u8]>) -> Result<(Founded, u16, Value), Failure> {
    post_granting(front, environment, state, placing, another, open)
}

/// `post`, the first agent's grant of each operation given by `grant` (`common::draw`).
///
/// # Errors
/// As `post`.
pub(crate) fn post_granting(front: &impl Front, environment: &Environment, state: Uuid, placing: &Placing<'_>, another: Option<&[u8]>, grant: impl Fn(Founding, Operation) -> Founding) -> Result<(Founded, u16, Value), Failure> {
    let wall = issue(front, environment)?;
    let (founded, mut body) = draw(wall, state, None, placing, another, grant)?;
    // The route reads the command and the key; the wall is in its path.
    if let Some(fields) = body.as_object_mut() {
        let _wall = fields.remove("wall");
    }
    let target = format!("/v1/walls/{wall}/founding");
    let proof = portal_of(front)?.proof("POST", &target, Some(&body))?;
    let (status, reply) = front.exchange("POST", &target, Some(&proof), Some(&body))?;
    Ok((founded, status, reply))
}

/// A wall issued in `environment` and founded by a first key made here, as `placing` says: its founding must be applied. The wall, and the
/// front's answer.
///
/// # Errors
/// As `post`; a founding the front did not apply, shown.
pub(crate) fn found(front: &impl Front, environment: &Environment, state: Uuid, placing: &Placing<'_>) -> Result<(Founded, Value), Failure> {
    let (founded, status, reply) = post(front, environment, state, placing, None)?;
    if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") {
        Ok((founded, reply))
    } else {
        Err(Failure::unequal("the founding act", &(200, "applied"), &(status, reply)))
    }
}
