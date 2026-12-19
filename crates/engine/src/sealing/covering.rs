//! The leaves of one covered table's rows.

use super::reached::Reached;
use base::id::Uuid;
use std::collections::HashMap;

/// The leaves of one covered table's rows of a wall, by the key each row carries.
#[derive(Debug)]
pub struct Covering {
    pub(super) reached: Reached,
    pub(super) leaves: HashMap<Uuid, Vec<[u8; 32]>>,
}
