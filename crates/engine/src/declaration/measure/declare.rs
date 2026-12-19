//! The measure declarations a transaction makes.

use super::end::MeasureEndRow;
use super::row::MeasureRow;
use crate::declaration::Declarations;
use crate::declaration::end::{Endable, Ending};
use crate::declaration::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::line;
use std::collections::BTreeMap;
use std::marker::PhantomData;

impl MeasureRow {
    /// The declaration `tx` states at `line`, made once among the declarations that stand and those its transaction made
    /// already: the wall has not declared the measure. A row is made only by this check, through `Declarations::measure`, or
    /// read back from the store.
    fn declare(standing: &BTreeMap<Uuid, MeasureRow<Read>>, made: &BTreeMap<Uuid, Self>, wall: Uuid, tx: Uuid, line: i64, measure: Uuid) -> Result<Self, Refusal> {
        if standing.contains_key(&measure) || made.contains_key(&measure) {
            return Err(Refusal::MeasureAlreadyDeclared);
        }
        Ok(Self { wall, tx, line, measure, mark: PhantomData })
    }
}

/// The measure declarations a transaction makes.
impl Declarations {
    /// The declaration of `measure` this transaction states at its next line, among the wall's declarations of the measure
    /// the engine read (`declared`) and the ends it read for them (`ended`).
    ///
    /// # Errors
    /// `MeasureAlreadyDeclared` when a declaration of the measure stands or this transaction made one; the record unit's
    /// `LineOverflow`.
    pub fn measure(&mut self, declared: Vec<MeasureRow<Read>>, ended: &BTreeMap<Ending, MeasureEndRow<Read>>, measure: Uuid) -> Result<(), Refusal> {
        let standing = MeasureRow::<Read>::standing(self.wall, declared, ended)?;
        let line = line::take(&mut self.measure_line)?;
        let row = MeasureRow::declare(&standing, &self.measures, self.wall, self.tx, line, measure)?;
        let _first = self.measures.insert(measure, row);
        Ok(())
    }
}
