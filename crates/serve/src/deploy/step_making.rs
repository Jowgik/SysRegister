//! The making of a step.

use super::act::Act;
use super::step::StepAnswer;
use base::id::Uuid;
use contract::wire;
use engine::kind_rules::updates::UpdateReason;

impl StepAnswer {
    /// The step that declares `attributes` on `wall`, a wall of `project`, for the deploy's `reason`.
    pub(super) fn declare_facts(project: Uuid, wall: Uuid, attributes: &[Uuid], reason: &UpdateReason) -> Self {
        Self { attributes: attributes.iter().map(Uuid::to_string).collect(), ..Self::carrying(&Act::DeclareFacts, (project, wall), (0, 0, &[]), "", &[], reason) }
    }

    /// The step that declares in the project or moves the wall of `walls`, the project and the wall, to the version `held` of the kind
    /// `kind`, for the deploy's `reason`; a move carries the project's sealed declaring act of it.
    pub(super) fn carrying(act: &Act, walls: (Uuid, Uuid), held: (i64, i64, &[u8]), kind: &str, declaring: &[u8], reason: &UpdateReason) -> Self {
        let ((project, wall), (class, version, body)) = (walls, held);
        Self {
            act: String::from(act.word()),
            wall: wall.to_string(),
            project: project.to_string(),
            reason: String::from(reason.text()),
            attributes: Vec::new(),
            kind: String::from(kind),
            version,
            class,
            body: wire::base64(body),
            declaring: wire::base64(declaring),
        }
    }

    /// The step `act`, a `deprecate` or a `keep`, of the kind `kind` on `wall`, a wall of `project`, for the deploy's `reason`: it names the
    /// kind and carries no version.
    pub(super) fn ending(act: &Act, project: Uuid, wall: Uuid, kind: &str, reason: &UpdateReason) -> Self {
        Self::carrying(act, (project, wall), (0, 0, &[]), kind, &[], reason)
    }
}
