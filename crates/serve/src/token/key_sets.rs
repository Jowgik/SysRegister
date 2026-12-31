//! The key sets of the trusted issuers, as each answered last.

use super::discovery::Discovery;
use super::documents::Documents;
use super::issuer::Issuer;
use super::issuer_key::IssuerKey;
use super::issuer_keys::issuer_keys;
use base::limits::ISSUER_KEYS_HELD;
use contract::refusal::Refusal;
use contract::webhook::Address;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

/// What an issuer answered last.
#[derive(Debug)]
pub enum Answered {
    /// It was never asked.
    Unasked,
    /// Its key set, and when it was asked.
    Keys {
        /// When it was asked.
        asked: Instant,
        /// The keys it answered.
        keys: Vec<IssuerKey>,
    },
    /// Its documents were not read, and when it was asked.
    Unread {
        /// When it was asked.
        asked: Instant,
    },
}

/// The key sets of the trusted issuers, each held for `ISSUER_KEYS_HELD`, by the issuer's discovery address. One issuer's read holds up no other's.
#[derive(Debug)]
pub struct KeySets {
    documents: Arc<dyn Documents>,
    held: Mutex<BTreeMap<String, Arc<Mutex<Answered>>>>,
}

impl KeySets {
    /// No issuer asked yet, each to be read through `documents`.
    pub(crate) fn reading(documents: Arc<dyn Documents>) -> Self {
        Self { documents, held: Mutex::new(BTreeMap::new()) }
    }

    /// The place of `issuer`'s last answer.
    async fn place(&self, issuer: &Issuer) -> Arc<Mutex<Answered>> {
        match self.held.lock().await.entry(String::from(issuer.discovery())) {
            Entry::Occupied(held) => Arc::clone(held.get()),
            Entry::Vacant(first) => Arc::clone(first.insert(Arc::new(Mutex::new(Answered::Unasked)))),
        }
    }

    /// The keys of `issuer`, asked of it when its last answer is older than `ISSUER_KEYS_HELD`.
    ///
    /// # Errors
    /// `IssuerKeysUnread` when the issuer's documents are not read, and for `ISSUER_KEYS_HELD` after a read that failed.
    pub(crate) async fn of(&self, issuer: &Issuer) -> Result<Vec<IssuerKey>, Refusal> {
        let place = self.place(issuer).await;
        let mut answered = place.lock().await;
        match &*answered {
            Answered::Keys { asked, keys } if asked.elapsed() < ISSUER_KEYS_HELD => return Ok(keys.clone()),
            Answered::Unread { asked } if asked.elapsed() < ISSUER_KEYS_HELD => return Err(Refusal::IssuerKeysUnread),
            Answered::Keys { .. } | Answered::Unread { .. } | Answered::Unasked => {}
        }
        let asked = Instant::now();
        match self.read(issuer).await {
            Ok(keys) => {
                *answered = Answered::Keys { asked, keys: keys.clone() };
                Ok(keys)
            }
            Err(refused) => {
                *answered = Answered::Unread { asked };
                Err(refused)
            }
        }
    }

    /// The keys of `issuer` as it answers them now: its discovery document, which must name the issuer itself (`OpenID` Connect Discovery 1.0,
    /// section 4.3), and the key set at the address that document names, a public https address as the discovery's is.
    async fn read(&self, issuer: &Issuer) -> Result<Vec<IssuerKey>, Refusal> {
        let document = self.documents.read(issuer.address()).await?;
        let discovery: Discovery = serde_json::from_slice(&document).map_err(|_not_a_discovery| Refusal::IssuerKeysUnread)?;
        if discovery.issuer != issuer.issuer() {
            return Err(Refusal::IssuerKeysUnread);
        }
        let keys = Address::parse(&discovery.jwks_uri).map_err(|_not_public_https| Refusal::IssuerKeysUnread)?;
        issuer_keys(&self.documents.read(&keys).await?)
    }
}
