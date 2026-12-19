//! The sealer's run, one pass after another.

use super::halted::Halted;
use super::pass::pass;
use super::sealer_of::sealer_of;
use super::settings::Settings;
use super::tell::tell;
use super::told::Told;
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use sealer::held::HeldHeads;
use sealer::s3::S3Heads;
use std::convert::Infallible;
use std::sync::Arc;

/// The sealer's run: connects, then seals the sandbox database's walls and the live database's walls, tells the host the bytes the head
/// store uploaded in the passes, waits, and does it again, until it is stopped. It migrates nothing and writes nothing to the record: the
/// front owns the schema, and a pass before the front made it is told and tried again.
///
/// # Errors
/// The seed's, the engine's or the head store's refusal to start; `Told` when its standard output can no longer be written; it never
/// returns otherwise.
pub async fn run(settings: &Settings) -> Result<Infallible, Halted> {
    let sealer = sealer_of(&settings.seed.seed()?);
    let key = sealer.key();
    let store = S3Heads::from_env(key).await.map_err(Halted::HeadStore)?;
    // A clone counts into the store's one total, so the bytes the writer below uploads are drained here.
    let uploads = store.clone();
    let mut heads = HeldHeads::over(store, key);
    let reader = S3Heads::from_env(key).await.map_err(Halted::HeadStore)?;
    let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(&settings.keys, 2).await.map_err(Halted::Engine)?);
    let anchor = Anchor::new(Arc::new(reader), key);
    let sandbox = Walls::connect(&settings.sandbox, 2, Arc::clone(&service), anchor.clone()).await.map_err(Halted::Engine)?;
    let live = Walls::connect(&settings.live, 2, service, anchor).await.map_err(Halted::Engine)?;
    Told::Started(settings.interval.as_millis()).written()?;
    loop {
        tell("sandbox", &pass(&sandbox, &sealer, &mut heads).await);
        tell("live", &pass(&live, &sealer, &mut heads).await);
        let uploaded = uploads.drained_uploads();
        if uploaded > 0 {
            Told::Uploaded(uploaded).written()?;
        }
        tokio::time::sleep(settings.interval).await;
    }
}
