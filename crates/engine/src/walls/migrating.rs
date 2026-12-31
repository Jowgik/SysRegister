//! The applying of the schema to the database.

use crate::migrate::{locked, ran};
use crate::refusal::Refusal;
use crate::schema;
use crate::walls::door::Walls;
use crate::walls::founded_before::Foundings;
use sqlx::migrate::Migrator;

impl Walls {
    /// Apply the schema: every unit's table, as numbered migrations (ADR 0002), each once.
    ///
    /// # Errors
    /// The migrator's refusal or the database's own refusal of a step, as `apply` gives it.
    pub async fn migrate(&self) -> Result<(), Refusal> {
        self.apply(&schema::Step::migrator()).await?;
        let _effects = crate::kept::made::<crate::effect::EffectEventRow>(&self.pool).await?;
        let _outbox = crate::kept::made::<crate::effect::OutboxEventRow>(&self.pool).await?;
        Ok(())
    }

    /// Apply a migrator's steps: those not yet applied, in order, each recorded with its checksum; a step already applied
    /// whose statement changed is refused.
    ///
    /// A run that applies the row security step to a record that holds founding acts derives the walls it founded from those acts first,
    /// under the migrator's lock (`Foundings::read`): a founded wall the key service does not list is refused `WallKeyUnavailable` before
    /// any step is applied, so the record stays read whole until the key service is the record's; after the run each founded wall is put
    /// on the record's own list (`listed`).
    ///
    /// # Errors
    /// The migrator's refusal, one variant for each cause it names (`MigrationMismatch` for an applied step whose statement
    /// changed), or the database's own refusal of a step; `WallKeyUnavailable` as above; the key service's refusal of its list; as
    /// `listed`.
    pub async fn apply(&self, migrator: &Migrator) -> Result<(), Refusal> {
        let mut held = locked(&self.pool, migrator).await?;
        let foundings = Foundings::read(&mut held, migrator).await?;
        match &foundings {
            Foundings::Named(walls) => {
                if !walls.is_subset(&self.keys.issued().await?) {
                    return Err(Refusal::WallKeyUnavailable);
                }
            }
            Foundings::Secured | Foundings::NoActNodes => {}
        }
        ran(held, migrator).await?;
        match foundings {
            Foundings::Named(_walls) => self.listed().await.map(|_founded| ()),
            Foundings::Secured | Foundings::NoActNodes => Ok(()),
        }
    }
}
