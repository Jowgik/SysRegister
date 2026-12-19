//! The rows a trigger makes.

use crate::fact::Row as FactRow;
use crate::trigger_row::Row;
use crate::trigger_unit::Trigger;
use std::borrow::Cow;
use std::marker::PhantomData;

impl Trigger {
    /// Its facts as the rows of the trigger facts table.
    #[must_use]
    pub fn fact_rows(&self) -> Vec<FactRow<'_>> {
        self.facts().iter().map(|fact| FactRow::of(self.wall(), self.id(), fact)).collect()
    }

    /// Its row of the triggers table.
    #[must_use]
    pub fn row(&self) -> Row<'_> {
        // Every field named, with no rest pattern: a field added to the trigger does not compile until its row names it.
        let Self { proven, transaction, under, leaf, mark: _ } = self;
        Row { claim: Cow::Borrowed(&proven.claim), source: Cow::Borrowed(&proven.source), time: proven.time, transaction: *transaction, under: Cow::Borrowed(under), stored: *leaf, mark: PhantomData }
    }
}
