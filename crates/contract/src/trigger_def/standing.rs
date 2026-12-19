//! Is what one compile of a trigger kind stands on.

use crate::names::Names;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// The text and the standing of one compile: the attributes the project declares and the versions of the operations.
#[derive(Debug, Clone)]
pub struct Standing<'a> {
    pub(super) names: &'a Names,
    pub(super) declared: &'a BTreeSet<Uuid>,
    pub(super) pinned: &'a BTreeMap<String, i64>,
    pub(super) text: &'a str,
}

impl<'a> Standing<'a> {
    /// The standing of the project `names` names, whose declarations hold `declared`, with `pinned` the operations' versions and `text`
    /// the file's text, which the lines of refusals are read from.
    #[must_use]
    pub const fn new(names: &'a Names, declared: &'a BTreeSet<Uuid>, pinned: &'a BTreeMap<String, i64>, text: &'a str) -> Self {
        Self { names, declared, pinned, text }
    }
}
