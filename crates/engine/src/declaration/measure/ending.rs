//! Ending a measure declaration.

use super::end::MeasureEndRow;
use super::row::MeasureRow;
use crate::declaration::Declarations;
use crate::declaration::end::{Endable, Ending, ended};
use crate::declaration::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::value::HoldingRow;
use std::collections::BTreeMap;

impl Endable for MeasureRow<Read> {
    type End = MeasureEndRow<Read>;
    type Used = HoldingRow<Read>;
    const IN_USE: Refusal = Refusal::MeasureDeclarationInUse;
    const REPEATED: Refusal = Refusal::MeasureAlreadyDeclared;

    fn key(&self) -> Uuid {
        self.measure
    }

    fn end(made: &mut Declarations, ending: &Ending, declared: Option<&Self>, ended: &BTreeMap<Ending, MeasureEndRow<Read>>, used: &[HoldingRow<Read>]) -> Result<(), Refusal> {
        MeasureEndRow::made(made, ending, declared, ended, used)
    }
}

ended!(MeasureEndRow, MeasureRow<Read>, measure_ends);
