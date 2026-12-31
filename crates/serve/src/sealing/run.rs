//! The sealer's run, one pass after another.

use super::halted::Halted;
use super::pass::{pass, pass_refusals};
use super::sealer_of::sealer_of;
use super::settings::Settings;
use super::taken::{Taking, drained};
use super::tell::tell;
use super::told::Told;
use contract::wire::Environment;
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use sealer::held::HeldHeads;
use sealer::s3::S3Heads;
use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::Mutex;

/// The most connections the sealer holds to its product's keys database.
pub const SEALER_KEYS_POOL: u32 = base::limits::SEALER_KEYS_CONNECTIONS;

/// The most connections the sealer holds to its product's sandbox database.
pub const SEALER_SANDBOX_POOL: u32 = base::limits::SEALER_SANDBOX_CONNECTIONS;

/// The most connections the sealer holds to its product's live database.
pub const SEALER_LIVE_POOL: u32 = base::limits::SEALER_LIVE_CONNECTIONS;

/// The sealer's run: connects, then seals the sandbox database's walls and the live database's walls, each wall's log of refusal units
/// after its blocks, tells the host each head the
/// head store took after the pass that signed it and the bytes the store uploaded in the passes, waits, and does it again, until it is stopped. It migrates nothing and writes nothing to the record: the
/// front owns the schema, and a pass before the front made it is told and tried again.
///
/// # Errors
/// The seed's, the engine's or the head store's refusal to start; `Told` when its standard output can no longer be written; it never
/// returns otherwise.
pub async fn run(settings: &Settings) -> Result<Infallible, Halted> {
    let sealer = sealer_of(&settings.seed.seed()?);
    let key = sealer.verifying_key();
    let store = S3Heads::from_env(key).await.map_err(Halted::HeadStore)?;
    // A clone counts into the store's one total, so the bytes the writer below uploads are drained here.
    let uploads = store.clone();
    // The heads of the logs of refusal units go to the same store and never to `taken`: the host is told a head by its wall, and a log's
    // head is under the log's id, which is no wall's.
    let mut refusals = HeldHeads::over(store.clone(), key);
    // Each head the store takes is held here until the host is told of it, after the pass that signed it.
    let taken = Arc::new(Mutex::new(Vec::new()));
    let mut heads = HeldHeads::over(Taking::over(store, Arc::clone(&taken)), key);
    let reader = S3Heads::from_env(key).await.map_err(Halted::HeadStore)?;
    let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(&settings.keys, SEALER_KEYS_POOL).await.map_err(Halted::Engine)?);
    let anchor = Anchor::new(Arc::new(reader), key);
    let sandbox = Walls::connect(&settings.sandbox, SEALER_SANDBOX_POOL, Arc::clone(&service), anchor.clone()).await.map_err(Halted::Engine)?;
    let live = Walls::connect(&settings.live, SEALER_LIVE_POOL, service, anchor).await.map_err(Halted::Engine)?;
    Told::Started(settings.interval.as_millis()).written()?;
    loop {
        for (environment, name, units, walls) in [(Environment::Sandbox, "sandbox", "sandbox refusal units", &sandbox), (Environment::Live, "live", "live refusal units", &live)] {
            tell(name, &pass(walls, &sealer, &mut heads).await);
            for head in drained(&taken).await {
                Told::Sealed(environment.clone(), head).written()?;
            }
            tell(units, &pass_refusals(walls, &sealer, &mut refusals).await);
        }
        let uploaded = uploads.drained_uploads();
        if uploaded > 0 {
            Told::Uploaded(uploaded).written()?;
        }
        tokio::time::sleep(settings.interval).await;
    }
}
