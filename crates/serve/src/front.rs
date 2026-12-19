//! What a running front holds.

use crate::opened::Opened;
use crate::pending::Pending;
use crate::{caller, platform, telemetry, token, webhooks};
use base::id::Uuid;
use engine::walls::{Anchor, Walls};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

/// The front: its two engines, the walls it issued and opened, and each proven key's requests in the current second.
#[derive(Debug)]
pub struct Front {
    /// The sandbox database's URL: a replay's database is made on its server.
    pub(crate) sandbox_url: String,
    /// The one wall-key service of both databases and of a replay's.
    pub(crate) keys: Arc<dyn engine::keys::KeyService>,
    pub(crate) anchor: Anchor,
    pub(crate) sandbox: Walls,
    pub(crate) live: Walls,
    /// The webhook store of each environment, in that environment's database (`webhooks::Store`), made when the front starts.
    pub(crate) sandbox_webhooks: webhooks::Store,
    pub(crate) live_webhooks: webhooks::Store,
    /// The product's database cap in bytes, when its front was started with one: a free product's.
    pub(crate) limit: Option<u64>,
    /// The product's folder (`SREG_PRODUCT_DIR`), when the front was started with one.
    pub(crate) product_dir: Option<PathBuf>,
    /// The walls this front issued or took up and has not founded yet, each with the environment a request named: the key service is
    /// what holds an issue (`Walls::issued`), and a request that names its environment takes its wall up from it (`issued_in`).
    pub(crate) pending: Mutex<BTreeMap<Uuid, Pending>>,
    /// Each wall the front holds: open, or the engine's refusal of its open when the front started, which its requests answer with.
    pub(crate) opened: Mutex<BTreeMap<Uuid, Result<Opened, engine::refusal::Refusal>>>,
    pub(crate) platform: platform::Platform,
    /// The portal's key, as the platform wall registers it.
    pub(crate) portal: trigger::key::PublicKey,
    /// The requests each proven key made in the second now (`caller::Second`): counted for a `Caller` only, emptied by the next second.
    pub(crate) windows: Mutex<caller::Second>,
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
