//! Is a key file as its text holds it.

use crate::key_file::placed::Placed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use zeroize::Zeroize as _;

/// A key file as its text holds it: read and written only, its secret wiped on drop.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyText {
    pub(super) secret: String,
    pub(super) public: String,
    pub(super) origin: String,
    pub(super) id: String,
    pub(super) walls: BTreeMap<String, Placed>,
}

impl fmt::Debug for KeyText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyText").field("public", &self.public).field("origin", &self.origin).field("id", &self.id).field("walls", &self.walls).finish_non_exhaustive()
    }
}

impl Drop for KeyText {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}
