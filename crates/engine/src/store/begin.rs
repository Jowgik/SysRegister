//! Beginning the database transaction of a wall.

use super::around::Around;
use super::clock::Clock;
use super::walled::Walled;
use super::work::Work;
use crate::keys::KeyService;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::PgPool;
use std::sync::Arc;

impl Work {
    /// Begin the database transaction of `wall`, under the key the key service holds for it.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall; the database library's refusal, typed.
    pub(crate) async fn begin(pool: &PgPool, wall: Uuid, keys: &Arc<dyn KeyService>) -> Result<Self, Refusal> {
        let key = keys.wall_key(wall).await?;
        let transaction = Walled::snapshot(pool, wall).await?;
        Ok(Self { key, keys: Arc::clone(keys), transaction, around: Around::Refuse, clock: Clock::Unread })
    }

    /// Begin the database transaction of `wall` for the writer's load of its memory: a row whose tag fails is left out of the
    /// read, never used (design.md section 11: the units it touches are held out, the rest of the wall writes).
    ///
    /// # Errors
    /// As `begin`.
    pub(crate) async fn begin_around(pool: &PgPool, wall: Uuid, keys: &Arc<dyn KeyService>) -> Result<Self, Refusal> {
        let mut work = Self::begin(pool, wall, keys).await?;
        work.around = Around::Skip;
        Ok(work)
    }
}
