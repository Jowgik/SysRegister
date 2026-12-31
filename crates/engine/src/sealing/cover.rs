//! Makes the leaves of one covered table's rows.

use super::covered::Covered;
use super::covering::Covering;
use super::grouped::{Grouped, grouped_of};
use super::lost::Lost;
use super::rows::Rows;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use std::collections::BTreeSet;

impl Rows {
    /// The leaves of every row of `S` in the wall, by the key each carries.
    pub(super) async fn cover<S: Covered>(work: &mut Work, wall: Uuid, lost: &mut BTreeSet<Lost>, expected: Vec<Uuid>) -> Result<Covering, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let rows: Vec<S> = Self::fetch(work, Prepared::reached::<S>(wall)?, lost).await?;
        let mut pairs: Vec<(Uuid, [u8; 32])> = Vec::with_capacity(rows.len());
        for row in &rows {
            pairs.push((row.carried(), row.leaf()?));
        }
        let mut leaves = grouped_of(expected, pairs, |pair| pair.0).map(|pair| pair.1);
        for own in leaves.values_mut() {
            own.sort_unstable();
        }
        Ok(Covering { reached: S::REACHED, leaves })
    }
}
