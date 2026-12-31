//! The front started over its two databases.

use crate::clock::now_micros;
use crate::front::Front;
use crate::opened::Opened;
use crate::settings::Settings;
use crate::{caller, ops, platform, telemetry, token, usage_store, webhooks};
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

/// The most connections the front holds to its product's keys database.
pub const FRONT_KEYS_POOL: u32 = base::limits::FRONT_KEYS_CONNECTIONS;

/// The most connections the front holds to its product's sandbox database (row 151).
pub const FRONT_SANDBOX_POOL: u32 = base::limits::FRONT_SANDBOX_CONNECTIONS;

/// The connections the front holds to its product's live database when no host states it (`Settings::new`); a host starts the front with
/// `SREG_LIVE_POOL` from the product server's size.
pub const FRONT_LIVE_POOL: u32 = base::limits::FRONT_LIVE_CONNECTIONS;

/// The stack of each worker thread of the runtime the front's binary builds, in bytes.
pub const FRONT_STACK: usize = base::limits::FRONT_STACK_BYTES;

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
        Box::pin(Self::start_reading(settings, anchor, Arc::new(token::Https::limited()))).await
    }

    /// As `start`, each trusted issuer's documents read through `documents`.
    ///
    /// # Errors
    /// As `start`.
    pub async fn start_reading(settings: &Settings, anchor: Anchor, documents: Arc<dyn token::Documents>) -> Result<Self, Refusal> {
        let keys = engine::keys::KeyStore::connect(&settings.keys, FRONT_KEYS_POOL).await?;
        keys.migrate().await?;
        let service: Arc<dyn engine::keys::KeyService> = Arc::new(keys);
        let sandbox = Walls::connect(&settings.sandbox, FRONT_SANDBOX_POOL, Arc::clone(&service), anchor.clone()).await?;
        sandbox.migrate().await?;
        let live = Walls::connect(&settings.live, settings.live_pool, Arc::clone(&service), anchor.clone()).await?;
        live.migrate().await?;
        // Each environment's webhook tables, made once here, before any request: never beside a request, where two would make them at once.
        let sandbox_webhooks = webhooks::Store::made(sandbox.records()).await?;
        let live_webhooks = webhooks::Store::made(live.records()).await?;
        // Each environment's usage table: the host makes it before it starts a front (`control::usage::Tables`), so this makes it only for a
        // front started without a host.
        let sandbox_usage = usage_store::store(sandbox.records()).await?;
        let live_usage = usage_store::store(live.records()).await?;
        // The readiness runs table, made once here in the sandbox database: a readiness run measures a sandbox wall alone.
        let readiness = engine::kept::made::<ops::StoredRun>(&sandbox.records()).await?;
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
                    (Environment::Live, Err(refused)) => {
                        crate::error_stream::named(format_args!("product live wall {} could not be reopened: {refused:?}", reopened.wall()));
                        live_unreadable.push(reopened.wall());
                    }
                    (Environment::Sandbox, _writer) => {}
                }
                let _none = walls.insert(reopened.wall(), writer);
            }
        }
        // The platform wall the database holds is reopened and never founded a second time; one is founded only on a database that holds none.
        let (platform, opened) = match platform::Platform::stored(&live, service.as_ref(), &portal, &live_open, &live_unreadable).await? {
            Some(stored) => stored,
            None => Box::pin(platform::Platform::found(&live, &portal)).await?,
        };
        let _none = walls.insert(platform.wall(), Ok(opened));
        let portal = platform.portal_key(&portal)?;
        let mut front = Self { sandbox_url: settings.sandbox.clone(), keys: service, anchor, sandbox, live, sandbox_webhooks, live_webhooks, sandbox_usage, live_usage, wall_products: Mutex::new(BTreeMap::new()), readiness, limit: settings.limit(), product_dir: settings.product_dir.clone(), opened: Mutex::new(walls), platform, portal, windows: Mutex::new(caller::Second::new()), requests: settings.requests.clone(), carried: RwLock::new(BTreeMap::new()), telemetry: telemetry::Telemetry::new(now_micros()?), issuers: token::KeySets::reading(documents), device_keys: Mutex::new(()), issuer_keys: Mutex::new(()), webhook_keys: Mutex::new(()) };
        // The standings are read from the platform wall's record before the front serves a request, so its first write is judged by them.
        front.readiness_imported().await?;
        let standings = front.standings_loaded().await?;
        *front.carried.get_mut() = standings;
        // Every wall of a product in use or stopped holds its platform administration agent before a request is served.
        front.administrations_started().await?;
        // The endpoints registered before a webhook key was a fact of its wall have their keys begun by those agents.
        front.webhook_keys_moved().await?;
        Ok(front)
    }
}
