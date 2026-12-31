//! The making of the step that moves a wall.

use super::act::Act;
use super::moving::Moving;
use super::step::StepAnswer;
use crate::{Front, Opened};
use base::id::Uuid;
use contract::definitions::Declared;
use contract::refusal::Refusal;
use engine::kind_rules::kinds::{Held, HeldKind};
use engine::kind_rules::updates::UpdateReason;

impl Front {
    /// The step that moves the wall `wall` to the version `held` of the kind `kind`, which the project declared, for the deploy's
    /// `reason`: it holds the project's sealed declaring act of the version, which the move carries, or the wait for the sealer to have signed
    /// it.
    pub(super) async fn moving(&self, project: &Opened, held: &Held, kind: &Declared, wall: Uuid, reason: &UpdateReason) -> Result<Moving, Refusal> {
        let carriages = self.carriages(project).await?;
        let transaction = carriages.transaction_of(kind.name(), held.version())?;
        let declaring = match self.walls(&project.environment).declaring(&project.writer, transaction).await {
            Ok(declaring) => declaring,
            Err(refusal) => {
                let refusal = Refusal::from(refusal);
                return if matches!(refusal, Refusal::HeadUnknown) { Ok(Moving::Sealing) } else { Err(refusal) };
            }
        };
        let step = StepAnswer::carrying(&Act::Move, (project.writer.wall(), wall), (held.class().number(), held.version(), &held.encoded()), kind.name(), &declaring.encode(), reason);
        Ok(Moving::Ready(Box::new(step)))
    }
}
