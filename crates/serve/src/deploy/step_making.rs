//! The making of a step.

use super::act::Act;
use super::step::StepAnswer;
use base::id::Uuid;
use contract::wire;

impl StepAnswer {
    /// The step that declares `attributes` on `wall`, a wall of `project`.
    pub(super) fn declare_facts(project: Uuid, wall: Uuid, attributes: &[Uuid]) -> Self {
        Self {
            act: String::from(Act::DeclareFacts.word()),
            wall: wall.to_string(),
            project: project.to_string(),
            reason: String::from("declares the facts of the definitions"),
            attributes: attributes.iter().map(Uuid::to_string).collect(),
            kind: String::new(),
            version: 0,
            class: 0,
            body: String::new(),
            declaring: String::new(),
        }
    }

    /// The step that declares in `project` or moves `wall` to the version `held` of the kind `kind`; a move carries the project's sealed
    /// declaring act of it.
    pub(super) fn carrying(act: Act, project: Uuid, wall: Uuid, held: (i64, i64, &[u8]), kind: &str, declaring: &[u8]) -> Self {
        let (class, version, body) = held;
        let reason = match act {
            Act::Move => format!("moves to {kind} version {version}"),
            Act::DeclareFacts | Act::DeclareKind => format!("declares {kind} version {version}"),
        };
        Self {
            act: String::from(act.word()),
            wall: wall.to_string(),
            project: project.to_string(),
            reason,
            attributes: Vec::new(),
            kind: String::from(kind),
            version,
            class,
            body: wire::base64(body),
            declaring: wire::base64(declaring),
        }
    }
}
