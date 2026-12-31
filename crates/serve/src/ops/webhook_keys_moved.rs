//! The keys of the endpoints registered before a webhook key was a fact of its wall (ADR 0014; founder, 2026-12-22: "ok.").

use crate::Front;
use crate::error_stream::named as told;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Environment;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

impl Front {
    /// Every registered endpoint's signing key begun on its wall when the wall holds no unit of it, one act for each key
    /// (`webhook_keys_begun`). No seed is lost by it: no build ever wrote a row of the webhook seeds table, so an endpoint registered
    /// before this names a key that signed nothing. A wall that refuses is named on the error stream with its cause and is taken up again
    /// at the next start, or when an endpoint is added to it, so one wall's refusal keeps no product from starting.
    ///
    /// # Errors
    /// The webhook store's refusal of the read.
    pub(crate) async fn webhook_keys_moved(&self) -> Result<(), Refusal> {
        for environment in [Environment::Sandbox, Environment::Live] {
            let mut named: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
            for endpoint in self.webhooks(&environment).registered().await? {
                match named.entry(endpoint.wall()) {
                    Entry::Vacant(first) => {
                        let _first = first.insert(BTreeSet::from([endpoint.signing_key_id()]));
                    }
                    Entry::Occupied(mut held) => {
                        let _new = held.get_mut().insert(endpoint.signing_key_id());
                    }
                }
            }
            for (wall, keys) in named {
                let begun = match self.opened(wall).await {
                    Ok(opened) => self.webhook_keys_begun(&opened, &keys).await,
                    Err(refused) => Err(refused),
                };
                if let Err(refused) = begun {
                    // Non-fatal: a delivery of a key not begun is refused `KeyAbsent` and never signed with another, and the next start
                    // begins the key.
                    told(format_args!("webhook keys of the wall {wall}: {} key(s) not begun: {refused:?}", keys.len()));
                }
            }
        }
        Ok(())
    }
}
