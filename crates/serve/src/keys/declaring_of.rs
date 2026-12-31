//! The project's declaring act of a kind.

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
        self.declaring_kind(project, AGENT).await
    }

    /// The project's declaring act of the version in force of its kind `name`, as its wall sealed it, which a wall that moves to the
    /// version carries.
    ///
    /// # Errors
    /// As `declaring_of`.
    pub(crate) async fn declaring_kind(&self, project: Uuid, name: &str) -> Result<Declaring, Refusal> {
        let opened = self.opened(project).await?;
        let carriages = self.carriages(&opened).await?;
        let version = carriages.in_force(project)?.in_force(name).ok_or(Refusal::KindUnknown)?.version();
        let transaction = carriages.transaction_of(name, version)?;
        Ok(self.walls(&opened.environment).declaring(&opened.writer, transaction).await?)
    }
}
