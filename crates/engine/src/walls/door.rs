//! The engine over one database.

use crate::keys::KeyService;
use crate::refusal::Refusal;
use crate::walls::anchor::Anchor;
use crate::writer::Writer;
use base::id::Uuid;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// The engine over one database: its connections, the key service of its wall keys, the anchor its writers resume against,
/// and the writers of the walls it has opened.
#[derive(Debug)]
pub struct Walls {
    pub(super) pool: PgPool,
    pub(super) keys: Arc<dyn KeyService>,
    pub(super) anchor: Anchor,
    pub(super) open: Mutex<BTreeMap<Uuid, Writer>>,
}

impl Walls {
    /// The anchor the engine's writers resume against: the one door to it.
    pub(crate) const fn anchor(&self) -> &Anchor {
        &self.anchor
    }

    /// An engine over the database at `url`, with at most `connections` connections, its wall keys held by `keys`, whose
    /// writers resume against the heads of `anchor`, with no wall open.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn connect(url: &str, connections: u32, keys: Arc<dyn KeyService>, anchor: Anchor) -> Result<Self, Refusal> {
        let pool = PgPoolOptions::new().max_connections(connections).connect(url).await?;
        Ok(Self { pool, keys, anchor, open: Mutex::const_new(BTreeMap::new()) })
    }
}
