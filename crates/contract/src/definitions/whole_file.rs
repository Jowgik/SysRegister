//! Is the definitions file whole.

use crate::definitions::kind_file::KindFile;
use engine::declaration::fact::StatedLimits;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The file whole.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definitions {
    pub(super) kinds: Vec<KindFile>,
    /// What each fact name is defined as in the file, held to be one definition for every kind that names it (`parse`): not a part of
    /// the file's text, so it is read from no key.
    #[serde(skip, default = "BTreeMap::new")]
    pub(super) stated: BTreeMap<String, StatedLimits>,
}

impl Definitions {
    /// The kinds the file declares, in its order.
    #[must_use]
    pub fn kinds(&self) -> &[KindFile] {
        &self.kinds
    }
}
