//! Scanning one table for the rows whose tag fails.

use super::found::Found;
use super::tags::Tags;
use super::why::Why;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use std::collections::BTreeSet;
use store::stored::Reads;

impl Found {
    /// The rows of one table whose tag fails, each mapped to the act it belongs to.
    pub(super) async fn scan<S: Reads>(&mut self, work: &mut Work, wall: S::Column, act: impl Fn(&S) -> Option<Uuid>) -> Result<(), Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let select = Prepared::of_wall::<S>(wall, work.wall())?;
        for row in work.failing_tags::<S>(select).await? {
            self.tags = Tags::Fail;
            if let Some(tx) = act(&row) {
                let _new = self.acts.insert(tx);
            }
        }
        Ok(())
    }

    /// The rows of one table of no act whose tag fails, each held to what it touches: the id that names the row (the transaction
    /// it is stored under, or a repeat's trigger) and the units and nodes it bears on.
    pub(super) async fn scan_touching<S: Reads>(&mut self, work: &mut Work, wall: S::Column, touch: impl Fn(&S) -> (Uuid, BTreeSet<Uuid>, Why)) -> Result<(), Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let select = Prepared::of_wall::<S>(wall, work.wall())?;
        for row in work.failing_tags::<S>(select).await? {
            self.tags = Tags::Fail;
            let (by, ids, why) = touch(&row);
            for id in ids {
                let _first = self.touched.entry(id).or_insert_with(|| (by, why.clone()));
            }
        }
        Ok(())
    }
}
