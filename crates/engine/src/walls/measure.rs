//! The measure of the database's size.

use crate::refusal::Refusal;
use crate::walls::door::Walls;

impl Walls {
    /// The bytes the database holds, as the server counts them through the engine's fifth fixed statement, sent on one of the pool's
    /// connections. The front asks it before a write to hold a free product to its cap.
    ///
    /// # Errors
    /// The database library's refusal of a connection, and `measure::bytes`'s own refusals.
    pub async fn measure(&self) -> Result<u64, Refusal> {
        let mut connection = self.pool.acquire().await?;
        crate::measure::bytes(&mut connection).await
    }

    /// The record stores of this database (`crate::kept`), over the walls' own connections: the records kept beside the walls of
    /// this environment, in its database alone.
    #[must_use]
    pub fn records(&self) -> sqlx::postgres::PgPool {
        self.pool.clone()
    }
}
