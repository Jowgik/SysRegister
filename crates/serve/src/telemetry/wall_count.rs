//! What one wall's requests came to.

use super::client::Client;
use super::entry::Entry;
use super::key_count::KeyCount;
use super::route_count::RouteCount;
use base::id::Uuid;
use std::collections::{BTreeMap, VecDeque};

/// What one wall's requests came to, or the requests no proof proved.
#[derive(Debug)]
pub struct WallCount {
    pub(super) routes: BTreeMap<Option<String>, RouteCount>,
    pub(super) keys: BTreeMap<(Uuid, Uuid), KeyCount>,
    pub(super) refused: BTreeMap<&'static str, usize>,
    pub(super) clients: BTreeMap<Client, usize>,
    pub(super) clients_beyond: usize,
    pub(super) log: VecDeque<Entry>,
}

impl WallCount {
    pub(super) const fn new() -> Self {
        Self { routes: BTreeMap::new(), keys: BTreeMap::new(), refused: BTreeMap::new(), clients: BTreeMap::new(), clients_beyond: 0, log: VecDeque::new() }
    }
}
