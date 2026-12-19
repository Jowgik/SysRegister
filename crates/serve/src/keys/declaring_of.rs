//! The project's declaring act of its Agent kind.

use crate::Front;
use base::id::Uuid;
use contract::founding::AGENT;
use contract::refusal::Refusal;
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::kinds::HeldKind;

impl Front {
    /// The project's declaring act of its Agent kind as its wall sealed it, which a wall founded under the project carries.
    ///
    /// # Errors
    /// `KindUnknown`; the engine's refusal of the read, a head the sealer has not signed yet among them.
    pub(crate) async fn declaring_of(&self, project: Uuid) -> Result<Declaring, Refusal> {
        let opened = self.opened(project).await?;
        let carriages = self.carriages(&opened).await?;
        let version = carriages.in_force(project)?.in_force(AGENT).ok_or(Refusal::KindUnknown)?.version();
        let transaction = carriages.transaction_of(AGENT, version)?;
        Ok(self.walls(&opened.environment).declaring(&opened.writer, transaction).await?)
    }
}
