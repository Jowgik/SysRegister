//! What one wall's requests came to.

use super::client::Client;
use super::count::Count;
use super::entry::Entry;
use super::key_count::KeyCount;
use super::route_count::RouteCount;
use base::id::Uuid;
use std::collections::{BTreeMap, VecDeque};

/// What one wall's requests came to, or the requests no proof proved.
#[derive(Debug, Clone)]
pub struct WallCount {
    pub(super) routes: BTreeMap<Option<String>, RouteCount>,
    pub(super) keys: BTreeMap<(Uuid, Uuid), KeyCount>,
    pub(super) refused: BTreeMap<&'static str, Count>,
    pub(super) clients: BTreeMap<Client, Count>,
    pub(super) clients_beyond: Count,
    pub(super) log: VecDeque<Entry>,
}

impl WallCount {
    pub(super) const fn new() -> Self {
        Self { routes: BTreeMap::new(), keys: BTreeMap::new(), refused: BTreeMap::new(), clients: BTreeMap::new(), clients_beyond: Count::none(), log: VecDeque::new() }
    }
}
