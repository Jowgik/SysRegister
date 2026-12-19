//! The applying of the schema to the database.

use crate::migrate::applied;
use crate::refusal::Refusal;
use crate::schema;
use crate::walls::door::Walls;
use sqlx::migrate::Migrator;

impl Walls {
    /// Apply the schema: every unit's table, as numbered migrations (ADR 0002), each once.
    ///
    /// # Errors
    /// The migrator's refusal or the database's own refusal of a step, as `apply` gives it.
    pub async fn migrate(&self) -> Result<(), Refusal> {
        self.apply(&schema::Step::migrator()).await
    }

    /// Apply a migrator's steps: those not yet applied, in order, each recorded with its checksum; a step already applied
    /// whose statement changed is refused.
    ///
    /// # Errors
    /// The migrator's refusal, one variant for each cause it names (`MigrationMismatch` for an applied step whose statement
    /// changed), or the database's own refusal of a step.
    pub async fn apply(&self, migrator: &Migrator) -> Result<(), Refusal> {
        applied(&self.pool, migrator).await
    }
}
