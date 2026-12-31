//! What a running front holds.

use crate::opened::Opened;
use crate::request_limit::RequestLimits;
use crate::{caller, ops, platform, telemetry, token, usage_store, webhooks};
use base::id::Uuid;
use engine::walls::{Anchor, Walls};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use zeroize::Zeroizing;

/// The front: its two engines, the walls it opened, and each proven key's requests in the current second.
#[derive(Debug)]
pub struct Front {
    /// The sandbox database's URL: a replay's database is made on its server. It holds a password, so it is in no `Debug`.
    pub(crate) sandbox_url: Zeroizing<String>,
    /// The one wall-key service of both databases and of a replay's.
    pub(crate) keys: Arc<dyn engine::keys::KeyService>,
    pub(crate) anchor: Anchor,
    pub(crate) sandbox: Walls,
    pub(crate) live: Walls,
    /// The webhook store of each environment, in that environment's database (`webhooks::Store`), made when the front starts.
    pub(crate) sandbox_webhooks: webhooks::Store,
    pub(crate) live_webhooks: webhooks::Store,
    /// The usage table of each environment, in that environment's database (`usage_store`), made when the front starts.
    pub(crate) sandbox_usage: engine::kept::Table<usage_store::UsageRecord>,
    pub(crate) live_usage: engine::kept::Table<usage_store::UsageRecord>,
    /// The product of each wall asked about, as the platform wall states it (`Front::product_of`).
    pub(crate) wall_products: Mutex<BTreeMap<Uuid, Uuid>>,
    /// The readiness runs table (`ops::StoredRun`), in the sandbox database: a run measures a sandbox wall alone. Made when the front starts.
    pub(crate) readiness: engine::kept::Table<ops::StoredRun>,
    /// The product's database cap in bytes, when its front was started with one: a free product's.
    pub(crate) limit: Option<u64>,
    /// The product's folder (`SREG_PRODUCT_DIR`), when the front was started with one.
    pub(crate) product_dir: Option<PathBuf>,
    /// Each wall the front holds: open, or the engine's refusal of its open when the front started, which its requests answer with.
    pub(crate) opened: Mutex<BTreeMap<Uuid, Result<Opened, engine::refusal::Refusal>>>,
    pub(crate) platform: platform::Platform,
    /// The portal's key, as the platform wall registers it.
    pub(crate) portal: trigger::key::PublicKey,
    /// The requests each proven key made in the second now (`caller::Second`): counted for a `Caller` only, emptied by the next second.
    pub(crate) windows: Mutex<caller::Second>,
    /// The requests a second a key of each environment may make, as the settings the front started with state them.
    pub(crate) requests: RequestLimits,
    /// Where each wall a product states stands (the standings, `platform::admit`), and the one critical section of a start under carried ids, of a
    /// product's walls and of its keys. The write side is held by `start_carried`, `founded_product`, `add_live`, `add_member`, `new_key`,
    /// `end_key`, `delete_product`, `start_invited`, `rename_product`, `stop_product`, `restore_product` and `remove_member`: the read of what the record holds and the acts that add to it are not interleaved with another such
    /// request's, and the standings move only there. The read side is held by every write (`apply`) across its standing's read and its
    /// apply, so a write racing a product's closing is judged wholly before or wholly after it (ADR 0011).
    pub(crate) carried: RwLock<BTreeMap<Uuid, platform::Standing>>,
    /// What the front saw of the requests it answered since it started (`telemetry`).
    pub(crate) telemetry: telemetry::Telemetry,
    /// The key sets of the issuers token keys trust, as each issuer answered them last.
    pub(crate) issuers: token::KeySets,
    /// The lock of a device key's check and beginning in a sign-in, so two sign-ins of one device key begin one key and not two.
    pub(crate) device_keys: Mutex<()>,
    /// The lock of an issuer key's check and recording on a token key's unit, so two sign-ins under one new key record it once.
    pub(crate) issuer_keys: Mutex<()>,
    /// The lock of the webhook keys' beginning (`webhook_keys_begun`), so two endpoints added at once take the kind once.
    pub(crate) webhook_keys: Mutex<()>,
}

impl Front {
    /// The webhook store of `environment`, in the database its walls are in.
    pub(crate) const fn webhooks(&self, environment: &contract::wire::Environment) -> &webhooks::Store {
        match environment {
            contract::wire::Environment::Sandbox => &self.sandbox_webhooks,
            contract::wire::Environment::Live => &self.live_webhooks,
        }
    }
}
