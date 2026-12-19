//! The proof that a developer was started on the platform wall.

use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use contract::attributes::ACCOUNT;
use contract::refusal::Refusal;

impl Front {
    /// The developer was started on the platform wall: its account fact stands.
    pub(super) async fn started_developer(&self, developer: Uuid) -> Result<(), Refusal> {
        let facts = self.platform_facts(developer).await?;
        match Stated::of(&facts, ACCOUNT) {
            Stated::Value(_account) => Ok(()),
            Stated::Unstated => Err(Refusal::DeveloperNotStarted),
        }
    }
}
