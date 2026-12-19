//! A wall's record through one act, as the export reads it.

use super::kind_rows::KindRows;
use super::sealing::Sealing;
use base::id::Uuid;
use std::collections::BTreeMap;

/// A wall's record through one act, as the export reads it for one reader.
#[derive(Debug)]
pub struct Export {
    pub(super) wall: Uuid,
    pub(super) through: i64,
    pub(super) kinds: Vec<KindRows>,
    pub(super) names: BTreeMap<Uuid, String>,
    pub(super) sealed: Vec<Sealing>,
}
