//! A project's sealed declaring act, for the harnesses whose test is the sealer: the chain of the project wall is signed here and written to
//! the head store, as the separate sealer does (design.md E5), and the act is read from the front. A harness that runs the sealer's own
//! binary reads the act from the front and signs nothing from here.

use super::common::AGENT;
use super::declared::{Exchange, declaring_read};
use base::id::Uuid;
use engine::keys::{KeyService, KeyStore};
use engine::kind_rules::declaring::Declaring;
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use contract::place::Place;
use contract::wire::Environment;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::Value;
use std::sync::Arc;
use support::failure::Failure;

/// What a harness's server gives the sealing: one request, and the databases the sealer reads a wall's chain from.
pub(crate) trait Front {
    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON. The status and the JSON.
    fn exchange(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), Failure>;

    /// The URL of the database that holds the walls of `environment`.
    fn database(&self, environment: Environment) -> &str;

    /// The URL of the database that holds the walls' keys.
    fn keys(&self) -> &str;

    /// The secret the front's portal key is of: the portal's proof of a request is made with it (`support::project::Portal`).
    fn portal(&self) -> &[u8];
}

impl<T: Front> Exchange for T {
    fn ask(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), Failure> {
        self.exchange(method, path, proof, body)
    }
}

/// The chain of `wall`, which the database of `environment` holds, signed by the sealer this test is and written to the head store, as the
/// separate sealer does (design.md E5): its blocks read through a second engine, each head written once. The number of heads written.
///
/// # Errors
/// The head store, the key service or the database unreachable, a wall the database did not found, or a chain the sealer withheld, shown.
pub(crate) fn seal(front: &impl Front, wall: Uuid, environment: Environment) -> Result<usize, Failure> {
    support::project::run(async {
        let sealer = support::project::sealer();
        let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
        let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
        let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
        let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
        let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(front.keys(), 2).await?);
        let walls = Walls::connect(front.database(environment), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
        let reopened = walls.reopen_all(&Clock::System).await?;
        let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
        let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
        match sealer.seal_log(chain, &mut store).await? {
            Outcome::Signed(written) => Ok(written),
            Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
        }
    })
}

/// The declaring act of the Agent kind of the project wall at `place`, founded in `environment` and signed there by the key `secret` makes,
/// as the project's wall sealed it: its chain is signed by the sealer, then the act is read from the front
/// (`GET /v1/walls/{wall}/kinds/Agent/declaring`).
///
/// # Errors
/// The sealer's or the front's refusal, shown; an answer with no declaring act or one that does not decode.
pub(crate) fn declaring_of(front: &impl Front, environment: Environment, place: &Place, secret: &[u8]) -> Result<Declaring, Failure> {
    let _written = seal(front, place.wall(), environment)?;
    declaring_read(front, place, secret, AGENT)
}

