//! The wall the routes of what the sealer signed are asked of: a wall founded under a front whose head store is read under the key of
//! `support::project::sealer`, and, when the test is the sealer, the heads of that wall's chain signed and written to the head store as
//! the separate sealer does (design.md E5): its blocks read from the wall's database through a second engine, signed in order,
//! each written once. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use crate::setup::{Client, Server};
use base::id::Uuid;
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::Value;
use std::sync::Arc;
use support::failure::Failure;

/// The field `name` of an answer.
pub(crate) fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value.get(name).ok_or_else(|| Failure::missing("field", value).within(name))
}

/// The text of the field `name` of an answer.
pub(crate) fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    field(value, name)?.as_str().ok_or_else(|| Failure::missing("text", value).within(name))
}

/// The whole number of the field `name` of an answer.
pub(crate) fn whole(value: &Value, name: &str) -> Result<i64, Failure> {
    field(value, name)?.as_i64().ok_or_else(|| Failure::missing("whole number", value).within(name))
}

/// The bytes the base64 text of the field `name` of an answer holds.
pub(crate) fn held(value: &Value, name: &str) -> Result<Vec<u8>, Failure> {
    Ok(contract::wire::bytes(text(value, name)?)?)
}

/// A founded wall, and whether its heads were signed.
pub(crate) struct Sealed {
    pub(crate) server: Server,
    pub(crate) client: Client,
    /// How many heads the sealer signed and wrote: the wall's blocks.
    pub(crate) signed: usize,
}

impl Sealed {
    /// A wall founded, its chain signed and written to the head store.
    pub(crate) fn built() -> Result<Self, Failure> {
        let server = Server::start_sealed()?;
        let client = Client::found(&server)?;
        let signed = sealed(&server, client.wall)?;
        Ok(Self { server, client, signed })
    }

    /// A wall founded and no head of it signed: the head store holds none.
    pub(crate) fn unsigned() -> Result<Self, Failure> {
        let server = Server::start_sealed()?;
        let client = Client::found(&server)?;
        Ok(Self { server, client, signed: 0 })
    }
}

/// The blocks of `wall` as its database holds them, signed by the key of `support::project::sealer` and written to the head store the
/// run names; how many heads were written.
fn sealed(server: &Server, wall: Uuid) -> Result<usize, Failure> {
    support::project::run(async {
        let sealer = support::project::sealer();
        let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
        let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
        let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
        let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
        let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(server.keys_url(), 2).await?);
        let walls = Walls::connect(server.sandbox_url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
        let reopened = walls.reopen_all(&Clock::System).await?;
        let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
        let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
        match sealer.seal_log(chain, &mut store).await? {
            Outcome::Signed(written) => Ok(written),
            Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
        }
    })
}
