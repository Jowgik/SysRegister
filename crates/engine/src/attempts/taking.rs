//! Takes the counts as the rows to write.

use crate::attempts::counts::Attempts;
use crate::attempts::row::AttemptRow;
use std::collections::BTreeMap;
use std::marker::PhantomData;

impl Attempts {
    /// The rows of the counts, one for each refusal that had any, and the counts emptied: the rows are written in the database
    /// transaction they are taken for, and the writer puts the counts back when it rolls that transaction back.
    pub(crate) fn taken(&mut self) -> Vec<AttemptRow> {
        let rows = self
            .counts
            .iter()
            .map(|(refusal, tally)| AttemptRow { wall: self.wall, refusal: refusal.clone(), count: tally.count, first: tally.first, last: tally.last, mark: PhantomData })
            .collect();
        self.counts = BTreeMap::new();
        rows
    }
}
