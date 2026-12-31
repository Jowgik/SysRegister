//! Runs the steps of the key service's database.

use crate::keys::key_store::KeyStore;
use crate::migrate::{applied, migrator_of};
use crate::refusal::Refusal;
use sqlx::migrate::Migrator;

impl KeyStore {
    /// The migrator of the key service's database. Crate-visible: `Walls` is the only run door.
    #[must_use]
    pub(crate) fn migrator() -> Migrator {
        migrator_of(Self::migrations())
    }

    /// Apply the key service's steps (`migrator`), each once.
    ///
    /// # Errors
    /// As `Walls::apply`.
    pub async fn migrate(&self) -> Result<(), Refusal> {
        applied(&self.pool, &Self::migrator()).await
    }
}
