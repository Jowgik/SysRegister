//! The front started over its two databases.

use crate::clock::now_micros;
use crate::front::Front;
use crate::opened::Opened;
use crate::settings::Settings;
use crate::{caller, platform, telemetry, token, webhooks};
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

impl Front {
    /// The front over its two databases, each connected and migrated, every wall they hold reopened from its founding act (ADR 0005
    /// section 9, piece 2), with Jowgik's platform wall founded on the live one and the portal's key registered on it; every writer
    /// resumes against `anchor`, the head store its caller names. A wall that cannot open leaves the others open and answers with
    /// the engine's refusal of its open.
    ///
    /// # Errors
    /// The engine's refusal of a connection, a migration, the read of the founding acts or a platform act; `NotBase64` for the portal's key; `RandomUnread` when no
    /// secret can be drawn.
    pub async fn start(settings: &Settings, anchor: Anchor) -> Result<Self, Refusal> {
        Self::start_reading(settings, anchor, Arc::new(token::Https::limited())).await
    }

    /// As `start`, each trusted issuer's documents read through `documents`.
    ///
    /// # Errors
    /// As `start`.
    pub async fn start_reading(settings: &Settings, anchor: Anchor, documents: Arc<dyn token::Documents>) -> Result<Self, Refusal> {
        let keys = engine::keys::KeyStore::connect(&settings.keys, 2).await?;
        keys.migrate().await?;
        let service: Arc<dyn engine::keys::KeyService> = Arc::new(keys);
        let sandbox = Walls::connect(&settings.sandbox, 8, Arc::clone(&service), anchor.clone()).await?;
        sandbox.migrate().await?;
        let live = Walls::connect(&settings.live, 8, Arc::clone(&service), anchor.clone()).await?;
        live.migrate().await?;
        // Each environment's webhook tables, made once here, before any request: never beside a request, where two would make them at once.
        let sandbox_webhooks = webhooks::Store::made(sandbox.records()).await?;
        let live_webhooks = webhooks::Store::made(live.records()).await?;
        let portal = wire::bytes(&settings.portal)?;
        // The walls of an earlier run: each has one writer. The live walls that opened, and those that did not, are kept apart: the
        // platform wall is one of the live walls, found among them by the secret it states, and a live wall that did not open may be it.
        let mut walls = BTreeMap::new();
        let (mut live_open, mut live_unreadable) = (Vec::new(), Vec::new());
        for (environment, held) in [(Environment::Sandbox, &sandbox), (Environment::Live, &live)] {
            for reopened in held.reopen_all(&Clock::System).await? {
                let writer = reopened.writer().map(|writer| Opened { environment: environment.clone(), writer: writer.clone() }).map_err(Clone::clone);
                match (&environment, &writer) {
                    (Environment::Live, Ok(opened)) => live_open.push(opened.clone()),
                    (Environment::Live, Err(_closed)) => live_unreadable.push(reopened.wall()),
                    (Environment::Sandbox, _writer) => {}
                }
                let _none = walls.insert(reopened.wall(), writer);
            }
        }
        // The platform wall the database holds is reopened and never founded a second time; one is founded only on a database that holds none.
        let (platform, opened) = match platform::Platform::stored(&live, service.as_ref(), &portal, &live_open, &live_unreadable).await? {
            Some(stored) => stored,
            None => platform::Platform::found(&live, &portal).await?,
        };
        let _none = walls.insert(platform.wall(), Ok(opened));
        let portal = platform.portal_key(&portal)?;
        let mut front = Self { sandbox_url: settings.sandbox.clone(), keys: service, anchor, sandbox, live, sandbox_webhooks, live_webhooks, limit: settings.limit(), product_dir: settings.product_dir.clone(), pending: Mutex::new(BTreeMap::new()), opened: Mutex::new(walls), platform, portal, windows: Mutex::new(caller::Second::new()), carried: RwLock::new(BTreeMap::new()), telemetry: telemetry::Telemetry::new(now_micros()?), issuers: token::KeySets::reading(documents) };
        // The standings are read from the platform wall's record before the front serves a request, so its first write is judged by them.
        let standings = front.standings_loaded().await?;
        *front.carried.get_mut() = standings;
        Ok(front)
    }
}
