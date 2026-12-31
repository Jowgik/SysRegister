//! A deploy as the route reads it, not yet proven.

use super::ends::Signs;
use super::target::Target;
use action::operation::Operation;
use base::id::Uuid;
use engine::command::Command;
use engine::kind_rules::updates::UpdateReason;
use trigger::claim::Received;

/// A deploy as `POST /v1/walls/{wall}/deploy` parses it: the file's text, what it moves, the two proofs, the acts and why the
/// developer deploys, not yet proven.
#[derive(Debug)]
pub struct Deploy {
    pub(super) definitions: String,
    pub(super) target: Target,
    pub(super) wall: Uuid,
    pub(super) project: Received,
    pub(super) walled: Received,
    pub(super) acts: Vec<(Uuid, Command)>,
    pub(super) signs: Signs,
    pub(super) reason: UpdateReason,
}

impl Deploy {
    /// The operation a deploy calls on each of its two walls: every step it asks to be signed declares a fact or a kind, moves a wall to
    /// a version or takes a step of a kind's end, and each of those acts is the operation Declare (`Content::carries_kind`).
    pub(crate) const CALLS: Operation = Operation::Declare;

    /// The two proofs the request carries, each with the wall it names: the project's and the wall moved's. The front counts each once
    /// (`Front::entered`).
    pub(crate) const fn proofs(&self, project: Uuid) -> [(Uuid, &Received); 2] {
        [(project, &self.project), (self.wall, &self.walled)]
    }
}
