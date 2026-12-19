//! A deploy as the route reads it, not yet proven.

use super::target::Target;
use base::id::Uuid;
use engine::command::Command;
use trigger::claim::Received;

/// A deploy as `POST /v1/walls/{wall}/deploy` parses it: the file's text, what it moves, the two proofs and the acts, not yet proven.
#[derive(Debug)]
pub struct Deploy {
    pub(super) definitions: String,
    pub(super) target: Target,
    pub(super) wall: Uuid,
    pub(super) project: Received,
    pub(super) walled: Received,
    pub(super) acts: Vec<(Uuid, Command)>,
}

impl Deploy {
    /// The two proofs the request carries, each with the wall it names: the project's and the wall moved's. The front counts each once
    /// (`Front::entered`).
    pub(crate) const fn proofs(&self, project: Uuid) -> [(Uuid, &Received); 2] {
        [(project, &self.project), (self.wall, &self.walled)]
    }
}
